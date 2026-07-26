# Backend Directory Structure

## Directory Layout

```text
src-tauri/
  migrations/                 append-only SQL owned by the application database
  capabilities/               minimum renderer permission set
  src/app/                    composition state and service wiring
  src/commands/               thin typed Tauri command entry points
  src/contracts/              IPC DTOs and internal-to-safe error conversion
  src/infrastructure/database bundled SQLite connection and migrations
  src/infrastructure/platform port traits, fake, and system adapters
  src/infrastructure/observability tracing initialization and redaction
  src/bin/export_bindings.rs   deterministic TypeScript binding exporter
```

## Module Organization

- Commands validate/extract input, call application services/state, and convert
  errors. They do not run SQL or invoke operating-system effects directly.
- Internal domain/application errors remain Rust types. Only `contracts/` maps
  them to renderer DTOs.
- Database queries stay behind repositories/database modules.
- Every operating-system effect is represented by a port trait before an
  adapter is implemented.
- `lib.rs` composes Tauri, generated commands, managed state, and fatal startup.

## Naming Conventions

- Rust modules/files use `snake_case`; types/traits use `PascalCase`.
- Ports use the `<Capability>Port` suffix; adapters name their environment
  (`SystemPlatform`, `FakePlatform`).
- IPC types use the `Dto` suffix and derive Serde/Specta.
- Stable machine-readable errors use dotted lowercase codes such as
  `platform.unsupported` and `database.lock_unavailable`.

## Examples

- Thin command: `src-tauri/src/commands/bootstrap.rs`
- Adapter boundary: `src-tauri/src/infrastructure/platform/ports.rs`
- Composition root: `src-tauri/src/lib.rs`
