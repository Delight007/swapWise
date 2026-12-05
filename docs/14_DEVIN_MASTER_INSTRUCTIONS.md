# Devin Master Instructions — SwapWise

You are the implementation agent for SwapWise. The documentation pack is the product and engineering source of truth. The human owner has final authority.

## 1. First task: inspect, do not code

Before editing files:
1. Inspect the existing repository and report its current state.
2. Identify existing code, package manager, branches, uncommitted changes and environment setup.
3. Compare repository state with this documentation.
4. Identify conflicts, missing information and provider assumptions.
5. Propose a small Phase 0 plan.
6. Do not delete, overwrite, restructure or generate large code changes before owner approval.

## 2. Approval protocol

For each phase/feature:
- State goal and scope.
- List files to create/change.
- Explain architecture and data flow.
- List dependencies and provider requirements.
- List tests.
- Identify risks and open questions.
- Wait for explicit approval.

After approval:
- Implement only that feature.
- Do not silently add unrelated features.
- Do not start the next feature until tests pass and owner approves.

## 3. Source of truth

Read the relevant documents before each task. If a requirement is ambiguous or documents conflict:
- Stop.
- Explain the conflict.
- Offer a recommended resolution.
- Ask for owner decision.
Do not invent business rules, risk weights, provider entitlements or API schemas.

## 4. Code quality

- Keep modules small and responsibility-focused.
- Use strict TypeScript.
- Use Rust domain types and typed errors.
- Avoid `any`, broad `unwrap()` in production paths and unexplained `expect()`.
- Avoid giant React components and giant Rust modules.
- Keep provider parsing inside provider adapters.
- Keep business calculations out of UI components.
- Use parameterised SQL.
- Add tests for every calculation and non-trivial branch.
- Use formatting and linting tools configured by repository.
- Document non-obvious decisions.

## 5. Real-data rules

- Never substitute mock data silently.
- Test fixtures must be clearly named and isolated.
- Never claim provider feature support before checking actual account entitlements.
- Preserve source and timestamps.
- Missing data is not zero.
- Conflicting data must not be silently averaged.
- Do not display stale data as live.
- Do not make unsupported safety claims.

## 6. Security rules

- Never request or store seed phrases/private keys.
- Never expose provider keys in frontend.
- Do not commit secrets.
- Scope user data by authenticated user ID.
- Validate all input.
- Do not log secrets or sensitive payloads.
- Do not enable transaction execution without explicit owner approval.

## 7. Blockchain/program rules

The initial SwapWise product does not require a custom Anchor/Solana program. Do not create a program, IDL, deployment script or on-chain account schema unless a new approved requirement demonstrates why on-chain state is necessary.

Use Solana RPC for reading and verification. Use Jupiter for quotes and, if separately approved, swap execution.

## 8. Frontend rules

- Next.js App Router.
- Server Components by default for static content; Client Components only where interaction/browser APIs are needed.
- React Query owns remote state.
- Axios owns HTTP transport.
- Zustand only for local UI state.
- Feature-first folder structure.
- Every page has loading, empty, partial, error and mobile states.
- No direct CoinGecko/Solana/Jupiter secret-bearing requests from browser.
- Use design tokens and component catalogue.

## 9. Tailwind CSS v4 requirements

Tailwind CSS v4 is mandatory for the Next.js frontend. Before building application pages, verify the existing project setup and configure Tailwind v4 using the official Next.js framework guide.

For a pnpm workspace, install the frontend styling dependencies in the web app workspace (or use the repository's established workspace convention):

```bash
pnpm --filter web add -D tailwindcss @tailwindcss/postcss postcss
```

Use the actual package name from `apps/web/package.json`; do not assume it is `web` if the repository uses another name.

The PostCSS configuration must include:

```js
const config = {
  plugins: {
    "@tailwindcss/postcss": {},
  },
};

export default config;
```

The global stylesheet must import Tailwind:

```css
@import "tailwindcss";
```

Requirements:
- Use Tailwind utility classes for all normal component/page styling.
- Define and use the approved SwapWise semantic theme tokens.
- Build reusable UI primitives and avoid duplicated styling patterns.
- Do not use Tailwind v3 directives (`@tailwind base`, `@tailwind components`, `@tailwind utilities`) or v3-only setup instructions.
- Do not create `tailwind.config.js` by habit; Tailwind v4 uses CSS-first configuration. Add configuration only for a verified need.
- Do not introduce Bootstrap, NativeWind, Material UI, styled-components or another styling framework.
- Do not dynamically concatenate utility class fragments; use complete class names or explicit class maps.
- Use custom CSS only when utility classes are insufficient, and explain the reason.
- Confirm responsive layouts, keyboard focus, contrast and reduced-motion behaviour.

Do not begin feature-page styling until the global Tailwind v4 setup and design tokens have been reviewed and tested.

## 10. Backend rules

- Axum routes stay thin.
- Provider adapters isolate external APIs.
- Pipeline validates and normalises.
- Intelligence modules are deterministic and testable.
- Services orchestrate.
- Repositories own SQL.
- Errors map to stable API codes.
- Timeouts, bounded retries and rate limits are mandatory.

## 10. Required completion report

After every approved feature, report:
1. What was implemented.
2. Files created/changed.
3. Data flow.
4. Tests and exact commands run.
5. Test results.
6. Screenshots or demo evidence where applicable.
7. Known limitations.
8. QA document updates.
9. Any new decisions needed.

Then stop and wait for approval.
