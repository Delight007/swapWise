# Frontend Architecture

## 1. Stack

- Next.js App Router
- React + TypeScript (strict mode)
- **Tailwind CSS v4** as the only primary styling framework; use utility classes throughout the frontend.
- TanStack React Query for server state
- Axios for HTTP transport
- Zustand only for small client/UI state
- React Hook Form + Zod for forms
- TradingView Lightweight Charts for OHLCV/candlesticks
- Recharts for secondary dashboard charts
- Lucide React for icons
- Sonner for toast notifications
- Playwright for browser E2E tests
- Vitest + React Testing Library for component/unit tests

Verify current compatible package versions before installation. Do not pin stale versions from old tutorials.

## 2. App routes

```text
/
 /how-it-works
 /methodology
 /app
 /app/overview
 /app/investigate
 /app/tokens/[mint]
 /app/investigations/[investigationId]
 /app/markets
 /app/watchlist
 /app/history
 /app/settings
 /login
 /privacy
 /terms
```

Use route groups/layouts where helpful. Public marketing pages and authenticated app shell should have separate layouts.

## 3. Feature-first source structure

```text
apps/web/src/
├── app/
│   ├── (marketing)/
│   ├── (auth)/
│   └── (workspace)/
├── components/
│   ├── ui/
│   ├── layout/
│   ├── feedback/
│   └── data-display/
├── features/
│   ├── token-search/
│   ├── token-overview/
│   ├── market-data/
│   ├── security-investigation/
│   ├── market-analysis/
│   ├── transaction-quote/
│   ├── investigation-report/
│   ├── watchlist/
│   ├── history/
│   └── realtime/
├── lib/
│   ├── axios.ts
│   ├── query-client.ts
│   ├── formatters/
│   └── constants/
├── providers/
├── stores/
├── hooks/
├── types/
└── styles/
    ├── globals.css
    └── design-tokens.css (optional; use only if tokens are intentionally separated)
```

Each feature should own its components, hooks, services, schemas and types. Avoid a giant shared components folder containing business-specific components.

## 4. State ownership

- TanStack Query: all remote/server data, loading/error states, cache and refetch.
- Zustand: transient UI preferences only (sidebar state, selected display preferences, temporary UI state).
- URL/search params: shareable filters, token mint, timeframe where useful.
- Form state: React Hook Form.
- Do not duplicate API responses in Zustand.
- WebSocket updates should update the relevant query cache or a dedicated bounded live-data store; define one source of truth per displayed value.

## 5. Axios

Create one Axios instance:
- Base URL from public backend URL.
- Timeout.
- JSON defaults.
- Central response/error normalisation.
- Request correlation ID if supported.
- Auth token injection only through approved secure auth mechanism.
- Never place provider API keys in frontend environment variables.

Services should be feature-specific, e.g. `investigation.api.ts`, not scattered raw Axios calls inside components.

## 6. React Query

- Use stable query keys.
- Define query options centrally per feature.
- Set `staleTime` based on data class.
- Use retries only for safe idempotent reads and transient errors.
- Mutations invalidate only affected query keys.
- Use cancellation/AbortSignal for searches and route changes.
- Avoid repeated polling where a WebSocket stream is active.
- Never cache user-private data under a key that omits user identity/session scope.

Example query key convention:
`['token', mint, 'overview']`
`['token', mint, 'ohlcv', poolAddress, timeframe]`
`['investigation', investigationId]`
`['watchlist', userId]`

## 7. Rendering strategy

- Use Server Components for public/static marketing content where appropriate.
- Use Client Components for interactive search, charts, wallet connection and live updates.
- Keep client boundaries narrow.
- Avoid making the entire app a Client Component unnecessarily.
- Ensure chart libraries are dynamically loaded if they require browser APIs.

## 8. Loading and error states

Every data-driven page must implement:
- Initial skeleton.
- Empty state.
- Partial data state.
- Stale data state.
- Provider unavailable state.
- Retry action where appropriate.
- Mobile layout.
- Accessible labels and keyboard operation.

Never show `0` when data is missing. Use “Unavailable” or “Not provided by source”.

## 9. Styling implementation rules

- Tailwind CSS v4 is mandatory for all frontend styling.
- Use Tailwind utility classes in JSX/TSX for layout, spacing, typography, colors, borders, responsive behaviour and states.
- Define the SwapWise design tokens centrally in the global CSS using Tailwind v4 `@theme` variables and/or CSS custom properties.
- Prefer semantic project utilities such as `bg-sw-bg`, `text-sw-text`, `border-sw-border` and `bg-sw-primary` over scattered arbitrary hex values.
- Build reusable primitives in `components/ui` (Button, Card, Input, Badge, Skeleton, Dialog, Tooltip, Tabs, Dropdown, etc.). Components may compose Tailwind classes; avoid repeating large class strings across pages.
- Do not add Bootstrap, Material UI, Chakra UI, NativeWind, styled-components or another competing styling framework.
- Do not follow Tailwind v3 setup instructions. Do not add a `tailwind.config.js` unless a verified v4 requirement specifically needs a JavaScript configuration file.
- Keep custom CSS limited to global resets, theme tokens, accessibility/reduced-motion rules and cases Tailwind cannot express cleanly. CSS Modules are an exception, not the default.
- Never construct Tailwind class names dynamically from fragments (for example, `bg-${color}-500`). Use complete class strings or explicit maps so Tailwind can detect them.

## 10. Frontend quality rules

- No `any` unless justified and isolated.
- Avoid giant page components.
- Components should have one clear responsibility.
- Business calculations belong in backend or shared pure domain utilities, not UI render functions.
- No direct provider API calls from browser.
- No fake production values.
- Use semantic HTML and accessible interactions.
- Keep formatting logic centralised.
