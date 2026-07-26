# Frontend Directory Structure

## Directory Layout

```text
src/
  app/                 composition root, providers, router, shell, navigation
  bindings/            Rust-generated TypeScript; never edit manually
  components/          domain-neutral visual and status primitives
  features/<name>/     one owner per top-level Pi destination
  lib/bootstrap/       generated-command transport and query boundary
  lib/i18n/            locale resources and provider
  lib/theme/           system/light/dark preference provider
  test/                shared JSDOM setup and deterministic fixtures
tests/e2e/             Playwright desktop acceptance tests
```

## Module Organization

- `app/` may compose features but does not implement feature-domain behavior.
- A feature imports shared components and hooks; it does not invoke Tauri.
- Reusable visual behavior belongs in `components/`. A component used by only
  one feature remains with that feature until a second real consumer exists.
- Renderer infrastructure belongs under `lib/`, grouped by the boundary it
  owns. Do not create a generic `utils/` dumping ground.
- `src/bindings/generated.ts` is replaced by `npm run bindings:generate`.

## Naming Conventions

- React components and files use `PascalCase.tsx`.
- Non-component modules and hooks use `camelCase.ts` / `useName.ts`.
- Feature directories use lowercase domain names.
- Avoid file names that differ only by case. Windows treats `Navigation.tsx`
  and `navigation.ts` as the same path; use semantic names such as
  `SidebarNavigation.tsx` for the component.
- Tests are colocated as `*.test.ts(x)`; browser tests use `tests/e2e/*.spec.ts`.

## Examples

- Shell composition: `src/app/AppShell.tsx`
- Generated-command boundary: `src/lib/bootstrap/transport.ts`
- Shared asynchronous state: `src/features/shared/ResourceStatePage.tsx`
