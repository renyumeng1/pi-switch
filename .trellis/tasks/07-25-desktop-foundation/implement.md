# Desktop Foundation - Implementation Plan

## 1. Execution Order

1. **Workspace and toolchain**
   - Add npm/Cargo workspaces, pinned package manager/toolchain metadata,
     TypeScript/Vite/Tauri configs, formatting/lint/test scripts and lockfiles.
   - Add application identity, minimum window/CSP/capability config and CI shell.
2. **Rust contracts and infrastructure**
   - Implement DTO/error/redaction/tracing modules and typed bootstrap command.
   - Implement SQLite connection, migration runner, migration 0001 and tests.
   - Define nine platform ports, deterministic fakes and explicit unsupported
     system composition.
3. **Generated IPC boundary**
   - Wire Specta/Tauri command collection and deterministic TypeScript export.
   - Add a regeneration/check script and a frontend transport using only the
     generated binding surface.
4. **Frontend operational shell**
   - Add providers, code-defined routes, left navigation, Pi context header,
     theme/locale controls, skip link, status components and error boundary.
   - Add Overview plus truthful placeholders for the remaining ten destinations.
   - Add deterministic bootstrap fixtures for checking, missing, available,
     unsupported, permission-denied and recovery-required states.
5. **Tests and continuous integration**
   - Add Vitest/Testing Library/axe tests and Playwright viewport checks.
   - Add Windows/macOS CI, Rust integration checks, secret canary scan and
     packaged-smoke placeholder owned by the final release child.
6. **Quality and handoff**
   - Run focused tests, generated-binding dirty check, full quality gate, Tauri
     compile/build feasible on the current host, and `trellis-check`.
   - Exercise rollback against an isolated app-data directory and update Trellis
     specs with conventions proven by the implementation.

## 2. Validation Commands

Exact scripts may wrap these commands, but the stable child gate is:

```text
npm run format:check
npm run lint
npm run typecheck
npm run test
npm run test:e2e
npm run bindings:check
npm run build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace
npm run tauri:build:debug
```

The Tauri bundle command may require platform packaging prerequisites. A missing
signing/notarization identity is not a Child 01 failure; a Rust/Tauri compile
failure is.

## 3. Review Gates

- No production source imports the mock transport by default.
- No renderer module imports arbitrary shell/filesystem APIs.
- Generated bindings are reproducible and not manually changed after generation.
- Database migrations are append-only and contain no secret-value column.
- Platform adapters never claim success for unsupported side effects.
- User-visible copy describes current ability and next action without exposing
  command names, RPC, component names or internal file construction.
- Screenshot and accessibility checks cover compact/standard windows before the
  shell is accepted as a dependency for Child 02.

## 4. Risk And Rollback Points

| Risk | Earliest proof | Rollback/stop condition |
| --- | --- | --- |
| Tauri/Specta versions do not generate stable bindings | minimal bootstrap spike | change only the binding adapter/version before feature code depends on it |
| SQLite feature or migration behavior differs by platform | temporary DB tests on Windows/macOS CI | do not add domain tables until both pass |
| 11-item navigation overflows compact height/locales | Playwright UI matrix | revise shell grouping/collapse behavior before Child 02 |
| Tauri capability is broader than intended | dependency/config audit | remove plugin/capability before any business command ships |
| macOS build fails from Windows-only assumptions | first macOS CI run | keep platform effect unsupported and correct cfg boundary |

Rollback removes only application-owned source/build/app-data artifacts. It must
not touch Pi files, user projects, OS credentials, autostart, interfaces or trash.

