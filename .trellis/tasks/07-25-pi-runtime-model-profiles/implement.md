# Pi Runtime And Model Profiles - Implementation Plan

## 1. Verified Read-Only Runtime

- Add versioned Pi path/version/settings/models/list-model decoders and safe DTOs.
- Implement bounded executable discovery/process execution on Windows/macOS.
- Replace foundation bootstrap's permanent `missing` fixture with a fresh real
  runtime observation while keeping preview fixtures development-only.
- Add Rust fixtures/tests for installed, missing, unsupported, malformed, and
  permission-denied states; regenerate bindings and update frontend fixtures.
- Build Models inventory and Overview effective-state rendering with loading,
  partial failure, read-only, and compact states.

Gate: packaged Windows GUI displays this machine's actual Pi 0.82 state and no
credential value crosses IPC.

## 2. Lossless Scoped Switch

- Select/prove the JSON syntax editor and duplicate-key policy against sanitized
  global/project fixtures.
- Extend atomic-file abstractions with revision, backup, temp durability,
  platform replace, and failure injection.
- Add migration/repositories for redacted operation and snapshot metadata.
- Implement scope-aware model switch with target validation, observed revision,
  prepared journal, replace, re-read verification, rollback, and startup gate.
- Add scoped `defaultThinkingLevel` observation and recoverable mutation for all
  seven Pi 0.82 levels, using the same revision/backup/rollback protocol.
- Parse and project model `thinkingLevelMap.max`; let managed profiles write
  either native `max` or `ultra` without extending Pi's seven-value enum.
- Add Models scope control and per-row switch mutation; invalidate inventory and
  bootstrap only after backend completion.
- Add the adjacent thinking-level selector with scoped pending/error/success
  states and frontend/component coverage.

Gate: global/project switch round trips preserve unrelated bytes and every
injected failure produces the old or complete new effective state.

## 3. Managed Profiles And Credentials

- Add profile metadata and ordering repositories plus create/edit/duplicate/
  delete validation for all four Pi API kinds.
- Implement Credential Manager/Keychain adapters and contract tests, then build
  and atomically install the minimal `pi-switch-secret` helper.
- Write only helper command references into managed provider entries. Detect but
  never reveal existing literal/environment/command credentials.
- Add profile side panel with common/advanced fields, write-only secret replace,
  test action, delete impact confirmation, and keyboard/focus restoration.

Gate: two managed profiles can be created, tested, switched, and restored; a
canary secret is absent from every prohibited surface.

## 4. Recovery And Quality Gate

- Implement external-change compare/reload and unfinished-operation recovery UI.
- Run focused Rust/frontend tests during each slice.
- Run `npm run check:frontend`, `npm run test:e2e`, `npm run bindings:check`,
  Rust fmt/clippy/test/check, production audit, and Tauri debug build.
- Run `trellis-check`, update proven project specs, record verification evidence,
  and exercise rollback before proposing the child commit.

## Rollback Points

- Stage 1 is read-only and can be disabled without touching Pi files.
- Stage 2 restores the verified backup and retains the operation record.
- Stage 3 deletes only Pi Switch-owned helper/secret/profile metadata selected by
  the user; existing Pi auth and unrelated custom provider entries stay intact.
