# Tailwind CSS v4 Implementation Guide

**Status:** Required frontend standard  
**Applies to:** `apps/web` (Next.js responsive web application)  
**Version family:** Tailwind CSS v4

## 1. Decision

SwapWise uses Tailwind CSS v4 as its primary and standard styling framework. This is a web application, so NativeWind is not applicable.

Do not introduce Bootstrap, Material UI, Chakra UI, styled-components, Emotion or another competing styling system. Small amounts of plain CSS are allowed for global tokens, accessibility rules and cases that are not practical with utilities.

## 2. Installation

First inspect the repository and the actual package name declared in `apps/web/package.json`. Use pnpm because this project is a pnpm workspace.

From the repository root, install the dependencies into the web workspace. Replace `web` with the actual workspace package name if it differs:

```bash
pnpm --filter web add -D tailwindcss @tailwindcss/postcss postcss
```

Do not blindly reinstall packages if the existing project already has a valid Tailwind v4 setup. Inspect versions and configuration first.

## 3. PostCSS configuration

Create or update `apps/web/postcss.config.mjs` (or the configuration location already used by the app):

```js
const config = {
  plugins: {
    "@tailwindcss/postcss": {},
  },
};

export default config;
```

Do not configure `tailwindcss` itself as the PostCSS plugin. In v4, use `@tailwindcss/postcss`.

## 4. Global stylesheet

In `apps/web/src/app/globals.css` (adjust only if the repository uses a different App Router location), begin with:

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
  --sw-warning-bg: #FFF5DF;
  --sw-danger: #C4474D;
  --sw-danger-bg: #FDECEE;
  --sw-success: #16845B;
  --sw-success-bg: #E8F6EF;
  --sw-info: #3478A5;
  --sw-info-bg: #EAF3FA;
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
  --color-sw-warning-bg: var(--sw-warning-bg);
  --color-sw-danger: var(--sw-danger);
  --color-sw-danger-bg: var(--sw-danger-bg);
  --color-sw-success: var(--sw-success);
  --color-sw-success-bg: var(--sw-success-bg);
  --color-sw-info: var(--sw-info);
  --color-sw-info-bg: var(--sw-info-bg);
}

html {
  scroll-behavior: smooth;
}

body {
  background: var(--sw-bg);
  color: var(--sw-text);
}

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
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
  }
}
```

If tokens change during design review, update the central token definitions; do not scatter new hex values through components.

## 5. Root layout

The App Router root layout must import the global stylesheet once:

```tsx
import "./globals.css";

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
```

Preserve existing metadata, providers, fonts and layout logic when integrating this example. Do not replace the actual root layout with this minimal snippet.

## 6. Utility usage examples

```tsx
<section className="min-h-screen bg-sw-bg text-sw-text">
  <div className="mx-auto w-full max-w-7xl px-4 py-8 sm:px-6 lg:px-8">
    <div className="rounded-2xl border border-sw-border bg-sw-surface p-5 shadow-sm">
      <p className="text-sm font-medium text-sw-muted">Token overview</p>
      <h1 className="mt-2 text-2xl font-semibold tracking-tight">
        Market investigation
      </h1>
      <button className="mt-5 rounded-xl bg-sw-primary px-4 py-2.5 text-sm font-semibold text-white transition-colors hover:bg-sw-primary-hover focus-visible:outline-2">
        Investigate token
      </button>
    </div>
  </div>
</section>
```

Use responsive and state variants intentionally. Example: `grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3`.

## 7. Component styling conventions

Create reusable primitives under `src/components/ui/`, for example:

- `Button`
- `IconButton`
- `Input`
- `Select`
- `Card`
- `Badge`
- `Tabs`
- `Dialog`
- `DropdownMenu`
- `Tooltip`
- `Skeleton`
- `EmptyState`
- `ErrorState`
- `DataFreshnessBadge`

Guidelines:
- Components expose typed props and sensible variants.
- Keep variants explicit; do not build class names by string fragments.
- Use a small class-merging helper only if the team decides it is needed; do not add dependencies without review.
- Business-specific components remain inside their feature folder.
- Do not create a generic component for a one-off element unless reuse or consistency justifies it.

## 8. Prohibited patterns

Do not:
- Use Tailwind v3 `@tailwind` directives.
- Follow tutorials that require `npx tailwindcss init -p` for the v4 setup.
- Add `tailwind.config.js` automatically without a documented reason.
- Write `className={`bg-${color}-500`}` or similar dynamic fragments.
- Put ordinary styles in inline `style` props.
- mix Tailwind with another full styling framework.
- copy large sets of raw CSS from design templates without understanding their scope.
- use arbitrary values where a design token already exists.

## 9. Verification checklist

Before feature implementation, Devin must:

1. Confirm the installed Tailwind major version is v4.
2. Confirm `@tailwindcss/postcss` is configured.
3. Confirm the global stylesheet imports `tailwindcss`.
4. Confirm the root layout imports the global stylesheet.
5. Render a small test page using semantic utilities such as `bg-sw-bg`, `text-sw-text` and `bg-sw-primary`.
6. Run the web app's lint/typecheck/build scripts that actually exist in `package.json`.
7. Confirm responsive utility classes work at mobile and desktop widths.
8. Report exact files changed and commands/results.
9. Stop and request approval before moving on to the full design-system or page implementation.

## 10. Official documentation

- Tailwind CSS v4 + Next.js: https://tailwindcss.com/docs/installation/framework-guides/nextjs
- Tailwind CSS framework guides: https://tailwindcss.com/docs/installation/framework-guides
- Tailwind CSS PostCSS installation: https://tailwindcss.com/docs/installation/using-postcss
- Next.js CSS guide: https://nextjs.org/docs/app/getting-started/css
