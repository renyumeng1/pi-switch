# Pi Runtime And Model Profiles - Technical Design

## Boundaries

The parent technical design remains authoritative. This child adds four Rust
domains behind thin Tauri commands:

```text
Pi executable/files -> pi_runtime decoders -> application services -> IPC DTOs
                                                       |
Models UI -> generated commands -> model service -> operation coordinator
                                                       |
                                            atomic file + secret-store ports
```

- `pi_runtime` owns executable probing, path/scope resolution, settings/model
  decoding, effective-state reduction, and safe diagnostics.
- `models` owns inventory projections, target validation, managed profile
  metadata, and switch orchestration.
- `recovery` owns preconditions, backups, operation steps, replace/verify/
  rollback, and the startup mutation gate.
- `secrets` owns write-only values, opaque references, keychain access, and the
  helper contract. No other domain can serialize a secret value.

React owns display/form drafts only. TanStack Query observes canonical backend
state. Mutation results carry the verified fresh inventory and seed both the
model-inventory and bootstrap caches directly; only a `config.external_change`
failure re-invalidates the inventory. The manual Refresh action bypasses the
60-second process-probe cache through a dedicated command.

## Contracts

`PiRuntimeDto` reports detection, compatible/writeable state, version,
safe executable provenance, agent directory label, selected project label,
trust state, source health, and effective provider/model/scope.

`ModelInventoryDto` contains source revisions and a list of `ModelOptionDto`:
stable ID, provider ID, model ID/name, API kind, origin, custom/built-in state,
credential state, current scopes, and diagnostics. It contains no raw source
document or credential material.

`SwitchModelInputDto` contains model stable ID, target scope, and the inventory
revision the user observed. `SwitchModelResultDto` returns an operation ID and a
fresh `PiRuntimeDto`; it does not echo edited JSON.

`ThinkingLevel` is a Rust-owned seven-value enum matching Pi 0.82.
`SetThinkingLevelInputDto` contains the level, target scope, and observed source
revision. Inventory reports global, project, and effective values separately so
a global write can be verified even while a project override remains effective.
`ultra` is intentionally absent from this enum. `ModelOptionDto` and managed
profile contracts instead expose `maxMapsToUltra`; profile document edits encode
that choice as `thinkingLevelMap.max = "ultra"`. The renderer may label the `max`
option Ultra only when this model-owned flag is true.

Every command returns `Result<T, AppErrorDto>`. Rust/Specta remains the single
TypeScript contract owner.

## Discovery

1. Resolve explicit configured executable, then platform PATH candidates.
2. Execute the concrete executable with `--version` using structured argv,
   cleared stdin, timeout, bounded stdout/stderr, and no shell.
3. Resolve agent directory from `PI_CODING_AGENT_DIR` or the user profile.
4. Resolve the selected project from application preference. Until a project is
   selected, global scope remains usable and project scope is unavailable.
5. Parse settings and models independently; one damaged optional source yields a
   diagnostic and read-only restriction only where required.
6. Use `pi --list-models` through a versioned decoder for built-in inventory.
   Custom `models.json` remains authoritative for custom provider definitions.

Compatibility initially permits mutation only for `0.82.x`, the installed and
fixture-backed version. Other versions expose observations in read-only mode.
Process results (version probe and model list) are cached for 60 seconds keyed
by executable identity plus the `models.json` revision; file observations are
never cached.

## Lossless JSON And Switching

The implementation uses a maintained JSON syntax parser that exposes source
ranges. It validates duplicate keys and applies span edits to the top-level
`defaultProvider`/`defaultModel`/`defaultThinkingLevel` properties. Insertions
infer indentation and newline style from the source. BOM and all untouched byte
ranges are retained.

The switch service:

1. resolves the inventory stable ID and validates provider/model availability;
2. reads the chosen settings source and verifies the observed revision;
3. builds and reparses a narrow edited document;
4. writes a checksum-addressed backup and durable prepared operation record;
5. delegates replacement to `AtomicFilePort`;
6. re-runs runtime discovery and compares effective provider/model;
7. commits history or rolls the source back and raises recovery-required state.

The first implementation slice may expose switching only after parser,
precondition, backup, replace, and verification tests are all green. Read-only
discovery is allowed earlier.

## Persistence

Migration 0002 adds only non-secret metadata:

- `model_profiles` and ordering metadata;
- `secret_refs` labels/opaque IDs/presence metadata;
- `operations`, `operation_steps`, and `config_snapshots` with hashes and safe
  application-owned backup paths.

Pi documents remain sources of truth. SQLite never stores raw Pi settings,
models JSON, API keys, authorization headers, or helper stdout.

## Platform Adapters

- `ExecutableLocatorPort` returns concrete candidates and provenance.
- A dedicated bounded process runner is introduced instead of overloading the
  interactive `TerminalPort`.
- `AtomicFilePort` gains precondition-aware replace/backup semantics rather than
  pretending its foundation `replace` method is sufficient.
- `SecretStorePort` is backed by Credential Manager/Keychain and covered by the
  existing deterministic fake.

Windows uses same-directory temporary files plus `ReplaceFileW` for replacement.
macOS uses same-volume rename with file and parent-directory sync. The helper is
installed under an application-owned per-user path and invoked only with opaque
UUID arguments.

## UX Shape

Models is a dense table with a scope segmented control, search, health summary,
thinking-level selector, and fixed action column. The table is the first content
section after the toolbar and diagnostics; managed-profile administration sits
below it. Rows sort custom/configured origins before built-in models, then by
provider and model ID. Selecting Add/Edit opens a
stable side panel; secret inputs are blank unless the user explicitly replaces
a credential. The profile editor also exposes the provider-native highest effort
choice for reasoning-capable models. Compact width moves secondary metadata into
a row detail rather than nesting cards.

Overview displays the freshly reduced effective provider/model and navigates to
Models for switching. Critical failures and recovery are persistent bands, not
toasts. Development preview fixtures implement the same transport interface but
remain unreachable in production/Tauri.

## Validation And Rollback

- Sanitized fixtures cover LF/CRLF/BOM, empty objects, unknown nested values,
  duplicate keys, invalid JSON, unwritable files, symlink escape, and external
  revision changes.
- Fake executable/provider and file adapters cover timeout, malformed output,
  auth failure, replace crash points, failed verification, and rollback.
- Canary-secret scans cover DTO serialization, generated bindings, renderer,
  logs, database, backups, diagnostics, temp/process arguments.
- Windows local debug build is required. macOS keychain/replace/helper claims
  remain pending until the hosted matrix passes.
