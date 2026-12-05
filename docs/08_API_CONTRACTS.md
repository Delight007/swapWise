# API Contracts

Base prefix: `/api/v1`

All API responses use JSON. The frontend must consume typed contracts. These examples are conceptual contracts; exact provider field mapping must be confirmed during implementation.

## 1. Standard success response

Prefer endpoint-specific response DTOs. Do not wrap every response in unnecessary nesting. Include metadata for source/freshness when the response contains external data.

## 2. Standard error envelope

```json
{
  "error": {
    "code": "PROVIDER_UNAVAILABLE",
    "message": "Market data is temporarily unavailable.",
    "requestId": "req_example",
    "retryable": true,
    "details": null
  }
}
```

Do not expose stack traces or secrets.

## 3. Endpoint inventory

### Health
- `GET /health`
- `GET /ready`

### Tokens
- `GET /tokens/search?q=...`
- `GET /tokens/{mint}`
- `GET /tokens/{mint}/pools`

### Market
- `GET /tokens/{mint}/market?pool=...`
- `GET /tokens/{mint}/ohlcv?pool=...&timeframe=1h&from=...&to=...`
- `GET /tokens/{mint}/trades?pool=...&limit=...`

### Investigation
- `POST /investigations`
- `GET /investigations/{id}`
- `GET /investigations`
- `POST /investigations/{id}/refresh`

### Quote
- `POST /quotes`
- `GET /quotes/{id}` (only if quote persistence is enabled)

### User
- `GET /me`
- `GET /me/watchlists`
- `POST /me/watchlists`
- `POST /me/watchlists/{watchlistId}/tokens`
- `DELETE /me/watchlists/{watchlistId}/tokens/{mint}`
- `GET /me/history`

### Realtime
- `GET /realtime` upgraded to WebSocket (or a separately configured WSS path).
- Define message schemas and subscription allowlist in `10_REALTIME_AND_WEBSOCKETS.md`.

## 4. Create investigation request

`POST /api/v1/investigations`

```json
{
  "network": "solana",
  "mintAddress": "MINT_ADDRESS",
  "poolAddress": null,
  "includeMarket": true,
  "includeSecurity": true,
  "transaction": null
}
```

Optional transaction context:
```json
{
  "inputMint": "INPUT_MINT",
  "outputMint": "OUTPUT_MINT",
  "amountRaw": "2000000000",
  "amountDecimals": 9
}
```

The amount must be represented in base units as a string to avoid JavaScript integer precision issues.

## 5. Investigation response shape

```json
{
  "id": "uuid",
  "reportVersion": 1,
  "status": "partial",
  "token": {
    "network": "solana",
    "mintAddress": "MINT_ADDRESS",
    "name": null,
    "symbol": null,
    "tokenProgram": "unknown"
  },
  "dataQuality": {
    "overall": "partial",
    "sections": {
      "security": "complete",
      "market": "partial",
      "transaction": "unavailable"
    }
  },
  "findings": [
    {
      "code": "MINT_AUTHORITY_ACTIVE",
      "category": "security",
      "severity": "warning",
      "status": "verified",
      "title": "Mint authority is active",
      "summary": "The mint account currently has a mint authority.",
      "evidence": {
        "authority": "AUTHORITY_ADDRESS"
      },
      "source": "solana_rpc",
      "observedAt": "2026-12-04T10:00:00Z",
      "methodVersion": "security-v1"
    }
  ],
  "createdAt": "2026-12-04T10:00:00Z"
}
```

Illustrative shape only; values must come from real data.

## 6. Quote request

`POST /api/v1/quotes`

```json
{
  "network": "solana",
  "inputMint": "INPUT_MINT",
  "outputMint": "OUTPUT_MINT",
  "amountRaw": "2000000000",
  "inputDecimals": 9
}
```

Response should include:
- Input/output mint and amount.
- Expected output raw amount and decimals.
- Provider and quote timestamp.
- Route summary.
- Price impact if returned.
- Fee information if returned.
- Slippage/minimum output only if returned or derived using an approved method.
- Warnings and expiry/freshness status.

Never assume Jupiter field names or units. Map from the current API schema and test conversion.

## 7. Pagination

Use cursor pagination for large histories/trades where supported. Return `nextCursor` when more records exist. Validate page size and impose server maximum.

## 8. API contract governance

- Maintain OpenAPI specification or equivalent contract definitions.
- Share TypeScript DTOs through `packages/api-contracts` only for serialisable public contracts.
- Rust remains authoritative for business logic.
- Add contract tests for request validation and response shape.
- Breaking changes require versioning or coordinated frontend/backend release.
