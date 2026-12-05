# Testing, QA and Acceptance

## 1. Workflow

For every feature:
1. Devin reads relevant docs and current repository state.
2. Devin proposes a small implementation plan.
3. Owner reviews and approves.
4. Implement only the approved scope.
5. Run formatter, lint, type checks and tests.
6. Perform integration test against provider sandbox/devnet or controlled fixtures.
7. Perform UI review at desktop/tablet/mobile widths.
8. Update QA checklist and docs.
9. Report files changed, commands run, results, known limitations.
10. Wait for owner approval before next feature.

## 2. Frontend tests

- Component rendering and interaction.
- Search validation and duplicate symbols.
- Loading/empty/error/partial states.
- Query key correctness and cache invalidation.
- WebSocket reconnect and stale indicator.
- Responsive navigation.
- Keyboard accessibility.
- Chart empty/error handling.

## 3. Backend tests

- Unit tests for domain calculations.
- Provider response parsing fixtures.
- Validation and freshness policy.
- Mint address validation.
- Token account parsing.
- Token-2022 extension parsing.
- Decimal/base-unit conversion.
- Jupiter quote normalisation.
- Error mapping.
- Repository ownership enforcement.

## 4. Integration tests

- Frontend to Rust API.
- Rust to PostgreSQL.
- Rust provider adapters using mocked HTTP.
- Solana RPC against devnet/test fixtures where applicable.
- Jupiter quote request with supported real test pair when available.
- Realtime subscribe/unsubscribe/reconnect.

## 5. End-to-end scenarios

### E2E-001 Valid mint investigation
Expected: correct mint identity, report generated, findings have sources/timestamps.

### E2E-002 Invalid mint
Expected: validation error, no provider-heavy fan-out.

### E2E-003 Duplicate token symbols
Expected: candidate list; user chooses mint explicitly.

### E2E-004 Missing holder data
Expected: unavailable/partial status, never zero concentration.

### E2E-005 Stale market response
Expected: stale badge and no claim of live data.

### E2E-006 Conflicting source data
Expected: conflict surfaced, no silent averaging.

### E2E-007 Jupiter quote
Expected: exact pair/amount, quote timestamp, expected output and returned route data.

### E2E-008 Provider outage
Expected: partial report where possible, retryable error for unavailable section.

### E2E-009 Historical report
Expected: original timestamps retained and report labelled historical.

### E2E-010 WebSocket disconnect
Expected: reconnect state, fresh REST snapshot, live state only after recovery.

## 6. QA record template

For each feature record:
- Feature ID/name.
- Build commit/hash.
- Environment.
- Test commands.
- Unit result.
- Integration result.
- E2E result.
- Manual UI result.
- Known defects.
- Data/provider limitations.
- Approval status.

## 7. Release gates

Do not release if:
- Secrets appear in repository or frontend bundle.
- Wrong mint can be silently selected.
- Missing data is rendered as zero or safe.
- Findings lack source/timestamp.
- Transaction amount conversion is inaccurate.
- Quote is represented as guaranteed.
- User-private data can be accessed by another user.
- Critical routes fail on mobile.
- Production contains unlabelled fake data.
