# Pi Runtime And Model Profiles

## Goal

Turn the existing Tauri shell into a usable Windows/macOS Pi desktop manager.
The installed desktop application must discover the real Pi runtime and let the
user inspect and switch effective model configuration without opening or editing
JSON manually. The Vite browser renderer remains a development/test harness and
is not a product delivery surface.

This child implements the safe-core slice from the reviewed parent task. It owns
Pi discovery, scoped settings/model observations, recoverable configuration
mutation, model profile management, and the Overview/Models user workflows.

## Source Requirements

- Parent: `../07-25-pi-desktop-management-center/prd.md`
- Design: `../07-25-pi-desktop-management-center/design.md`
- Research: `../07-25-pi-desktop-management-center/research/pi-contracts.md`
- Parent requirements: R1, R2, R8, R9, R10
- Parent UI requirements: UI1-UI3, UI11-UI14
- Parent acceptance: AC1, AC2, AC6, AC7, AC20-AC22, AC24, AC25

## Requirements

### Runtime And Scope

- Discover `pi` without a shell, execute a bounded `--version` probe, and expose
  the resolved provenance without leaking an unrestricted local path to the
  renderer.
- Honor `PI_CODING_AGENT_DIR`; otherwise use `~/.pi/agent`. Observe global
  `settings.json`, global `models.json`, and the explicitly selected project's
  `.pi/settings.json`.
- Treat Pi `0.82.x` as the first verified writable contract. Missing,
  permission-denied, malformed, and future/unsupported states remain useful but
  read-only and provide a concrete next action.
- Keep global and project scope separate. The UI must show which file contributes
  each default and which provider/model pair is effective after scope merging.
- Observe Pi's scoped `defaultThinkingLevel`, reduce the effective level with
  Pi's `medium` fallback, and expose all seven values supported by Pi 0.82:
  `off`, `minimal`, `low`, `medium`, `high`, `xhigh`, and `max`.
- Treat provider-native `ultra` as a model capability, not an eighth Pi setting.
  When a managed model maps Pi's highest level to `ultra`, label that highest
  choice as Ultra while continuing to persist the valid Pi value `max`.
- Never read, import, serialize, or display values from Pi's `auth.json`.

### Model Inventory And Profiles

- Read built-in models from a bounded Pi CLI discovery command and custom
  providers/models from `models.json`; isolate malformed entries instead of
  hiding the rest of the inventory.
- Show provider, model ID/name, API kind, origin, scope, credential state, current
  state, and writability in a compact Models workspace.
- Let the user switch a valid provider/model pair in global or project scope.
  The action validates the target, updates only `defaultProvider` and
  `defaultModel`, and re-reads the effective Pi state before reporting success.
- Let the user change the default thinking level in global or project scope.
  The action updates only `defaultThinkingLevel`, preserves inheritance, and
  verifies the selected scope even when a project override masks a global edit.
- Support create, edit, duplicate, order, and delete for Pi Switch-managed custom
  provider/model profiles after the lossless editor and secret broker gates pass.
  Existing custom entries remain visible even when not managed by Pi Switch.
- Support all Pi custom-provider API values verified for 0.82:
  `openai-completions`, `openai-responses`, `anthropic-messages`, and
  `google-generative-ai`.
- Let managed reasoning-capable profiles choose whether Pi's `max` level sends
  provider-native `max` or `ultra`; inventory and profile views must show the
  configured mapping and must not infer it from a model name.

### Credentials

- Existing `apiKey` values are reduced to non-sensitive states such as missing,
  environment reference, command reference, or unsafe literal present. Their
  contents never cross IPC or enter logs/database/diagnostics.
- New managed credentials are write-only inputs stored in Windows Credential
  Manager or macOS Keychain. Pi receives only a stable `!command` reference to
  the minimal `pi-switch-secret` broker.
- Secret-store denial or helper failure disables only credential-dependent
  mutations; read-only inventory and switching between already valid entries
  continue when safe.

