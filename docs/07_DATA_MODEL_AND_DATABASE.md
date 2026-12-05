# Data Model and Database

## 1. Database

Use Supabase-managed PostgreSQL accessed by Rust through SQLx. The backend is the only trusted writer for provider-derived and analysis records.

Use UUID primary keys unless a natural identifier is clearly appropriate. Store mint addresses as text with unique network scope.

## 2. Initial entities

### users
- `id` UUID primary key
- `auth_subject` text unique (identity provider subject)
- `created_at`, `updated_at`

### user_profiles
- `user_id` FK users
- `display_name` nullable
- `preferences` JSONB
- timestamps

### wallet_connections (optional)
- `id`
- `user_id`
- `network`
- `wallet_address`
- `verified_at`
- `created_at`
Unique `(user_id, network, wallet_address)`. Do not store private keys or seed phrases.

### tokens
- `id`
- `network`
- `mint_address`
- `token_program`
- `name`, `symbol`, `decimals`
- `metadata_uri` nullable
- `metadata_source`
- `first_seen_at`
- timestamps
Unique `(network, mint_address)`.

### token_pools
- `id`
- `token_id`
- `provider`
- `pool_address`
- `base_mint`
- `quote_mint`
- `dex_id`
- `created_at_provider` nullable
- `last_seen_at`
Unique `(provider, pool_address)`.

### market_snapshots
- `id`
- `token_id`
- `pool_id` nullable
- `metric_type`
- `value_numeric` nullable
- `value_json` nullable
- `unit`
- `source`
- `observed_at`
- `fetched_at`
- `quality_status`
Index `(token_id, metric_type, observed_at DESC)`.

### investigations
- `id`
- `user_id` nullable for anonymous investigation policy
- `token_id`
- `pool_id` nullable
- `status` (complete/partial/failed)
- `report_version`
- `started_at`, `completed_at`
- `input_context` JSONB (validated, no secrets)
- `data_quality_summary` JSONB

### investigation_findings
- `id`
- `investigation_id`
- `category` (security/market/transaction)
- `finding_code`
- `severity`
- `status`
- `title`
- `summary`
- `evidence` JSONB
- `source`
- `observed_at`
- `method_version`
Index `(investigation_id, category)`.

### transaction_quotes
- `id`
- `user_id` nullable
- `input_mint`
- `output_mint`
- `input_amount_raw`
- `input_decimals`
- `output_amount_raw` nullable
- `provider`
- `provider_request_id` nullable
- `route_summary` JSONB
- `quote_payload_sanitised` JSONB
- `quoted_at`
- `expires_at` nullable
Do not persist sensitive transaction material unnecessarily.

### watchlists
- `id`
- `user_id`
- `name`
- timestamps

### watchlist_tokens
- `watchlist_id`
- `token_id`
- `created_at`
Unique `(watchlist_id, token_id)`.

### data_quality_events
- `id`
- `provider`
- `token_id` nullable
- `event_type`
- `severity`
- `details` JSONB
- `occurred_at`
- `resolved_at` nullable

## 3. Relationships

- One token can have many pools.
- One token can have many market snapshots.
- One token can have many investigations.
- One investigation has many findings.
- One user can have many watchlists and investigations.
- One watchlist has many tokens through join table.

## 4. Database rules

- All user-owned queries must filter by authenticated user ID.
- Add indexes for common list and lookup queries.
- Use foreign keys and appropriate delete behaviour.
- Use migrations; never manually mutate production schema.
- Store UTC timestamps (`timestamptz`).
- Use decimal-safe representation for prices and token quantities. Do not use binary floating-point for exact token amount accounting.
- Use raw integer/string base units for token amounts.
- JSONB is for provider evidence and flexible metadata, not a replacement for all relational columns.
- Avoid storing entire provider responses if large, sensitive or unnecessary; store a sanitised subset and provider reference.
- Define retention for anonymous investigations and raw market snapshots.

## 5. Migrations

Every schema change:
1. Create numbered SQL migration.
2. Test migration up/down where supported.
3. Update this document.
4. Add repository tests.
5. Never edit an already-applied production migration; create a new migration.
