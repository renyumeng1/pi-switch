# Desktop Foundation - Technical Design

## 1. Scope And Invariants

This child establishes executable boundaries, not product-domain behavior.
The parent design remains authoritative; this document narrows it to the files
and contracts required before later children can work independently.

Invariants:

1. Rust owns all desktop/OS access and command output types.
2. The renderer has no arbitrary shell or filesystem capability.
3. SQLite stores only application metadata in this child and no secret value.
4. Unsupported platform effects fail explicitly.
5. Mock data is dependency-injected and cannot become a production default.
6. UI state labels describe verified capability, never simulated success.

## 2. Workspace Shape

```text
package.json                  npm scripts and pinned package manager
src/                          React application and generated bindings
  app/                        shell, router, providers, boundaries
  components/                 domain-neutral UI/status primitives
  features/                   one module per parent top-level destination
  lib/                        i18n, theme, transport and formatting
src-tauri/                    Tauri crate and bundled SQLite foundation
  capabilities/              minimum renderer capability
  migrations/                append-only SQL migrations
  src/app/                    state and composition root
  src/commands/               typed command entry points
  src/contracts/              IPC DTO/error types
  src/infrastructure/         database, platform ports, redaction/tracing
tests/                        cross-layer fixtures/integration placeholders
.github/workflows/ci.yml      Windows/macOS quality matrix
```

The root Cargo workspace initially contains `src-tauri`. Secret helper crates
are added by Child 02 after their executable contract is proven.

## 3. Frontend Architecture

- TanStack Router uses a code-defined route tree. The shell is the root layout;
  each top-level destination owns a lazy-capable feature component.
- TanStack Query owns backend observations. `BootstrapTransport` is injected by
  `AppProviders`: `TauriBootstrapTransport` in production and
  `MockBootstrapTransport` only in tests/development scenarios selected before
  application creation.
- Generated bindings are the sole production invocation surface. Feature code
  does not import `@tauri-apps/api/core` directly.
- Theme and locale are client preferences. They initialize from system settings,
  persist only non-sensitive values, and update document attributes without
  remounting the route tree.
- Shared `AsyncState`, `StatusBadge`, `PageHeader`, `IconButton`, and
  `UnavailableFeature` primitives reserve stable dimensions and accessible
  relationships. Feature placeholders contain truthful availability and the
  owning future capability, not implementation instructions.
- CSS uses Tailwind utilities plus semantic CSS variables. Layout contracts that
  must remain stable across dynamic content live in component classes/tests,
  not viewport-scaled typography.

## 4. IPC And Error Contract

The first command is `get_app_bootstrap() -> Result<AppBootstrapDto, AppErrorDto>`.

```text
AppBootstrapDto
  appVersion: string
  environment: development | production | test
  piContext: PiContextDto
  recoveryRequired: boolean
  diagnosticsCount: u32

PiContextDto
  detection: checking | available | missing | unsupported | permissionDenied
  version?: string
  projectLabel?: string
  projectPathLabel?: string   # safe display label, not an unrestricted path handle
  trusted?: boolean
  effectiveModelLabel?: string
  scope: global | project | unavailable

AppErrorDto
  code: string
  message: string
  field?: string
  operationId?: string
  retryable: boolean
  diagnosticId?: string
```

Rust DTOs derive Serde and Specta types. A checked generation command exports
the TypeScript command/binding module into `src/bindings/`; CI regenerates it
and fails on a dirty diff. Rust internal errors convert through one redacting
boundary. Internal causes are traced with a diagnostic ID but are not serialized.

## 5. Database Foundation

`Database::open(path)` configures foreign keys, busy timeout, WAL for persistent
files, and transactional migrations. The migration runner owns an integer
`schema_version` in `app_meta` and rejects a database newer than the binary.

Migration 0001 creates:

- `app_meta(key TEXT PRIMARY KEY, value TEXT NOT NULL)`
- `ui_preferences(key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT NOT NULL)`
- `diagnostics(id TEXT PRIMARY KEY, code TEXT NOT NULL, severity TEXT NOT NULL,
  safe_summary TEXT NOT NULL, created_at TEXT NOT NULL)`

Repositories expose typed operations; no Tauri command or React component runs
SQL. Tests use unique temporary directories and assert rollback on a deliberately
failing migration.

## 6. Platform Port Boundary

Traits live under `infrastructure/platform/ports`:

- `AppPathsPort`
- `AtomicFilePort`
- `ExecutableLocatorPort`
- `SecretStorePort`
- `TrashPort`
- `TerminalPort`
- `NetworkInterfacePort`
- `AutostartPort`
- `FileWatcherPort`

Each method returns a typed `PlatformError`. Child 01 supplies in-memory fakes
and a `SystemPlatform` composition that exposes implemented read-only app paths
only. Every unimplemented mutation returns `platform.unsupported`; it never
falls back to shell strings, plaintext files, permanent deletion, wildcard bind,
or broad startup registration. Later children replace one adapter at a time.

## 7. Security And Tauri Configuration

- `default-src 'self'`; scripts, styles, images, fonts and connections are
  narrowed to application needs, with no remote script origin.
- The main window has a `960x640` minimum and a `1280x800` default.
- Capability files grant only core window/event functionality required by the
  shell. Shell and filesystem plugins are absent from dependencies and allowlists.
- Structured tracing defaults to metadata-only spans. A centralized redactor
  removes credentials, authorization/query tokens, and user-home prefixes from
  safe diagnostics.
- Release panic output and command errors do not serialize backtraces or payloads.

## 8. Verification Shape

- Rust unit tests: DTO serialization, error redaction, port fakes, future-schema
  rejection and migration idempotence/rollback.
- Frontend unit tests: route availability, navigation semantics, locale/theme,
  async/error/recovery states and keyboard focus.
- Playwright: standard/compact viewport screenshots and axe checks against the
  deterministic mock transport.
- CI: Node quality/build plus Rust fmt/clippy/test/check and Tauri build/check on
  Windows and macOS. Code signing and notarization remain disabled.

## 9. Rollback

All files are application-owned. Removing the generated application bundle and
its app-data directory restores the pre-child state. Migration 0001 contains no
Pi or user-domain data. No rollback step edits `~/.pi`, project `.pi`, keychain,
autostart, network or system trash state.

