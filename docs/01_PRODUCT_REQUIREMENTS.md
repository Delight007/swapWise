# Product Requirements Document (PRD)

## 1. Product summary

SwapWise is a Solana-focused token investigation and transaction-intelligence web application. It helps users understand a token, its market behaviour and the implications of a specific proposed swap before they decide what to do.

**Product promise:** Understand before you swap.

SwapWise combines data from CoinGecko, Solana RPC and Jupiter, validates the information, performs deterministic analysis in its Rust backend, and presents the results in an understandable report.

## 2. Problem statement

A person considering a Solana token swap often needs to visit multiple tools to identify the correct token, inspect authorities, understand holder concentration, review liquidity and trading activity, study price history, and estimate the effect of their intended trade. The information is fragmented and often difficult for non-experts to interpret.

SwapWise reduces this fragmentation by providing a single investigation workflow with traceable evidence.

## 3. Goals

### Primary goals
- Make token identity and investigation straightforward.
- Present token security and ownership indicators with evidence.
- Present useful market and pool context.
- Let a user evaluate a specific swap amount using a live Jupiter quote.
- Explain findings in plain language without unsupported certainty.
- Make data freshness and unavailable information visible.
- Provide a clean, responsive, reliable web experience.

### Secondary goals
- Allow signed-in users to save investigations.
- Allow users to maintain watchlists.
- Provide live market updates when supported.
- Allow comparison of historical investigations.

## 4. Non-goals for initial release

- Automated trading or trading bots.
- Buy/sell recommendations or guaranteed predictions.
- Custom machine-learning model training.
- Copy trading, portfolio automation or social trading.
- Multi-chain support at launch.
- Custom Solana/Anchor smart contract.
- Custody of user assets.
- Storing private keys or seed phrases.
- Building a proprietary DEX or routing engine.

## 5. Target users

### Beginner token explorer
Needs plain-language explanations, guided workflow, visible warnings and clear definitions.

### Experienced Solana user
Needs mint-level accuracy, pool selection, market data, holder information, transaction quote details and timestamps.

The interface must support both: concise summary first, expandable technical evidence second.

## 6. Core user journeys

### Journey A: Investigate by mint address
1. User opens dashboard or investigation page.
2. User pastes a Solana mint address.
3. Frontend validates basic format and sends request to backend.
4. Backend verifies mint account and token program on Solana.
5. Backend resolves token and available market pools using supported providers.
6. User selects the intended pool where multiple relevant pools exist.
7. Backend gathers market and security data.
8. Validation pipeline checks source, identity, freshness, completeness and consistency.
9. Deterministic engines produce findings.
10. Frontend displays the report and allows the user to inspect evidence.

### Journey B: Search by token name or symbol
1. User searches a name or symbol.
2. Backend returns candidate tokens with network and mint address.
3. UI makes the mint address prominent.
4. User selects the exact token.
5. Continue with Journey A.
Never silently select a token based on symbol alone.

### Journey C: Evaluate an intended swap
1. User selects input and output mints.
2. User enters amount and input denomination.
3. Backend validates amount and token decimals.
4. Backend requests a current Jupiter quote.
5. Backend normalises the quote and calculates/display fields only when formulas are defined.
6. UI displays expected output, route, price impact, slippage/minimum received where returned, fee details and quote timestamp.
7. UI clearly says quote is time-sensitive and not a guarantee.
8. Quote refreshes when amount, pair or relevant quote parameters change.

### Journey D: Save and revisit
1. Authenticated user saves report or adds token to watchlist.
2. Backend associates the record with the authenticated user.
3. User can reopen historical report with original timestamps.
4. UI clearly labels historical report as historical and offers a new investigation.

### Journey E: Monitor a token
1. User opens a token detail page or watchlist.
2. Frontend requests a current snapshot.
3. Realtime service subscribes to eligible provider stream(s), if supported.
4. Updates are validated and broadcast to subscribed clients.
5. UI marks stream state as live, delayed, reconnecting or disconnected.
6. On reconnect, fetch a fresh REST snapshot before resuming live presentation.

## 7. Functional requirements

### FR-001 Token identity
- Accept valid Solana mint addresses.
- Verify account existence and owning token program via Solana RPC.
- Distinguish legacy SPL Token and Token-2022 where applicable.
- Never use symbol as the canonical token identifier.
- Display network, mint address and selected pool.

### FR-002 Token discovery
- Search by mint address, name or symbol when provider supports it.
- Return candidate matches with clear identity information.
- Handle duplicate symbols and no-result states.
- Rate-limit and validate search requests.

