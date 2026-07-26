# Backend Error Handling

## Scenario: Safe Tauri Command Failure

### 1. Scope / Trigger

Apply this contract to every public Tauri command, platform adapter, repository,
and conversion that may expose a failure to the renderer.

### 2. Signatures

```text
get_app_bootstrap(State<AppState>) -> Result<AppBootstrapDto, AppErrorDto>
From<AppError> for AppErrorDto
PlatformError::code(&self) -> &'static str
observability::redact(input: &str) -> String
```

### 3. Contracts

```text
AppErrorDto
  code: stable dotted string
  message: safe user-facing string
  field: optional field identifier
  operationId: optional operation identifier
  retryable: boolean
  diagnosticId: optional opaque UUID
```

Internal `source`, path, backtrace, query, payload, and cause text never enter
`AppErrorDto`. A diagnostic ID may correlate safe UI state with trusted logs.
Tauri command errors remain an unboxed DTO for Specta/renderer compatibility;
the command has a targeted `result_large_err` lint allowance for that boundary.

### 4. Validation & Error Matrix

| Source condition | Stable renderer behavior |
| --- | --- |
| Database unavailable | Safe database code/message; retry flag by error policy |
| Poisoned application lock | `database.lock_unavailable`, no poison detail |
| Platform capability unfinished | `platform.unsupported`, never pretend success |
| Platform operation fails | `platform.operation_failed` plus safe reason only |
| Message contains home path | Replace with `%USERPROFILE%` or `$HOME` |
| Message contains authorization/token/key/secret marker | Replace value with `[REDACTED]` |
| Unknown internal failure | Stable generic message plus opaque diagnostic ID |

### 5. Good / Base / Bad Cases

- Good: renderer receives a stable code, safe message, retry flag, and diagnostic ID.
- Base: a validation failure may include a safe field and no diagnostic ID.
- Bad: serializing `anyhow::Error`, `DatabaseError`, debug output, or a full path.

### 6. Tests Required

- Error DTO serialization contains no internal cause, absolute home path, or
  canary secret.
- Redactor covers authorization, API key, token, and secret markers.
- Platform unsupported adapters return `platform.unsupported`.
- Frontend rejected-transport tests assert raw error text is absent from DOM.

### 7. Wrong vs Correct

#### Wrong

```rust
Err(format!("failed to open {}: {error:?}", path.display()))
```

#### Correct

```rust
Err(AppError::diagnostic(
    "database.open_failed",
    "Local application data is unavailable.",
    true,
    error,
))
```

## Propagation Pattern

Use `?` and typed `From` conversions internally. Convert to `AppErrorDto` once at
the command boundary. Log internal diagnostics only after redaction and never
duplicate conversion policy inside individual commands.
