# Frontend Development Guidelines

The renderer is a React 19 application hosted by Tauri 2. It is an untrusted
presentation layer: desktop state and operating-system effects remain in Rust.

## Guidelines Index

| Guide | Executable ownership | Status |
| --- | --- | --- |
| [Directory Structure](./directory-structure.md) | Application, feature, shared, transport, and generated-code boundaries | Active |
| [Component Guidelines](./component-guidelines.md) | UI composition, semantic styling, responsive layout, accessibility | Active |
| [Hook Guidelines](./hook-guidelines.md) | Query hooks, media subscriptions, effect cleanup | Active |
| [State Management](./state-management.md) | Local, preference, URL, and server state | Active |
| [Quality Guidelines](./quality-guidelines.md) | Required commands, tests, and visual checks | Active |
| [Type Safety](./type-safety.md) | Rust-owned IPC contracts and runtime validation | Active |

## Boundary Summary

```text
Feature component -> query hook -> BootstrapTransport -> generated commands -> Rust
```

Feature code must not import `@tauri-apps/api/core`, parse Rust payloads, or use
preview fixtures directly. Start with [Type Safety](./type-safety.md) for any
cross-layer change.

All frontend specification text is written in English.
