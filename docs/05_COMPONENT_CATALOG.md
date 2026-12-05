# Component Catalog and Page Decomposition

Components must remain small, reusable and independently testable. The page component composes feature components; it should not implement provider logic or analysis rules.

## 1. Shared application shell

- `AppShell`: authenticated workspace layout.
- `Sidebar`: desktop navigation.
- `MobileNavigation`: mobile navigation.
- `TopBar`: global search, network status and user menu.
- `PageHeader`: title, description and actions.
- `ContentContainer`: consistent max-width and spacing.
- `Breadcrumbs`: current location.
- `NetworkBadge`: Solana network label.
- `DataFreshnessBadge`: live/delayed/stale/unavailable state.

## 2. Public pages

### Landing page
- `MarketingHeader`
- `HeroSection`
- `HowItWorksSection`
- `FeatureGrid`
- `SampleReportPreview`
- `MethodologySection`
- `FAQSection`
- `MarketingFooter`

### Methodology page
- `MethodologyIntro`
- `EvidenceStatusLegend`
- `SecurityCheckExplanation`
- `MarketMetricExplanation`
- `RiskLimitations`
- `DataSourceList`

## 3. Dashboard

Route: `/app/overview`

- `DashboardHeader`
- `QuickInvestigationForm`
- `MarketOverviewGrid`
- `SolPriceCard` (only if provider data available)
- `TrendingTokensSection`
- `TrendingTokenCard`
- `WatchlistPreview`
- `RecentInvestigations`
- `MarketActivityFeed`
- `DashboardEmptyState`

Each card receives typed data via props. It does not fetch external data itself unless it owns a dedicated feature hook.

## 4. Token search

- `TokenSearchInput`
- `SearchResultsList`
- `TokenSearchResult`
- `TokenIdentitySummary`
- `MintAddressDisplay`
- `CopyAddressButton`
- `PoolSelector`
- `NoSearchResults`
- `SearchErrorState`

Search result must display enough identity details to prevent wrong-token selection.

## 5. Token overview

Route: `/app/tokens/[mint]`

- `TokenOverviewHeader`
- `TokenLogo`
- `TokenPriceSummary`
- `TokenMetricGrid`
- `TokenPriceChart`
- `ChartTimeframeSelector`
- `VolumeChart`
- `LiquidityHistoryChart`
- `PoolActivitySummary`
- `PoolSelector`
- `TokenMetadataPanel`

## 6. Security investigation

- `SecurityInvestigationPanel`
- `AuthorityStatusCard`
- `TokenProgramBadge`
- `Token2022ExtensionList`
- `HolderConcentrationPanel`
- `HolderDistributionChart`
- `LargeHolderTable`
- `PoolOwnershipContext`
- `FindingCard`
- `EvidenceDrawer`
- `FindingStatusBadge`

Each finding should support:
`title`, `status`, `severity`, `summary`, `evidence`, `source`, `observedAt`, `method`, `limitations`.

## 7. Market analysis

- `MarketAnalysisPanel`
- `PriceChangeCard`
- `VolumeChangeCard`
- `LiquidityChangeCard`
- `BuySellActivityPanel`
- `VolatilityPanel`
- `MarketEventTimeline`
- `MetricDefinitionTooltip`

Calculations must be supplied by backend response; components format and display only.

## 8. Transaction quote

- `SwapPairSelector`
- `TokenAmountInput`
- `QuoteRequestForm`
- `QuoteSummary`
- `ExpectedOutputCard`
- `PriceImpactCard`
- `SlippageDetails`
- `RouteDetails`
- `FeeBreakdown`
- `QuoteExpiryNotice`
- `RefreshQuoteButton`
- `WalletConnectGate` (only for optional execution)

Quote form must validate token pair, amount, decimals and supported route before request.

## 9. Investigation report

Route: `/app/investigations/[investigationId]`

- `InvestigationReportHeader`
- `ReportSummary`
- `DataQualityBanner`
- `SecurityFindingsSection`
- `MarketFindingsSection`
- `TransactionFindingsSection`
- `FindingCard`
- `EvidenceDrawer`
- `SourceAttribution`
- `ReportTimestamp`
- `RunNewInvestigationButton`
- `SaveReportButton`

## 10. Watchlist and history

- `WatchlistTable`
- `WatchlistTokenRow`
- `AddToWatchlistButton`
- `RemoveFromWatchlistButton`
- `InvestigationHistoryTable`
- `HistoryFilters`
- `HistoricalReportNotice`
- `EmptyWatchlistState`

## 11. Realtime components

- `RealtimeStatusIndicator`
- `LivePriceValue`
- `LiveTradeFeed`
- `LiveChartBridge`
- `ConnectionRecoveryNotice`

Components must not open unmanaged WebSocket connections individually. Use a shared realtime client/provider and subscription manager.

## 12. Component rules

- One component should have one clear responsibility.
- Prefer composition over huge prop-heavy components.
- Define props types explicitly.
- Keep provider calls in feature service/hooks.
- Keep formatting in shared formatters.
- Include tests for meaningful interaction and edge cases.
- Avoid premature abstraction; extract when reuse or complexity justifies it.