### Recoverable Mutation

- Parse every target as a structured document and reject invalid JSON, duplicate
  keys, unsupported encoding, symlink escape, or permission failure before a
  write is offered.
- Preserve unknown fields, unrelated formatting, line endings, and BOM while
  applying narrow edits. A whole-file deserialize/serialize rewrite is not an
  acceptable switch implementation.
- Capture file identity and SHA-256 before editing, recheck immediately before
  replace, create a same-directory verified backup, write through a durable
  temporary file, and atomically replace on Windows/macOS.
- Persist operation/step metadata before live mutation. Re-read and verify after
  replacement; rollback on failure. An unfinished operation blocks later writes
  until it is recovered or explicitly resolved.
- External edits produce a stable conflict state with reload/compare actions;
  the app never silently overwrites them.

### Desktop UX

- Overview uses real Pi state and offers a direct model-management action. Models
  provides scope selection, searchable inventory, current state, diagnostics,
  and fixed row actions; it does not render fixture profiles in production.
- Mutation states remain beside the affected model and cover validating,
  writing, verifying, succeeded, failed, external-change, and recovery-required.
- Models exposes a compact, keyboard-accessible thinking-level selector beside
  scope controls and keeps its pending/error/success state adjacent to it.
- At `1280x800` and `960x640`, Chinese/English and light/dark layouts keep the
  current model, scope, provider/model, credential state, and switch action
  readable and keyboard accessible.

## Acceptance Criteria

- [ ] **MP-AC1:** The packaged Windows application detects the installed Pi
  `0.82.0`, its global/project settings, custom model providers, and the actual
  effective provider/model without a browser-only scenario flag.
- [ ] **MP-AC2:** Models displays every valid discovered model plus localized
  diagnostics for malformed/unsupported entries, and no credential value appears
  in generated bindings, IPC, DOM, logs, database, backup metadata, or tests.
- [ ] **MP-AC3:** Switching a model at either scope changes only the two Pi default
  fields, preserves unrelated bytes/unknown fields, creates a recoverable backup,
  and reports success only after the effective state is re-read.
- [ ] **MP-AC4:** A stale precondition, invalid target, denied write, injected
  replace failure, or failed verification leaves the original effective model
  unchanged and presents reload/recovery behavior.
- [ ] **MP-AC5:** A user can create and manage two custom profiles across the four
  supported API kinds using write-only credentials backed by the operating-system
  credential store and broker helper.
- [ ] **MP-AC6:** Overview and Models pass keyboard, localized state, axe, and
  `1280x800`/`960x640` layout checks with Pi available, missing, unsupported,
  malformed, externally edited, and recovery-required fixtures.
- [ ] **MP-AC7:** Rust unit/integration tests, frontend checks, generated bindings,
  Tauri debug build, and Windows/macOS platform checks pass. Platform-specific
  helper/keychain behavior is not declared complete without hosted proof.
- [ ] **MP-AC8:** A user can set each Pi 0.82 thinking level at global or project
  scope; the mutation changes only `defaultThinkingLevel`, preserves unrelated
  bytes, and verifies the scoped value after the recoverable write.
- [ ] **MP-AC9:** A managed reasoning-capable profile can map Pi `max` to native
  `ultra`; the Models UI labels the effective highest choice Ultra, while no
  settings file or IPC `ThinkingLevel` ever contains an invalid `ultra` value.

## Out Of Scope

- Package catalog/installation, prompts, Skills, MCP, translation, gateway,
  usage, sessions, cloud sync, credential vault sync, and LAN mode. Their routes
  remain truthful unavailable states until their owning child tasks.
- Reading or migrating existing `auth.json` secrets.
- Managing non-Pi clients or exposing the Vite development URL as the product.

## Rollback

Restore the last verified Pi backup and remove only Pi Switch-owned profile
metadata, helper binaries, and secret entries selected by the user. Existing Pi
`auth.json` and unrelated settings/model fields are never touched.
