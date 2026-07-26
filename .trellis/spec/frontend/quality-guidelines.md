# Frontend Quality Guidelines

## Required Commands

```text
npm run check:frontend  # prettier check, ESLint, TypeScript, Vitest, Vite build
npm run test:e2e        # Playwright viewport/state/axe acceptance
npm run audit:npm       # production dependency audit through npmjs.org
```

`tests/e2e/**` is explicitly excluded from Vitest and included in
`tsconfig.node.json`; Playwright and Vitest must not collect each other's tests.

## Testing Requirements

- Transport changes: success and typed failure tests.
- Renderer failures: assert stable localized UI and absence of a canary secret.
- Route changes: all destinations remain native keyboard-reachable links.
- State changes: loading, missing, read-only, permission, error, and recovery.
- Layout changes: `1280x800` light Chinese and `960x640` dark English screenshots,
  no body overflow, no clipped interactive text, and no serious/critical axe issue.

## Forbidden Patterns

- Handwritten casts of generated command responses.
- `any`, unchecked assertions, raw Tauri invocation, or production mock fallback.
- Remote JavaScript, arbitrary shell/filesystem access, or secrets in web storage.
- Console logging of command payloads or internal errors.

## Dependency Gotcha

Do not override `brace-expansion@5` beneath `minimatch@3`; version 5 changed its
export shape and causes ESLint 9 to fail with `expand is not a function`.
Production dependency audit is blocking. The current development-only advisory
must be resolved by upgrading ESLint and its accessibility plugin together when
the plugin declares ESLint 10 compatibility, not by `npm audit fix --force`.

## Review Checklist

- Does the page describe verified capability rather than planned success?
- Does the production path use only generated bindings?
- Are controls stable and named at both reference viewports?
- Are errors localized and free of raw diagnostic content?
- Did the change add the smallest proportional unit/E2E coverage?
