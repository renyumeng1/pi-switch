# Pi Desktop Management Center - Phased Implementation Plan

## 1. Execution Policy

- This directory is the Trellis parent task. It owns the source PRD, shared
  technical design, child map, cross-child acceptance, and final integration
  review. It is not the normal implementation target.
- Product implementation does not begin until the user approves `prd.md`,
  `design.md`, and this plan.
- After approval, create the child tasks listed below and start the first child,
  not this parent. Each child receives a focused PRD/checklist derived from the
  parent and is implemented, checked, committed, and archived independently.
- The repository's Codex mode defaults to inline. Each child therefore loads
  `trellis-before-dev` before edits and `trellis-check` after edits; the parent
  `implement.jsonl`/`check.jsonl` seed rows are not implementation context.
- A child may expose a mutating UI action only after its recovery and failure
  path is tested. Feature flags/default-off settings protect incomplete advanced
  domains.
- Windows and macOS are first-release gates for every platform-sensitive child.

## 2. Delivery Milestones

| Milestone | User-visible outcome | Child tasks |
| --- | --- | --- |
| A - Safe core | App shell detects Pi, manages secrets, and switches model profiles recoverably | 01-02 |
| B - Ecosystem | Packages, prompts, Skills, MCP, and bilingual Package reading | 03-05 |
| C - Local operations | Loopback routing, session library, and reconciled usage | 06-08 |
| D - Cross-device | Non-secret WebDAV/S3 sync, conflict merge, encrypted credential vault | 09-10 |
| E - Advanced/release | Opt-in LAN gateway and full Windows/macOS integration release | 11-12 |

Milestones are ordered by safety dependency, not by visual priority. Catalog and
read-only indexing work may proceed after foundation, but no later child may
bypass an unfinished configuration/recovery contract.

### 2.1 UI Delivery Gates

The PRD UI requirements are implementation inputs, not a final integration
polish pass:

| UI scope | Primary child | Required evidence before child completion |
| --- | --- | --- |
| UI1, UI12-UI14 foundation | 01 | routed shell, Pi context/state fixtures, design tokens, keyboard baseline, four viewport/theme/locale screenshot combinations |
| UI2-UI3 Overview and Models | 02 | effective-state quick switch, compact table/detail forms, missing/read-only/external-edit/recovery states |
| UI4 Packages | 03; translation completed by 05 | catalog/local/detail responsive flow, visible safety/install controls, paragraph-paired translation states |
| UI5-UI6 Prompts, Skills, MCP | 04 | provenance tables, editable/read-only detail behavior, adapter-missing/source-stack/test states |
| UI7 Gateway | 06; LAN flow completed by 11 | three independent gateway states, routing/recovery, selected-interface/token workflow |
| UI8 Usage | 08 | filters, trends, breakdown/request/pricing views, provisional reconciliation state |
| UI9 Sessions | 07 | wide split view, compact return flow, branch reader, partial corruption state |
| UI10 Sync/vault | 09; vault flow completed by 10 | preview/conflict workspace, transport state, locked/setup/recovery credential flows |
| UI11 Settings/recovery | 01 shell; domains add controls; 12 integrates | secondary settings only, operation history/backups/diagnostics and cross-domain recovery |
| AC20-AC25 final matrix | 12 | Windows/macOS packaged runs, localized screenshot matrix, accessibility and every critical UI state |

Each child copies its UI IDs and relevant acceptance criteria into its own PRD.
It must implement loading, empty, failure, permission, recovery, and compact
states together with the happy path; placeholders do not satisfy child review.

## 3. Planned Trellis Child Map

Child task directories are created after parent-plan approval. Slugs below omit
the date prefix that `task.py create` adds.

