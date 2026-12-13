# SwapWise Authentication

Two credential types, one middleware, one `AuthUser` principal.

## Credential flows

### 1. Supabase Auth (email/password, Google OAuth)

- Browser uses `@supabase/supabase-js` with `NEXT_PUBLIC_SUPABASE_URL` +
  `NEXT_PUBLIC_SUPABASE_ANON_KEY` (public, safe to expose).
- Signup/login/Google OAuth/password reset/email verification are handled
  entirely by Supabase; the Rust API never sees credentials.
- Supabase issues JWTs signed by the project key — **ES256/P-256** for
  current projects (verified via JWKS at
  `{SUPABASE_URL}/auth/v1/.well-known/jwks.json`, 10-minute cache,
  force-refresh on unknown `kid` for rotation). Legacy HS256 tokens are
  still accepted when `SUPABASE_JWT_SECRET` is set.
- The browser sends `Authorization: Bearer <supabase access_token>`;
  `AuthExtractor` verifies signature, issuer (`{SUPABASE_URL}/auth/v1`),
  expiry and `sub` (= `auth.users.id`).

### 2. Wallet signature sessions (Phantom-compatible)

- `POST /api/v1/auth/wallet/challenge {address}` → `{nonce, message, expiresAt}`.
  The message is domain-bound (`swapwise.auth`, wallet, `APP_DOMAIN`,
  nonce, expiry) — it cannot be replayed on another site or for another wallet.
- The wallet signs the message via `signMessage` (Phantom) — **no
  transaction, no seed phrase, no private key leaves the device**.
- `POST /api/v1/auth/wallet/verify {address, nonce, signature}` →
  backend consumes the single-use nonce (replay protection), verifies the
  ed25519 signature against the address's public key, then issues a
  **SwapWise wallet-session JWT**: HS256, `iss: swapwise-wallet`,
  `sub` = linked `auth.users.id` or `wallet:<address>` for wallet-only
  identities, **24-hour expiry**.
- `WALLET_SESSION_SECRET` is a backend-only HS256 secret — never exposed
  to the frontend, never committed.

### Shared middleware

`AuthExtractor` tries the wallet secret first (issuer `swapwise-wallet`),
then Supabase verification. Both produce `AuthUser { user_id,
wallet_address, wallet_session }`. Downstream code cannot distinguish —
but issuers, algorithms and verification rules remain distinct.

## Identity & isolation rules

- `auth.users` (Supabase) is the identity source for email/Google users.
- `public.user_wallets` links verified Solana addresses to accounts;
  linking/unlinking both require a **fresh signature challenge**.
- Wallet-only sessions (`sub = wallet:<address>`) cannot parse as a
  `uuid`, so account-scoped endpoints (watchlist, `/me` profile/wallets)
  reject them — isolated by construction. Link the wallet to an email or
  Google account to unlock persistence.
- Ownership is always derived from the verified token subject — never
  from client-supplied user ids.

## Logout / expiry / revocation

- Wallet JWTs are stateless: **logout = client discards the token**;
  expiry (24h) bounds exposure. There is no server-side revocation list —
  documented limitation; a denylist can be added if needed.
- Supabase sessions revoke via `supabase.auth.signOut()` (refresh-token
  revocation handled by Supabase).
- Nonces are single-use and expire after 5 minutes; the in-memory
  challenge store is suitable for a single instance (move to Redis/DB
  for multi-instance deployments).

## Required environment variables

### Frontend (`apps/web/.env.local` — public)

```
NEXT_PUBLIC_SUPABASE_URL=https://<project-ref>.supabase.co
NEXT_PUBLIC_SUPABASE_ANON_KEY=<anon key>
NEXT_PUBLIC_APP_DOMAIN=localhost:3000
```

### Backend (`services/api/.env` — secrets, never NEXT_PUBLIC_)

```
SUPABASE_URL=https://<project-ref>.supabase.co
SUPABASE_JWT_SECRET=<jwt secret>            # optional — legacy HS256 only
SUPABASE_SERVICE_ROLE_KEY=<service role>    # backend only
WALLET_SESSION_SECRET=<long random secret>  # HS256 wallet sessions
APP_DOMAIN=localhost:3000
```

`SUPABASE_JWT_SECRET` is **not required** for ES256/JWKS projects — omit it
to disable the legacy path entirely.

## Supabase dashboard configuration

- Enable Email provider; configure Google OAuth provider credentials.
- Site URL: `http://localhost:3000`; redirect URLs include
  `http://localhost:3000/auth/callback`.
- Do **not** change JWT signing keys — verification adapts to whatever
  the project publishes via JWKS.
