# Backend Development Guidelines

The backend is the trusted Rust/Tauri process. It owns desktop APIs, persistence,
IPC contracts, redaction, and every future Pi mutation.

## Guidelines Index

| Guide | Executable ownership | Status |
| --- | --- | --- |
| [Directory Structure](./directory-structure.md) | App, command, contract, database, platform, observability boundaries | Active |
| [Database Guidelines](./database-guidelines.md) | Bundled SQLite and append-only migrations | Active |
| [Error Handling](./error-handling.md) | Internal errors, redacted IPC DTOs, stable codes | Active |
| [Pi Config Mutation](./pi-config-mutation.md) | Narrow jsonc edits, revision preconditions, recoverable replace pipeline | Active |
| [Quality Guidelines](./quality-guidelines.md) | Rust lints, tests, platform ports, desktop binary packaging | Active |
| [Logging Guidelines](./logging-guidelines.md) | Structured tracing and redaction | Active |

## Boundary Summary

```text
Tauri command -> AppState/service -> repository/platform port -> adapter
              -> AppError -> redacted AppErrorDto -> generated binding
```

The renderer never receives a database handle, unrestricted path, internal error
chain, secret value, shell command string, or raw operating-system handle.

All backend specification text is written in English.