| No. | Planned slug | Deliverable | Depends on | Parent acceptance |
| --- | --- | --- | --- | --- |
| 01 | `desktop-foundation` | Tauri/React shell, typed IPC, SQLite, platform ports, CI and test harness | none | AC9 foundation; AC20, AC21, AC24 foundation |
| 02 | `pi-runtime-model-profiles` | Pi discovery, lossless config transactions, secret broker, model profile switching and recovery | 01 | AC1, AC2, AC6, AC7; AC21-AC22 |
| 03 | `package-catalog-operations` | `pi.dev` adapter/cache and Pi CLI Package install/update/filter/remove | 01, Pi discovery from 02 | AC3, AC11; AC22 |
| 04 | `prompt-skill-mcp-management` | Provenance-aware prompts/Skills and six-source MCP management | 02, 03 inventory contracts | AC4, AC10; AC22 |
| 05 | `package-content-translation` | Immersive bilingual Package metadata/README with DeepLX and LLM providers | 03, secrets from 02 | AC5, AC16; AC22 |
| 06 | `local-gateway-routing` | Loopback gateway, four API adapters, routing/failover/circuit breaking and takeover recovery | 02 | AC12; AC23 |
| 07 | `pi-session-library` | Versioned JSONL index/search/tree reader and native resume/fork/export/trash actions | 01, Pi discovery from 02 | AC15; AC23 |
| 08 | `usage-analytics` | Session/gateway reconciliation, trends, filters, pricing versions and recalculation | 06, 07 | AC13; AC23 |
| 09 | `cloud-sync-merge` | WebDAV/S3 non-secret snapshots, conditional publishing, preview and three-way merge | 02, serializable resources from 03-05 | AC14, AC19; AC23 |
| 10 | `encrypted-credential-vault` | Optional E2E vault, recovery key, rotation and cross-device keychain import | 02, 09 | AC6, AC17; AC23 |
| 11 | `lan-gateway-background` | HTTP LAN toggle, interface binding, client auth, tray/autostart lifecycle | 06 | AC18; AC23 |
| 12 | `desktop-integration-release` | Cross-domain UX, migrations, performance, accessibility, installers and final Windows/macOS gates | 01-11 | AC8, AC9, AC20-AC25 and parent-wide regression |

The tree records ownership only. The dependency column is copied into each
child's own artifacts because Trellis parent/child relationships do not enforce
execution order.

## 4. Phase Details

### Child 01 - Desktop Foundation

Deliverables:

- Initialize npm and Cargo workspaces, Tauri 2, strict TypeScript, React/Vite,
  formatting/lint/test scripts, lockfiles, and dependency/license policy.
- Establish the repository layout from `design.md`, generated typed IPC, stable
  error DTOs, tracing/redaction foundation, and minimal Tauri capabilities/CSP.
- Add SQLite connection/migration infrastructure and repositories without
  product-domain tables containing secrets.
- Define platform ports with production Windows/macOS adapters or compile-safe
  stubs plus test fakes: paths, atomic files, executable discovery, keychain,
  trash, terminal, interfaces, autostart, and watchers.
- Build the operational shell, navigation, Pi context placeholder, design
  tokens, accessibility baseline, query provider, and deterministic mock backend.
- Create CI for Windows and macOS, fixture conventions, frontend screenshot
  harness, Rust integration harness, and packaged smoke-test entry point.

Evidence/validation:

- clean install and dev startup
- generated bindings compile without frontend casts
- empty database migrates from zero and reopens
- CSP/capability audit proves renderer lacks arbitrary shell/filesystem access
- representative compact/standard desktop screenshots have no overlap
- debug and release bundles compile on Windows/macOS runners

Rollback point: the child adds only application-owned files and database state;
removing its app-data directory returns to a pre-install state.

### Child 02 - Pi Runtime And Model Profiles

Deliverables:

- Complete the required foundation spikes for Pi discovery, exact CLI contracts,
  lossless JSON editing, platform replace semantics, and helper packaging.
- Implement Pi executable/version/path/project/trust inventory with read-only
  compatibility mode for unsupported versions.
- Implement syntax-tree edits, precondition hashes, backups, durable operation
  journal, startup recovery gate, and external-change diff/reload flow.
- Implement Credential Manager/Keychain adapter and the minimal
  `pi-switch-secret` helper, including atomic installation/update.
- Implement profile metadata, four provider API forms, write-only secret fields,
  connectivity tests, order/duplicate/edit/delete, direct switching, and recovery
  history.
- Build Overview and Models screens using effective Pi state after every action.

Evidence/validation:

- fixture round trips preserve unknown fields, unrelated formatting, line
  endings/BOM, and reject duplicate/invalid structures
- crash injection after each journal step results in old or complete new state
- concurrent external edit blocks commit and offers reload/diff
- secret can be resolved by the helper on both platforms but is absent from DB,
  logs, renderer responses, backup, diagnostics, and process arguments
- fake providers cover success, timeout, auth failure, invalid model, and all
  four API kinds

Rollback point: restore the last verified Pi backup and uninstall only the
app-owned helper/secret entries selected by the user. Existing `auth.json` is
never touched.

### Child 03 - Package Catalog And Operations

Deliverables:

- Freeze sanitized `pi.dev` list/detail fixtures and implement versioned HTML
  adapters, optional fields, parser diagnostics, cache metadata, and stale mode.
