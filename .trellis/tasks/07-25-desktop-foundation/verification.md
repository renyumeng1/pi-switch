# Desktop Foundation Verification

Verified on Windows on 2026-07-25. The child remains `in_progress` until the
user reviews the shell and the first hosted macOS CI run completes.

## Acceptance Evidence

| Criterion | Status | Evidence |
| --- | --- | --- |
| DF-AC1 | Local pass | `npm run check:frontend`; Rust fmt/clippy/test/check; npm and Cargo lockfiles |
| DF-AC2 | Pass | `npm run tauri:build:debug`; generated command transport; `core:default` capability only |
| DF-AC3 | Pass | Transport success/failure tests; Rust DTO redaction test; renderer canary-secret tests |
| DF-AC4 | Pass | Empty/reopen/future-schema/rollback database tests |
| DF-AC5 | Local pass, macOS CI pending | Nine traits, deterministic fake, explicit `platform.unsupported`, Windows build |
| DF-AC6 | Pass | Eleven keyboard destinations plus missing/checking/read-only/recovery fixtures |
| DF-AC7 | Pass | Retained `1280x800` light Chinese and `960x640` dark English screenshots; axe clean |
| DF-AC8 | Pass | Deep refresh, unknown route, query loading/failure, error boundary, production preview gate |
| DF-AC9 | Pass | Rust redactor and canary tests; no command-payload logging |
| DF-AC10 | Workflow ready, hosted run pending | Windows/macOS matrix, Tauri debug build, Windows Playwright artifacts, Rust/npm audit job |

## Commands Passed

```text
npm run check:frontend                 5 files / 12 tests
npm run test:e2e                       9 passed / 9 intentional project skips
npm run audit:npm                      0 production vulnerabilities
cargo fmt --all -- --check             passed
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked        7 passed
cargo check --workspace --all-targets --locked
npm run bindings:generate              deterministic after Rust documentation update
npm run tauri:build:debug               target/debug/pi-switch.exe
```

## Security Review

- Renderer Tauri imports exist only in `src/bindings/generated.ts`.
- No handwritten `invoke`, Tauri shell/filesystem plugin, or shell/fs capability.
- CSP permits no remote script source; object and framing sources are disabled.
- Migration 0001 contains metadata and safe diagnostics only, with no secret field.
- `SystemPlatform` performs no unfinished side effect and never reports fallback success.
- Production preview selection is false unless the build is development and Tauri is absent.

## Dependency Note

The production dependency audit is clean. The full development audit currently
reports the July 2026 `brace-expansion` advisory through ESLint 9 and related
test tooling. A forced major override was tested and rejected because it breaks
`minimatch@3`. Upgrade ESLint and `eslint-plugin-jsx-a11y` together when the
plugin declares ESLint 10 compatibility; do not use `npm audit fix --force`.

## Remaining External Proof

1. Run `.github/workflows/ci.yml` on a hosted macOS runner after the branch is pushed.
2. User reviews the current shell before this child is archived or Child 02 begins.
3. Signing, notarization, installers, and packaged smoke tests remain owned by Child 12.
