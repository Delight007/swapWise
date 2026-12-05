# Database migrations

**Canonical migration directory for SwapWise.** SQLx is the sole migration
executor — do **not** run `supabase db push` / Supabase CLI migrations against
the same database, or the two systems will diverge.

## Conventions

- Filename: `<version>_<description>.sql` where `<version>` is a numeric
  prefix applied in ascending order (Unix timestamps are recommended, e.g.
  `20261205000000_init.sql`).
- Reversible pairs are supported via `<version>_<description>.up.sql` and
  `<version>_<description>.down.sql`; simple `.sql` files are forward-only.
- All timestamps use `timestamptz` (UTC). Token amounts use raw base units —
  never floating point for exact accounting (docs/07 §4).
- **Never edit an already-applied migration.** Create a new one instead.
- No application tables exist yet — the first migration lands with the first
  feature that needs persistence.

## How migrations run

- **Development:** the API applies pending migrations automatically at startup
  (skipped when `APP_ENV=production`).
- **Any environment / production:**

  ```bash
  cargo run --manifest-path services/api/Cargo.toml -- --migrate
  ```

  Requires `DATABASE_URL`. Connects eagerly, applies pending migrations,
  prints the applied count, and exits without starting the server.

- Recompilation: `services/api/build.rs` declares this directory via
  `cargo:rerun-if-changed`, so adding/editing files here triggers a rebuild
  of the embedded `sqlx::migrate!` set.
