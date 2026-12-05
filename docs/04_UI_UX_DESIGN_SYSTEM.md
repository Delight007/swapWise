# UI/UX Design System

## 1. Brand direction

SwapWise should feel like a premium, trustworthy consumer fintech research product. It must not look like a generic trading terminal or a copy of TrustLink.

**Brand phrase:** Understand before you swap.

Visual personality:
- Clear, calm, confident and evidence-led.
- Light-first interface.
- Warm neutral surfaces.
- Deep green/teal as brand anchors.
- Colour used semantically, not decoratively.
- Charts are readable and not overly dense.
- Technical detail progressively disclosed.

## 2. Suggested palette

These are initial design tokens. The owner may approve adjustments before final UI implementation.

```css
:root {
  --sw-bg: #F6F8F5;
  --sw-surface: #FFFFFF;
  --sw-surface-muted: #EDF3EF;
  --sw-primary: #087E6E;
  --sw-primary-hover: #06695C;
  --sw-deep: #123D35;
  --sw-accent: #56B99A;
  --sw-text: #172B25;
  --sw-text-muted: #66766F;
  --sw-border: #DDE6E0;
  --sw-warning: #B7791F;
  --sw-warning-bg: #FFF5DF;
  --sw-danger: #C4474D;
  --sw-danger-bg: #FDECEE;
  --sw-success: #16845B;
  --sw-success-bg: #E8F6EF;
  --sw-info: #3478A5;
  --sw-info-bg: #EAF3FA;
}
```

Use semantic tokens in components. Do not scatter raw hex values across files.

## 3. Typography

Suggested:
- Headings: Manrope or Sora.
- Body/UI: Inter.
- Numbers: tabular numerals for prices and metrics.

Typography hierarchy:
- Marketing hero: large, restrained, readable.
- Page title: 28–36px desktop, responsive smaller on mobile.
- Section title: 18–22px.
- Card title: 14–16px.
- Body: 14–16px.
- Metadata: 12–13px.

Avoid too many font weights. Maintain readable line height.

## 4. Spacing and layout

- 4px base spacing scale.
- Desktop workspace max width around 1440px.
- Sidebar around 240–260px where used.
- Main content uses responsive grid.
- Card padding 16–24px.
- Card radius 14–18px.
- Inputs/buttons radius 10–12px.
- Borders subtle; use shadows sparingly.
- Mobile uses compact navigation and stacked content.

## 5. Tailwind CSS v4 styling standard

**Tailwind CSS v4 is the mandatory and primary styling system for SwapWise.** All pages and reusable components must use Tailwind utility classes. Do not use NativeWind (SwapWise is a web app), Bootstrap, Material UI, styled-components or another competing styling framework.

- Use the official Tailwind CSS v4 + Next.js installation guide.
- Import Tailwind with `@import "tailwindcss";` in the global stylesheet.
- Configure the PostCSS plugin as `@tailwindcss/postcss`.
- Define brand tokens centrally using CSS custom properties and Tailwind v4 `@theme` variables.
- Prefer semantic utilities such as `bg-sw-bg`, `text-sw-text`, `border-sw-border`, `bg-sw-primary` and `text-sw-muted`.
- Use responsive variants (`sm:`, `md:`, `lg:`, `xl:`), state variants (`hover:`, `focus-visible:`, `disabled:`) and dark-mode variants only if dark mode is explicitly designed and approved.
- Avoid arbitrary values when a design token or standard utility exists.
- Do not build class names by concatenating fragments such as `bg-${tone}-500`; use complete class strings or explicit maps.
- Extract repeated patterns into reusable React components, not giant repeated class strings.
- Use custom CSS only for global tokens, resets, accessibility/reduced-motion support and effects that are awkward or impossible with utilities. CSS Modules are exceptional.
- Do not use inline `style` for ordinary visual styling.
- Keep chart-specific overrides scoped and document why they are necessary.

### Tailwind v4 theme token example

```css
@import "tailwindcss";

:root {
  --sw-bg: #F6F8F5;
  --sw-surface: #FFFFFF;
  --sw-surface-muted: #EDF3EF;
  --sw-primary: #087E6E;
  --sw-primary-hover: #06695C;
  --sw-deep: #123D35;
  --sw-accent: #56B99A;
  --sw-text: #172B25;
  --sw-text-muted: #66766F;
  --sw-border: #DDE6E0;
  --sw-warning: #B7791F;
  --sw-danger: #C4474D;
  --sw-success: #16845B;
}

@theme inline {
  --color-sw-bg: var(--sw-bg);
  --color-sw-surface: var(--sw-surface);
  --color-sw-surface-muted: var(--sw-surface-muted);
  --color-sw-primary: var(--sw-primary);
  --color-sw-primary-hover: var(--sw-primary-hover);
  --color-sw-deep: var(--sw-deep);
  --color-sw-accent: var(--sw-accent);
  --color-sw-text: var(--sw-text);
  --color-sw-muted: var(--sw-text-muted);
  --color-sw-border: var(--sw-border);
  --color-sw-warning: var(--sw-warning);
  --color-sw-danger: var(--sw-danger);
  --color-sw-success: var(--sw-success);
}
```

This makes semantic utilities available, for example `bg-sw-bg`, `bg-sw-surface`, `text-sw-text`, `text-sw-muted`, `border-sw-border` and `bg-sw-primary`.

Example:
```css
:focus-visible {
  outline: 2px solid var(--sw-primary);
  outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    scroll-behavior: auto !important;
    animation-duration: 0.01ms !important;
    transition-duration: 0.01ms !important;
  }
}
```

## 6. Status semantics

- Green: verified/positive operational state, not “safe investment”.
- Amber: warning or elevated concern.
- Red: critical finding or failed state.
- Blue: informational.
- Grey: unavailable/unknown/neutral.

Never use green risk badges to imply a token is safe. Prefer explicit labels such as “No issue detected in this check” and explain the check's scope.

## 7. Charts

Primary chart: TradingView Lightweight Charts for OHLCV/candlestick and volume.

Secondary charts: Recharts for distribution, dashboard summaries and small analytical views.

Every chart must show:
- Token and pool identity.
- Quote currency.
- Timeframe.
- Data source.
- Last updated time.
- Loading/empty/error states.
- Clear distinction between historical and live values.

Do not render a chart from fabricated values in production.

## 8. Layout patterns

### Public landing
- Header and clear CTA.
- Hero with concise value proposition.
- How it works (three investigation steps).
- Product feature sections.
- Example report preview labelled illustrative.
- Methodology/trust section.
- Footer with docs, privacy and terms.

### Workspace
- Desktop sidebar.
- Top bar with search, network indicator and profile.
- Mobile bottom navigation or compact drawer.
- Main content with clear section hierarchy.

### Investigation report
- Token identity header.
- Data quality strip.
- Summary.
- Security findings.
- Market findings/charts.
- Transaction quote section.
- Evidence/source details.
- Actions: save, refresh, share if supported.

## 9. Motion

Use subtle motion only:
- Page transitions short and restrained.
- Chart updates should not cause layout shifts.
- Skeleton shimmer should be low contrast.
- Respect reduced-motion preference.
- No distracting animated gradients or constant motion.