- Safely render sanitized Package metadata, manifest, README, links, and media.
- Implement local installed Package inventory and join catalog/local state
  without inventing identity or precedence rules.
- Wrap `pi install/remove/update/list/config` with exact argv, timeouts,
  cancellation, project trust/scope checks, risk confirmation, progress, and
  post-operation state verification.
- Provide catalog/local tabs, search/type/sort/page state, Package detail, and
  scoped install/update/resource-filter/remove workflows.

Evidence/validation:

- fixture mutations simulate selector drift, missing fields, huge responses,
  unsafe markup/URLs, one bad row, redirects, timeout, and offline cache
- fake Pi CLI proves exact command arguments and no shell interpolation
- install is never triggered by navigation/detail loading
- global/project duplicate behavior matches Pi and failed operations leave
  verified local state visible

Rollback point: Package actions use Pi's own remove/config commands and the
operation history; catalog cache is disposable.

### Child 04 - Prompts, Skills, And MCP

Deliverables:

- Build a shared provenance-aware resource inventory with canonical identities,
  global/project scope, Package ownership, effective/shadowed state, and
  diagnostics.
- Add prompt and Skill viewers/editors for user-owned files, explicit Package
  copy-to-customize, import/export, filtering, and recovery.
- Implement the `pi-mcp-adapter` detector and six-source parser/reducer.
- Show MCP source, shadowing, transport, lifecycle, configured enabled state,
  runtime state, and sensitive placeholders separately.
- Implement read-only validation, explicit connection test, app-managed secret
  references, and narrow Pi-only `disabled` overrides.

Evidence/validation:

- precedence table and same-name collision fixtures cover all six MCP levels
- discovery/validation launches no command, network connection, or OAuth
- inherited enable/disable changes only `.pi/mcp.json`
- Package resources are read-only and Package filters remain the enable unit
- canonical path/symlink/path-traversal tests protect edits and imports

Rollback point: every file edit uses the common journal/backups; removing a
narrow override restores inherited MCP behavior.

### Child 05 - Package Content Translation

Deliverables:

- Implement safe Markdown/HTML structural segmentation and protected spans.
- Implement stable segment/cache identity, visible-range queueing, cancellation,
  cache retention, corrections, and source/policy invalidation.
- Implement DeepLX and configurable OpenAI-compatible LLM translation providers
  using secret references and provider health/test flows.
- Add original/bilingual/translated modes to Package list/detail/README without
  changing Package files or blocking install/security controls.

Evidence/validation:

- headings, lists, tables, code fences, inline commands, config keys, URLs,
  mixed-language text, malicious HTML, and prompt-injection text fixtures
- partial provider failure affects one segment only; retry and cache behavior is
  deterministic
- provider secrets never reach translation cache or rendered errors
- desktop screenshot tests prove stable paragraph pairing and no layout overlap

Rollback point: disable a provider and clear sidecar cache/corrections; original
catalog content remains intact.

### Child 06 - Loopback Gateway And Routing

Deliverables:

- Complete four-protocol streaming/pass-through spikes and declare supported
  conversion feature matrices.
- Implement supervised Axum service, minimal health endpoint, client auth,
  limits/timeouts, graceful drain, route snapshots, and upstream secret lookup.
- Implement provider adapters, header/query credential sanitation, model routing,
  health checks, safe retry classification, failover, and circuit breaker.
- Append redacted request/attempt metadata with stable IDs; never store bodies or
  credential headers.
- Implement gateway profile projection and recoverable Pi takeover/restore.
- Build Gateway screen separating service, takeover, and upstream state.

Evidence/validation:

- streaming fixtures for all four APIs, cancellation, disconnect, 429/5xx,
  timeout, malformed upstream, auth failure, and first-byte replay boundary
- one logical request retains one ID across attempts
- unsupported conversion features fail before forwarding
- crash/quit while takeover is active restores or surfaces a startup recovery
  action before Pi remains pointed at a dead port

Rollback point: stop with restore to the recorded direct profile; gateway policy
tables can be disabled without affecting direct Pi profiles.

### Child 07 - Pi Session Library

Deliverables:

- Freeze versioned Pi JSONL fixtures and implement streaming decode, isolated
  diagnostics, tree/branch/compaction/name/model projections, and canonical IDs.
- Implement watcher-driven incremental indexing, overflow full rebuild, SQLite
  FTS5, index clearing, and exclusion from sync/diagnostics.
- Build cross-project search/filter, branch-aware reader, metadata, and corrupted
  entry presentation.