### FR-003 Market overview
- Display current price, market cap/FDV when available, liquidity, volume, price change, transactions and selected pool.
- Each metric must have source and observation timestamp.
- Missing values display as unavailable, not zero.

### FR-004 Historical charts
- Support OHLCV when available from provider.
- Support appropriate time ranges based on provider limits.
- Show price candles and volume.
- Identify pool, quote currency, timeframe and data source.
- Do not fabricate candles or interpolate missing observations without explicit methodology.

### FR-005 Security investigation
- Verify mint account and token program.
- Inspect mint authority and freeze authority.
- Inspect supported Token-2022 extensions.
- Retrieve holder distribution only from a provider/source that supports it.
- Flag concentration using configurable, documented thresholds.
- Account for known pool, burn, exchange, treasury or program accounts where classification is reliable.
- Distinguish verified, calculated, estimated, unavailable and conflicting findings.

### FR-006 Market analysis
- Calculate price changes, volume changes, liquidity changes and volatility using defined formulas.
- Show buy/sell counts or volumes only when provider definitions are known.
- Detect unusual changes only with explicit baseline and method.
- Avoid future-price predictions and unsupported causal statements.

### FR-007 Transaction intelligence
- Request Jupiter quote for exact pair and amount.
- Display expected output, route, quote time, price impact and fee/other fields returned by provider.
- Display slippage/minimum output only when the API returns or the application safely derives it under a documented rule.
- Refresh quote before any optional execution.
- Quote-only mode must work without wallet connection.

### FR-008 Investigation report
- Consolidate token identity, security findings, market findings and transaction findings.
- Include source, timestamp, status, method and explanation for each finding.
- Preserve individual critical warnings even if overall summary appears moderate.
- Do not display a composite score until scoring methodology is approved and documented.
- If a score is introduced, show its component breakdown and limitations.

### FR-009 Dashboard
- Search/investigate entry point.
- Market overview.
- Trending/discovery section based on transparent ranking criteria.
- Recently investigated section for authenticated users.
- Watchlist section.
- Market activity section.
- All market data must be sourced, timestamped and labelled.

### FR-010 Watchlist
- Authenticated user can add/remove tokens.
- Prevent duplicate entries per user.
- Show latest available market snapshot and freshness.
- Live updates are optional and subscription-limited.

### FR-011 Investigation history
- Save investigation metadata and findings for authenticated users.
- Historical reports retain original timestamps and provider references.
- Provide “Run new investigation” action.

### FR-012 Realtime
- Real-time support is capability-based and provider-independent.
- Stream price/OHLCV/trades only where source supports it and account entitlement is confirmed.
- Solana RPC subscriptions are for on-chain account/transaction events, not a substitute for general market price feeds.
- Implement reconnect, resnapshot, unsubscribe and stale-state behaviour.

### FR-013 Authentication
- Public investigation and quote-only access may be available without login, subject to rate limits.
- Login is required for saved history/watchlists and user-specific settings.
- Wallet sign-in is optional and must use a secure sign-message challenge if adopted.
- Connecting a wallet is not transaction approval.

### FR-014 Optional swap execution
- Not part of the baseline release.
- Requires explicit owner approval, security review, wallet adapter decision, transaction review UX, fresh quote, signing and execution handling.
- User signs locally through wallet; server never receives private key/seed phrase.
- Use current Jupiter API flow verified at implementation time.

## 8. Non-functional requirements

- Type-safe frontend/backend contracts.
- Provider timeouts and bounded retries.
- Rate limits and request validation.
- Structured logs without secrets.
- No user-specific cache leakage.
- Accessible keyboard navigation and semantic controls.
- Responsive layouts for mobile, tablet and desktop.
- Clear loading, empty, partial-data, error and disconnected states.
- Test coverage for calculations and provider parsing.
- Security checks for all external inputs.
- Graceful degradation when one provider is unavailable.

## 9. Product success criteria

- A user can investigate a valid Solana mint end-to-end.
- A report never labels unavailable data as safe/zero.
- Every displayed finding has source and timestamp.
- Token identity is unambiguous.
- Charts use real provider data or are clearly labelled fixtures in test/demo environments.
- Jupiter quote is tied to exact input/output mint and amount.
- Stale/disconnected realtime data is visibly marked.
- Critical user journeys pass integration and end-to-end tests.

## 10. Release priorities

P0: token identity, market retrieval, Solana authority checks, data validation, investigation report, historical charts, quote-only Jupiter flow.

P1: authentication, saved reports, watchlists, market discovery dashboard.

P2: real-time market streaming after entitlement verification, advanced comparison, notifications.

P3: optional wallet execution only after approval and security review.
