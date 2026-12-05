# Market Data, Validation and Deterministic Analysis

## 1. Provider responsibilities

### CoinGecko
Primary source for supported token market data, pools, OHLCV, trades and supported on-chain metrics. Verify exact endpoint, chain coverage, plan limits, caching/update cadence and account entitlements.

### Solana RPC
Authoritative source for account state and transaction/account subscriptions. Use an appropriate reliable RPC provider for production; public endpoints may have rate and reliability limits.

### Jupiter
Source for swap quote/route data and optional transaction execution. Quote response must be tied to exact input mint, output mint and raw amount.

## 2. Data quality classifications

- `verified`: direct source fact successfully validated.
- `calculated`: derived using a documented formula from valid inputs.
- `estimated`: assumptions or incomplete inputs are involved.
- `unavailable`: required data is missing or unsupported.
- `stale`: data exceeds freshness policy.
- `conflicting`: sources disagree beyond defined tolerance.

Do not collapse these statuses into a single “safe/unsafe” label.

## 3. Validation pipeline

1. Source validation: expected provider, endpoint and response schema.
2. Identity validation: correct network, mint, pool and quote currency.
3. Freshness validation: observed/fetched timestamps and provider update cadence.
4. Completeness validation: required fields exist.
5. Range validation: reject impossible values, malformed amounts and invalid decimals.
6. Consistency validation: compare related fields and time series.
7. Cross-source validation: compare only equivalent assets, pools, currencies and time windows.
8. Quality decision: verified, partial, stale, conflicting or unavailable.

Do not average conflicting market prices without a defined methodology.

## 4. Security checks

### Mint account
- Verify account exists.
- Verify owning token program.
- Parse mint data using a maintained, tested parser.
- Read decimals and supply.
- Read mint authority and freeze authority.
- Report authority presence accurately.

### Token-2022
- Detect token program and supported extensions.
- Implement extension parsers with tests.
- Report unsupported extensions as unknown/unavailable rather than silently ignoring them.
- Explain the capability and its relevance without asserting malicious intent.

### Holder concentration
- Use a provider endpoint that explicitly supports holder distribution.
- Define denominator (circulating supply, total supply or provider-defined supply).
- Exclude or separately classify known pool/burn/program/treasury accounts only when classification is supported.
- Report top-N concentration and timestamp.
- If provider coverage is incomplete, mark estimated/partial.
- Do not claim wallet identity or beneficial ownership.

### Liquidity
- Tie liquidity to selected pool and quote currency.
- Distinguish total pool value from one-sided liquidity.
- Show pool address and observation time.
- Compare intended trade size to available liquidity only using a documented calculation.
- Do not claim “locked” or “burned” without direct verifiable evidence.

## 5. Market calculations

Every metric requires a method specification and tests.

Examples:
- Price change over interval: `(current_price / reference_price - 1) * 100`, provided both prices use the same pool/quote basis.
- Volume change: compare equivalent interval volumes.
- Liquidity change: compare equivalent pool snapshots and units.
- Volatility: define exact return series and estimator before implementation.
- Buy/sell volume: use provider's classification and disclose its definition.

Do not infer causation from correlation. “Volume increased while liquidity decreased” is an observation; “a crash is coming” is an unsupported prediction.

## 6. Risk assessment

Initial report should prioritise explicit findings and severity labels. Do not implement arbitrary 0–100 weights without owner approval and validation.

Critical individual findings must remain visible even if the overall report summary is moderate.

Any later composite score must document:
- Input findings.
- Weight rationale.
- Thresholds.
- Missing-data handling.
- Calibration against a reviewed token sample.
- Versioning.
- Known limitations.

## 7. Transaction analysis

- Use Jupiter quote for exact token pair and raw amount.
- Convert base units using token decimals safely.
- Display returned values with their provider meaning.
- Distinguish price impact from slippage tolerance.
- Do not label expected output as guaranteed.
- Refresh quote before signing/execution.
- Show quote timestamp and route.
- Handle route unavailable, insufficient liquidity and provider rate-limit errors.

## 8. Evidence presentation

Every finding should provide:
- Finding code.
- Category.
- Severity.
- Status.
- Human-readable title and summary.
- Evidence values.
- Source.
- Observation timestamp.
- Calculation/method version.
- Limitations.

## 9. Testing data

Create a reviewed fixture set covering:
- Mint authority active.
- Mint authority revoked.
- Freeze authority active/revoked.
- Legacy SPL Token.
- Token-2022 with known extensions.
- High/low concentration.
- Missing holder data.
- Low liquidity.
- Stale market response.
- Conflicting pool observations.
- Invalid mint.
- Jupiter no-route response.

Fixtures must be labelled test fixtures and never appear as real production data.
