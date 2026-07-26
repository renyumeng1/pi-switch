# Pi Configuration Mutation Pipeline

## 1. Scope / Trigger

Applies to every command that rewrites a Pi-owned file (`settings.json`,
`models.json`) — model switch, thinking level, profile upsert/delete/reorder —
and to every future domain (packages, prompts, MCP) that mutates Pi state.
Pi owns these files and can change them while the app runs; the pipeline exists
so a crash or concurrent edit never produces a half-written or silently
overwritten configuration.

## 2. Signatures

```text
Commands (src-tauri/src/commands/models.rs), each returns the fresh inventory:
  get_model_inventory() -> ModelInventoryDto            (cached process probe)
  refresh_model_inventory() -> ModelInventoryDto        (cache-bypassing)
  switch_model(SwitchModelInputDto) -> SwitchModelResultDto
  set_thinking_level(SetThinkingLevelInputDto) -> ...ResultDto
  upsert_model_profile / delete_model_profile / reorder_model_profiles

Service (domains/pi_runtime/mod.rs), prepare/commit/rollback split:
  prepare_model_switch(..) -> PreparedModelSwitch       (plans against current bytes)
  commit_model_switch(PreparedModelSwitch) -> ..        (replace + verify)
  prepare_profile_upsert / prepare_profile_delete -> PreparedProfileMutation
  commit_profile_mutation / rollback_profile_mutation

Document layer (domains/pi_runtime/document.rs), bytes in -> bytes out, pure:
  ParsedDocument::parse(&[u8])
  edit_model_defaults / edit_thinking_level / upsert_model_profile / delete_model_profile
  sha256(&[u8]) -> String                               (revision identity)
```

## 3. Contracts

- **Narrow document edits only.** Edits are jsonc-parser CST span replacements.
  BOM, CRLF, comments, formatting, and unknown fields are preserved
  byte-for-byte outside the edited span. Duplicate keys are rejected, never
  resolved silently. A whole-file serde round-trip rebuild is forbidden.
- **Precondition revision.** `prepare_*` captures `sha256` of the bytes it
  planned against. Immediately before replacement the file identity is
  re-checked; a mismatch aborts with `config.external_change` without writing.
- **Recoverable ordering.** `backup write_new -> DB journal row 'prepared' ->
  identity recheck -> atomic replace -> re-read and verify effective state ->
  journal commit (or rollback restoring backup bytes)`.
- **Mutation gate.** `ensure_mutations_available` rejects new writes with
  `config.recovery_required` while any journal row is `prepared` or
  `recovery_required` (unfinished operation found at startup).
- **Result payload.** Success responses carry the inventory re-read from disk
  after the mutation. The renderer seeds caches from it and never refetches
  (see `frontend/state-management.md`, Mutation Result Contract).
- **Secrets.** `SecretValue` is never serialized. DTOs expose `credentialState`
  only. Pi config stores a `!<pi-switch-secret> <uuid>` broker reference; the
  material lives in the OS credential store. The database stores opaque
  references and presence flags only.

## 4. Validation & Error Matrix

| Condition | Error code | Retryable |
| --- | --- | --- |
| Desktop capability failed | `platform.operation_failed` | yes |
| Pi probe/process failed | `pi.process_failed` | yes |
| Config unparsable / duplicate key | `pi.config_invalid` | no |
| Revision mismatch before replace | `config.external_change` | yes |
| Target model absent from live inventory | `model.unavailable` | no |
| Scope not writable (untrusted project) | `config.scope_read_only` | no |
| Unfinished prepared operation | `config.recovery_required` | no |
| Post-replace verify failed (rolled back) | `config.verification_failed` | yes |
| Profile field invalid | `profile.invalid` + `field` | no |
| Provider identity duplicate | `profile.conflict` | no |
| Managed profile drifted from Pi config | `profile.out_of_sync` | no |
| Deleting the active profile | `profile.active` | no |
| Profile row missing | `profile.missing` | no |
| Sidecar broker missing | `profile.secret_broker_unavailable` | no |

Every variant maps to a static `safe_message`; internal chains never cross IPC.

## 5. Good/Base/Bad Cases

- **Good**: revision matches -> replace + verify succeed -> journal committed,
  response carries the new effective inventory.
- **Base**: stale revision or external edit at commit time -> abort with
  `config.external_change`; the externally written bytes stay untouched.
- **Bad**: crash after replace, before verify -> journal row stays `prepared`;
  next startup flags recovery, `ensure_mutations_available` blocks writes until
  the user resolves; backup bytes still exist for restore.

## 6. Tests Required

- Document tests: BOM/CRLF/unknown-field preservation, duplicate-key rejection,
  span-edit stability (`document.rs` unit tests).
- Failure injection: wrap `AtomicFilePort` (`FailOnce`, `DropWriteOnce` in
  `pi_runtime` tests). Every injected failure must leave either the original
  bytes or the complete new bytes — assert on file bytes, effective model, and
  journal state. Cover: stale revision, external change at commit, replace
  failure, failed verification with rollback.
- Canary assertions: serialized DTOs, DB rows, renderer bindings, and redacted
  errors never contain secret material.

## 7. Wrong vs Correct

### Wrong

```rust
let mut cfg: Settings = serde_json::from_slice(&bytes)?;
cfg.default_model = Some(target);
files.replace(path, serde_json::to_vec_pretty(&cfg)?)?; // drops unknown fields, reformats, no precondition
```

### Correct

```rust
let prepared = service.prepare_model_switch(scope, &input)?; // plans span edit + sha256 revision
service.commit_model_switch(prepared)?;                      // backup -> journal -> recheck -> replace -> verify
```
