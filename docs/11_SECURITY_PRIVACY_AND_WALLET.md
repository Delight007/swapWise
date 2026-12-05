# Security, Privacy and Wallet Boundaries

## 1. Secrets

- Provider API keys exist only in backend secret storage.
- Never prefix provider keys with `NEXT_PUBLIC_`.
- Never commit `.env` files containing secrets.
- Maintain `.env.example` with placeholder values only.
- Rotate exposed keys immediately.
- Use separate development/staging/production credentials.

## 2. Wallet safety

- Never ask for or store seed phrases/private keys.
- Wallet connection is not transaction authorisation.
- Public-key address may be stored only with user consent and a clear purpose.
- Message-sign authentication must use a server-generated, single-use, expiring nonce with domain/origin binding.
- Never trust a wallet address supplied in a request body as proof of ownership.
- Transaction signing occurs in the user's wallet.
- Show exact transaction context before signing.
- Do not silently alter transaction parameters after user review.

## 3. Optional execution gate

Execution is not MVP baseline. Before enabling:
- Owner approval.
- Current Jupiter API integration review.
- Wallet adapter compatibility review.
- Transaction simulation/inspection strategy.
- Fresh quote enforcement.
- Clear fee and route presentation.
- Signing and error handling.
- Confirmation/reconciliation.
- Security test plan.
- Explicit confirmation UX.

## 4. Authentication and authorisation

- Use a maintained auth provider or approved wallet-auth flow.
- Validate tokens server-side.
- User-owned database reads/writes must be scoped by authenticated user ID.
- Apply least privilege.
- Avoid exposing Supabase service-role key to browser.
- If using Supabase RLS, enable and test policies for every user-owned table. Backend service-role access must still enforce ownership in application code.

## 5. API protection

- Rate-limit public search and investigation endpoints.
- Enforce request size and query length limits.
- Validate mint addresses and amounts.
- Apply timeouts to provider calls.
- Restrict CORS to approved origins.
- Use TLS.
- Avoid open proxy behaviour.
- Sanitize user-controlled strings before rendering/logging.
- Use parameterised SQL via SQLx.

## 6. Privacy

- Collect only data needed for product functionality.
- Define anonymous investigation retention.
- Provide account data deletion/export policy as applicable.
- Avoid storing complete wallet transaction payloads unless required.
- Never log authentication tokens, private wallet material or secrets.
- Document third-party provider data handling.

## 7. Threat model

Consider:
- Malicious mint/search input.
- API key exposure.
- Provider response manipulation or schema drift.
- Cross-user data leakage.
- WebSocket subscription abuse.
- Replay of wallet authentication message.
- XSS and dependency supply-chain risks.
- Denial of service through repeated provider-heavy investigations.
- Incorrect transaction display or stale quote.

Every relevant mitigation must have a test or operational control.
