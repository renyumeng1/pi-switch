# Backend Quality Guidelines

## Required Commands

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check --workspace --all-targets --locked
npm run bindings:check
npm run tauri:build:debug
```

The workspace forbids unsafe code and enables Clippy `all` and `pedantic`.
Warnings are errors in CI. A lint allowance is local, documented, and reserved
for framework-imposed boundaries such as Tauri's owned `State` extractor and
unboxed IPC error DTO.

## Platform Port Contract

The nine ports are `AppPathsPort`, `AtomicFilePort`, `ExecutableLocatorPort`,
`SecretStorePort`, `TrashPort`, `TerminalPort`, `NetworkInterfacePort`,
`AutostartPort`, and `FileWatcherPort`.

- Add an effect to a port before implementing an OS adapter.
- Child 01 `SystemPlatform` implements app paths only.
- Every unfinished effect returns `PlatformError::Unsupported` with code
  `platform.unsupported`.
- Never fall back to shell strings, plaintext secrets, permanent deletion,
  wildcard network binding, or broad startup registration.
- `FakePlatform` is deterministic and exercises every port category.

## Testing Requirements

- DTO/error/redaction unit tests for every cross-layer contract change.
- Temporary database integration tests for every migration.
- Fake adapter behavior and stable unsupported errors for every platform port.
- Windows and macOS CI check the same source and compile the Tauri application.
- Platform-specific production adapters require target-specific tests or a
  documented CI smoke test before they replace `unsupported`.

## Forbidden Patterns

- SQL in commands; operating-system calls in commands; Tauri calls in repositories.
- Secret fields in SQLite or serialization of `SecretValue`.
- Catch-all success fallbacks after an adapter error.
- Unbounded integer IPC values mapped directly to JavaScript `number`.
- Internal error chains, paths, or payloads in renderer DTOs/logs.

## Review Checklist

- Is the effect behind the correct port/repository boundary?
- Does every `Result` have stable error and retry semantics?
- Do migrations reject future schemas and roll back atomically?
- Are generated bindings current and free of handwritten casts?
- Did fmt, clippy, tests, all-target check, and Tauri debug build pass?

## Scenario: Tauri Auxiliary Binary Packaging

### 1. Scope / Trigger

Apply this contract when adding a Cargo binary used as a build tool, helper, or
Tauri sidecar instead of the primary desktop executable.

### 2. Signatures

```text
export-bindings requires feature binding-export
pi-switch-secret requires feature secret-sidecar
npm run bindings:generate enables binding-export
scripts/stage-secret-sidecar.mjs enables secret-sidecar
npm run tauri:build:debug builds and bundles the desktop application
```

### 3. Contracts

- Auxiliary `[[bin]]` targets declare `required-features`; both features are
  disabled by default so Tauri's `cargo build --bins` sees only `pi-switch`.
- The credential broker is compiled and staged by its dedicated script, then
  included exactly once through `bundle.externalBin`.
- The binding exporter is executable only through the binding-generation
  script and never appears in MSI, NSIS, or macOS application resources.
- Node build hooks invoke npm through `process.execPath` plus inherited
  `npm_execpath`. Directly spawning `npm.cmd` is unsupported because Node 24 on
  Windows can return `EINVAL`.
- Tauri bundle icons explicitly include PNG, ICNS, and ICO paths.

### 4. Validation & Error Matrix

| Condition | Required result |
| --- | --- |
| Auxiliary bin lacks `required-features` | Build review fails before bundling |
| Sidecar appears as Cargo bin and `externalBin` | MSI duplicate-component failure is treated as a packaging defect |
| Build hook lacks `npm_execpath` | Stop with a safe instruction to use the project npm script |
| Windows icon is not declared | Bundle configuration fails; do not ship EXE-only as complete |
| MSI or NSIS linker fails | Desktop build gate fails even if `pi-switch.exe` exists |

### 5. Good / Base / Bad Cases

- Good: the debug build emits one GUI executable, one staged secret sidecar,
  one MSI, and one NSIS installer.
- Base: binding generation enables only `binding-export` and produces no bundle.
- Bad: leaving every package binary enabled by default and suppressing WiX
  duplicate-component diagnostics.

### 6. Tests Required

- Run standard and `--all-features` Clippy so gated binaries remain linted.
- Run `npm run bindings:check` to compile the gated exporter.
- Run `npm run tauri:build:debug` on Windows and inspect both bundle outputs.
- Keep macOS build/signing evidence separate; a Windows bundle does not prove
  ICNS, Keychain, or macOS replacement behavior.

### 7. Wrong vs Correct

#### Wrong

```toml
[[bin]]
name = "pi-switch-secret"
path = "src/bin/pi_switch_secret.rs"
```

#### Correct

```toml
[[bin]]
name = "pi-switch-secret"
path = "src/bin/pi_switch_secret.rs"
required-features = ["secret-sidecar"]

[features]
default = []
secret-sidecar = []
```
