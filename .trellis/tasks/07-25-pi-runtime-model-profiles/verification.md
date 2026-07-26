# Pi Runtime And Model Profiles Verification

Verified locally on Windows on 2026-07-26. The child remains `in_progress`
until hosted macOS proof and the remaining real credential-store/profile smoke
test are complete.

## Acceptance Evidence

| Criterion | Status | Evidence |
| --- | --- | --- |
| MP-AC1 | Windows pass | Packaged native GUI detected installed Pi `0.82.0`, effective scope/model, global settings, project settings, and custom model inventory |
| MP-AC2 | Pass | Eight real models rendered; generated DTOs expose credential states only; Rust and renderer canary tests passed |
| MP-AC3 | Pass | Lossless model/default mutation tests cover BOM, CRLF, unknown fields, backup, replace, and re-read verification |
| MP-AC4 | Local pass | External revision, invalid document, failed verification, and rollback paths are covered by deterministic Rust tests |
| MP-AC5 | Partial | Managed profile create/update/delete and secret non-serialization tests pass; real Windows Credential Manager and hosted macOS Keychain smoke proof remain |
| MP-AC6 | Windows pass | E2E axe/layout checks plus native `1280x800` and `960x640` Chinese Sol/Ultra screenshots |
| MP-AC7 | Partial | All local gates and Windows MSI/NSIS bundles pass; hosted macOS build remains |
| MP-AC8 | Pass | All seven Pi levels round-trip recoverably at global/project scope, including masked global verification |
| MP-AC9 | Pass | `max -> ultra` profile/inventory mapping, DTO rejection of `ultra`, Chinese/English UI assertions, and native Sol/Ultra inspection |

## Commands Passed

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked                         25 passed
cargo check --workspace --all-targets --locked
npm run bindings:check
npm run check:frontend                                 6 files / 19 tests
npm run test:e2e                                       10 passed / 10 intentional project skips
npm run audit:npm                                      0 production vulnerabilities
npm run tauri:build:debug                              EXE, MSI, and NSIS produced
```

## Ultra Contract Evidence

- Pi `0.82` settings accept `off`, `minimal`, `low`, `medium`, `high`, `xhigh`,
  and `max`; `ThinkingLevel::from_pi_value("ultra")` is rejected.
- Provider-native Ultra is represented by
  `models[].thinkingLevelMap.max = "ultra"`.
- The Models selector labels `max` as `Ultra` only when the active model exposes
  that explicit mapping. It does not infer capability from `gpt-5.6-sol`.
- An isolated native fixture selected Sol with `defaultThinkingLevel: "max"` and
  confirmed the full `Ultra` label and “supports Ultra reasoning” capability at
  both reference sizes without touching the user's Pi configuration.

## Desktop Packaging Evidence

- Node build hooks invoke npm through `process.execPath` and `npm_execpath`,
  avoiding the Node 24 Windows `spawnSync npm.cmd` `EINVAL` failure.
- Binding exporter and secret broker binaries are feature-gated so the broker is
  bundled exactly once as a Tauri sidecar.
- Tauri icons are explicitly declared for PNG, ICNS, and ICO targets.
- Windows outputs:
  - `target/debug/pi-switch.exe`
  - `target/debug/bundle/msi/Pi Switch_0.1.0_x64_en-US.msi`
  - `target/debug/bundle/nsis/Pi Switch_0.1.0_x64-setup.exe`

## Remaining External Proof

1. Run the Windows/macOS hosted workflow and retain the macOS Tauri build result.
2. Exercise a disposable managed credential through Windows Credential Manager
   and macOS Keychain, then verify the broker returns it only to Pi.
3. Do not archive this child until those platform-specific checks are recorded.
