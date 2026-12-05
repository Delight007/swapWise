# Realtime and WebSocket Architecture

## 1. Purpose

Realtime improves the market experience but is not required for the core investigation workflow. REST must remain the reliable baseline.

## 2. Realtime use cases

Appropriate:
- Selected token price updates.
- Active chart candle updates.
- Recent trade feed.
- Watchlist price updates within subscription limits.
- Solana account/transaction state updates.
- Transaction confirmation if optional execution is implemented.

Not required as continuous streams:
- Holder distribution.
- Token metadata.
- Mint/freeze authority report.
- Full investigation report.
- Historical OHLCV.

## 3. Provider-independent design

Define a market stream adapter interface. Verify CoinGecko WebSocket entitlement, network coverage, endpoint and rate limits against the actual hackathon account. If unavailable, select a supported alternative only after owner approval.

Solana RPC WebSockets are for chain PubSub events such as account and signature/log subscriptions; they are not general market price feeds.

## 4. Server architecture

- One upstream connection manager per provider/account as appropriate.
- Subscription registry keyed by asset/pool and stream type.
- Reference counts so multiple clients can share one upstream subscription.
- Broadcast only to authorised/eligible client subscriptions.
- Backpressure and bounded channels.
- Unsubscribe when no client needs a stream.
- Reconnect with exponential backoff and jitter.
- On reconnect, fetch REST snapshot before marking stream live.
- Validate event ordering/timestamps where possible.
- Prevent duplicate event processing.

## 5. Client protocol

Example client subscription:
```json
{
  "type": "subscribe",
  "channel": "token.price",
  "mint": "MINT_ADDRESS",
  "pool": "POOL_ADDRESS"
}
```

Example server event:
```json
{
  "type": "token.price",
  "mint": "MINT_ADDRESS",
  "pool": "POOL_ADDRESS",
  "price": "0.00482",
  "quoteCurrency": "USD",
  "source": "provider_name",
  "observedAt": "2026-12-04T10:00:00Z",
  "receivedAt": "2026-12-04T10:00:01Z",
  "sequence": 123
}
```

Example status event:
```json
{
  "type": "connection.status",
  "status": "reconnecting",
  "reason": "upstream_disconnected"
}
```

These are proposed internal contracts, not provider payloads.

## 6. Client rules

- One shared WebSocket client/provider.
- Components register/unregister subscriptions through hooks.
- Do not create one socket per chart/card.
- Update bounded live state or targeted React Query cache.
- Do not persist every tick to PostgreSQL.
- Throttle visual updates if event frequency is excessive.
- On reconnect, REST-resnapshot and reconcile.
- Show live/delayed/reconnecting/disconnected status.
- Mark displayed data stale after configured timeout.

## 7. Security and operations

- Validate origin and authentication policy.
- Enforce subscription allowlist.
- Limit subscriptions per connection/user.
- Validate all subscription payloads.
- Do not allow arbitrary provider URLs or arbitrary account subscriptions.
- Add heartbeat/ping handling.
- Set maximum message size.
- Close idle/abusive connections.
- Track connection count, upstream disconnects, reconnects and dropped events.

## 8. Delivery priority

Implement REST snapshots and historical charts first. Add realtime after the relevant page and data model work reliably. Real-time provider selection is blocked until entitlement and capability verification.