- Integrate bounded native Pi resume/fork/export operations, platform terminal
  launch, exact-root validation, and system trash deletion.

Evidence/validation:

- large, malformed, partially written, moved, deleted, and future-version files
- replay and incremental projection produce identical state
- source changes invalidate stale results without rewriting JSONL
- deletion cannot escape allowed roots and is recoverable from system trash

Rollback point: delete/rebuild the derived index; source JSONL remains unchanged
except explicit user trash actions.

### Child 08 - Usage Analytics

Deliverables:

- Implement immutable session/gateway source events and deterministic canonical
  reconciliation with provisional gateway-only state.
- Add immutable pricing versions, provider/model mapping, original-vs-derived
  cost fields, and deterministic historical recalculation.
- Add summaries, trends, provider/model/profile filters, request metadata table,
  data retention controls, and near-real-time invalidation.

Evidence/validation:

- one request observed by both sources counts once before/after index rebuild
- concurrent requests and delayed session writes do not merge incorrectly in
  controlled fixtures; uncertain records remain explicit rather than duplicated
- pricing changes never overwrite original Pi usage/cost
- schema/log scans prove prompt, response, headers, and secrets are absent

Rollback point: rebuild projections from immutable source events and Pi sessions;
pricing versions remain append-only.

### Child 09 - Non-Secret Cloud Sync And Merge

Deliverables:

- Implement `SnapshotTransport`, WebDAV, and S3-compatible adapters with local
  keychain transport credentials, limits, cancellation, and connection tests.
- Freeze manifest/resource formats, immutable remote layout, staged validation,
  conditional latest publishing, bounded history, and diagnostics.
- Serialize eligible non-sensitive profile metadata, user-owned prompt/Skill
  files, resource filters, pricing, UI settings, translation corrections/policy,
  and tombstones; exclude packages, sessions, caches, telemetry bodies, runtime
  state, and secrets.
- Implement last-common-baseline tracking, resource-level three-way merge,
  diffs, conflicts, keep-both, preview, transactional apply, and auto-sync
  debounce/serialization.

Evidence/validation:

- representative WebDAV and MinIO services on both platforms
- corrupt manifest/hash, oversized ZIP, path traversal, missing artifact,
  incompatible version, network interruption, and ETag/version race
- matrix for create/edit/delete on base/local/remote, including two devices
- no new common baseline is published while conflicts remain
- artifact scan contains no credential/plain session/cache data

Rollback point: remote snapshots are immutable, latest publish is conditional,
and local apply uses backups; disable auto-sync without affecting manual/local
state.

### Child 10 - Encrypted Credential Vault

Deliverables:

- Implement reviewed `VaultEnvelopeV1` with random DEK, Argon2id passphrase wrap,
  recovery-secret wrap, authenticated metadata, zeroizing memory, and strict
  version/parameter bounds.
- Build opt-in setup, eligible credential selection, recovery-key export/confirm,
  optional local remember, lock/unlock, item conflict selection, rotation, and
  disable flows.
- Upload/download only `vault.bin` ciphertext through Child 09 transport.
- Implement atomic target-keychain import with rollback and no plaintext temp.

Evidence/validation:

- known-answer/round-trip tests, wrong password/key, tamper, nonce uniqueness,
  truncated/oversized/hostile parameters, version mismatch, and interrupted import
- second-device recovery via passphrase and independently via recovery key
- remote objects, manifests, cache, logs, diagnostics, process lists, and temp
  directories scanned for generated canary secrets
- WebDAV/S3 credentials are never selected into their own vault

Rollback point: previous immutable vault snapshot remains available; failed
rotation/import leaves prior remote pointer and local keychain entries intact.

### Child 11 - LAN Gateway And Background Lifecycle

Deliverables:

- Implement default-off LAN mode, concrete interface enumeration/selection,
  HTTP binding, 256-bit rotatable client token, auth middleware, limits, and
  safe disable/drain.
- Add explicit same-network plaintext warning and endpoint/token setup workflow.
- Prove no wildcard/unselected bind, UPnP, NAT-PMP, router mapping, public relay,
  or automatic broad firewall rule path exists.
- Implement tray/menu-bar behavior, explicit Quit restore, launch-at-login and
  gateway auto-start as separate opt-ins.

Evidence/validation:

- authorized/unauthorized clients on selected and unselected interfaces
- token rotation invalidates the prior token and logs never contain either
- close/reopen/quit/reboot simulations preserve the three gateway states and
  restore Pi when required
