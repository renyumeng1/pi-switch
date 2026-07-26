# Backend Logging Guidelines

## Overview

Use `tracing` and `tracing-subscriber`. `init_tracing()` is idempotent through
`OnceLock`, reads `RUST_LOG` when valid, and defaults to `info`.

The foundation formatter is compact, omits timestamps and Rust targets, and is
initialized before application state. Later file logging must preserve the same
redaction and metadata-only command span policy.

## Levels

- `error`: operation failed and requires user/admin attention.
- `warn`: degraded or recoverable state, including recovery-required work.
- `info`: lifecycle and operation outcome metadata, never payloads.
- `debug`/`trace`: development diagnostics after redaction only.

## Structured Fields

Prefer stable fields such as `code`, `diagnostic_id`, `operation_id`,
`capability`, and safe state enums. Do not build prose containing raw command
arguments when structured metadata is sufficient.

## Never Log

- Credentials, authorization headers, tokens, secret values, or encryption keys.
- Raw Pi config, prompt, package page, skill, MCP, or session content.
- Full user paths when an app-relative/safe label is sufficient.
- Command request/response payloads or database rows.

Before logging external or internal error text, pass it through
`observability::redact`. A diagnostic ID is a correlation handle, not permission
to emit sensitive context.

## Tests

Redaction tests use explicit canary values and assert both the canary and its
authorization/token forms are absent while unrelated safe fields remain.