- Windows private-network firewall and macOS incoming-connection diagnostics

Rollback point: disable LAN mode and remove its client token; loopback gateway
and direct model profiles continue working.

### Child 12 - Integration And Release

Deliverables:

- Run parent-wide UX consistency, accessibility, responsive layout, localization,
  error/recovery, cache/index clear, and cross-domain state reviews.
- Test migrations from every child-produced schema, operation recovery at app
  startup, concurrent Pi activity, unsupported Pi/catalog/MCP/session versions,
  and feature-disable paths.
- Profile startup, catalog virtualization, session indexing, translation queue,
  gateway streaming, usage queries, and sync memory/disk bounds; fix regressions
  without weakening contracts.
- Finalize app identity, icons/assets, installer metadata, code signing and macOS
  notarization configuration, privacy/security notices, and update policy.
- Build signed/release-candidate Windows and macOS installers and run clean-machine
  smoke suites with Pi installed/uninstalled.
- Perform the final AC1-AC25 review and update Trellis specs with actual project
  conventions before release commit.

Rollback point: release remains gated until both platform candidates pass. A
failed candidate does not migrate user state; migration backups permit returning
to the last supported build where schema compatibility allows.

## 5. Standard Quality Gate Per Child

Child 01 establishes exact scripts; later children run the same stable set:

```text
npm run format:check
npm run lint
npm run typecheck
npm run test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run test:integration
npm run build
```

Platform-sensitive children additionally run packaged Tauri smoke tests on both
Windows and macOS. Child 12 runs the release-build/signing/notarization commands.
Tests that require WebDAV, S3, provider mocks, or LAN peers use isolated fixtures
and ephemeral ports; no real user credentials or Pi files enter CI.

Before each child finishes:

1. Run focused tests during implementation.
2. Load `trellis-check` and run its spec/cross-layer review.
3. Run the full child quality gate, not only tests for the last edit.
4. Exercise the documented rollback point.
5. Scan changed logs/fixtures/snapshots for secret canaries.
6. Update project specs with conventions proven by code.
7. Present a scoped commit plan; never include unrelated dirty files.

## 6. Parent Integration Gates

The parent is ready to close only when:

- all planned children are archived with their acceptance evidence
- AC1-AC25 are traced to passing automated/manual evidence, including the
  UI12 state matrix and UI14 keyboard/localization checks
- Windows and macOS clean-machine tests cover Pi present, Pi absent, keychain
  denial, unsupported Pi version, gateway recovery, sync conflict, and vault
  recovery
- no application-controlled path stores plaintext managed credentials outside
  the OS credential store or unlocked process memory
- Pi files, Package state, MCP sources, and session JSONL remain authoritative
- every mutating workflow has a visible and tested recovery path
- Package catalog/translation failure cannot block local Pi management
- default installation exposes no LAN listener, auto-sync, vault, autostart, or
  gateway takeover without explicit user action

## 7. Highest-Risk Review Points

| Risk | Earliest proof | Stop condition |
| --- | --- | --- |
| Pi config corruption/external races | Child 02 AST + crash fixtures | No mutating feature proceeds without deterministic recovery |
| Broker cannot work reliably across signed bundles | Child 02 platform spike | Change helper packaging/secret reference adapter before profiles ship |
| `pi.dev` parsing drift | Child 03 fixture diagnostics | Catalog becomes stale/offline; local management remains enabled |
| Protocol conversion loses semantics | Child 06 feature matrix | Reject unsupported route before forwarding |
| Usage double counting | Child 08 reconciliation fixtures | Do not publish combined totals until deterministic projection passes |
| Remote overwrite/data loss | Child 09 conditional publish + merge matrix | Auto-sync remains disabled |
| Vault design/implementation weakness | Child 10 crypto/security review | Credential sync remains unavailable; ordinary sync unaffected |
| LAN exposure exceeds selected trust boundary | Child 11 interface/auth tests | LAN toggle remains hidden/disabled |

## 8. Planning-To-Execution Handoff

After the user approves all three parent artifacts:

1. Create and link the planned child tasks, at least Child 01 immediately; later
   children may be created just in time to avoid stale duplicated plans.
2. Copy the relevant parent requirement/acceptance IDs and dependencies into the
   child PRD; link, rather than duplicate, shared design sections where possible.
3. Run the parent task validator. Keep the parent in planning/coordination state.
4. Start `desktop-foundation` and load `trellis-before-dev`.
5. Do not start a later child until its declared dependencies have acceptance
   evidence, even if the task tree itself permits it.
