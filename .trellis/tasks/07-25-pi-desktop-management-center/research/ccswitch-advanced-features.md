# CCSwitch Advanced Feature Research

## Scope

This note covers the CCSwitch capabilities explicitly requested for Pi Switch:
the local background proxy, usage statistics, cloud synchronization, and session
management. It records reusable product behavior, not code to copy.

## Local Background Proxy

- CCSwitch runs a local HTTP gateway in the Tauri backend. It binds a configured
  address and port, exposes health/status endpoints, and implements Anthropic,
  OpenAI Chat/Responses, and Gemini-compatible routes
  (`src-tauri/src/proxy/server.rs:94` and `src-tauri/src/proxy/server.rs:291`).
- Its default is `127.0.0.1:15721`, although the backend parses the configured
  address rather than hard-coding loopback (`src-tauri/src/proxy/types.rs:42`
  and `src-tauri/src/proxy/server.rs:100`). Configurable binding alone does not
  establish safe LAN exposure or client authentication for all proxy routes.
- The UI separates enabling the feature, starting the service, and taking over a
  client configuration. It shows the listening address, active target, request
  count, success rate, connections, and uptime
  (`src/components/proxy/ProxyPanel.tsx:225`).
- Provider targets can switch while the gateway is running. Routing state,
  circuit-breaker state, and failover queues live in shared backend services
  rather than React state (`src-tauri/src/proxy/server.rs:34`).
- Stopping with restore is distinct from merely stopping the listener. That
  distinction matters because takeover temporarily redirects live client config
  to the local gateway (`src/hooks/useProxyStatus.ts:93`).

### Pi Switch Consequences

- The Pi-only gateway needs only Pi's supported provider protocols, but it must
  cover all four APIs accepted by `models.json`: OpenAI Completions, OpenAI
  Responses, Anthropic Messages, and Google Generative AI.
- Bind to loopback by default. Non-loopback exposure is an advanced setting with
  an explicit warning and authentication requirement.
- The user selected a dedicated, default-off LAN gateway toggle. When enabled,
  Pi Switch must bind only selected interfaces, require a separate rotatable
  client token, and immediately stop non-loopback acceptance when disabled.
  Upstream provider keys are never valid client credentials.
- The intended trust boundary is the user's private home LAN, so the selected
  LAN mode uses HTTP rather than requiring local certificate provisioning. The
  UI must disclose that peers on the same network can observe plaintext
  prompts, responses, and client tokens. Pi Switch must not create UPnP,
  NAT-PMP, or router port mappings and must not bind unselected interfaces.
- Keep `gateway running`, `profile routed through gateway`, and `effective Pi
  default model` as separate states in the UI and backend.
- Takeover must use the same transaction journal and recovery mechanism as model
  switching. A crash must not leave Pi pointing at a stopped gateway without a
  visible recovery action.
- Failover policy, health checks, circuit breaking, and request logging belong in
  backend services. The renderer only edits policy and observes status.

## Usage Statistics

- CCSwitch records normalized request data in SQLite: provider, application,
  request model, effective pricing model, input/output/cache tokens, status,
  latency, streaming flag, and calculated costs
  (`src-tauri/src/proxy/usage/logger.rs:64` and
  `src-tauri/src/proxy/usage/logger.rs:170`).
- Dashboard queries expose summaries, daily trends, provider/model breakdowns,
  paginated request details, and editable model pricing
  (`src-tauri/src/commands/usage.rs:12`).
- Filters are scoped by time, source/provider, and model. New proxy events
  invalidate dashboard queries for near-real-time updates
  (`src/components/usage/UsageDashboard.tsx:94` and
  `src/components/usage/UsageDashboard.tsx:126`).
- CCSwitch can also rebuild usage from client sessions, so statistics are not
  limited to requests seen by its proxy (`src-tauri/src/commands/usage.rs:278`).

### Pi Switch Consequences

- Pi session entries already contain provider, model, token usage, and cost. Use
  session import as the baseline source so statistics remain useful when the
  local gateway is disabled.
- Gateway observations add latency, HTTP status, retries, routing/failover, and
  exact upstream information. Define stable event identities and source
  precedence so a session entry and gateway event are not counted twice.
- Pricing overrides and historical recalculation need an explicit pricing
  version/source. Never silently rewrite the original usage recorded by Pi.
- Request bodies, prompts, responses, headers, and credentials are excluded from
  usage storage by default. Diagnostic capture is a separate opt-in with expiry
  and redaction.

## Cloud Synchronization

- CCSwitch exposes both WebDAV and S3-compatible transports. The UI includes
  common presets and manual upload/download plus optional automatic sync
  (`src/components/settings/WebdavSyncSection.tsx:44` and
  `src/components/settings/WebdavSyncSection.tsx:95`).
- Both transports share a manifest-based protocol. Upload writes artifacts
  first and the manifest last; download validates protocol/database
  compatibility, size limits, hashes, and artifact metadata before applying
  (`src-tauri/src/services/webdav_sync.rs:1` and
  `src-tauri/src/services/webdav_sync.rs:63`).
- Sync operations are serialized with a mutex, and remote metadata can be
  inspected before downloading (`src-tauri/src/services/webdav_sync.rs:30`).
- The CCSwitch snapshot contains database SQL plus a Skills archive. Transport
  credentials are retained in application settings by CCSwitch command code
  (`src-tauri/src/commands/webdav_sync.rs:46` and
  `src-tauri/src/commands/s3_sync.rs:41`). Pi Switch must not copy that plaintext
  credential pattern.
- CCSwitch's sync SQL excludes several local telemetry tables but does not
  exclude the `providers` table. `build_local_snapshot` directly turns
  `export_sql_string_for_sync()` into `db.sql`, while `dump_sql` serializes every
  row of every non-skipped table (`src-tauri/src/services/sync_protocol.rs:105`,
  `src-tauri/src/database/backup.rs:18`, and
  `src-tauri/src/database/backup.rs:433`). Because provider
  `settings_config` can contain `ANTHROPIC_AUTH_TOKEN`, `OPENAI_API_KEY`, and
  similar secrets, CCSwitch does synchronize provider credentials, but this
  inspected revision uploads them inside plaintext SQL rather than an
  application-layer E2E-encrypted vault.

### Pi Switch Consequences

- Support WebDAV and S3-compatible storage behind one snapshot transport
  interface. Credentials stay in Windows Credential Manager or macOS Keychain.
- Sync declarative, user-owned state: model profile metadata, Pi setting/model
  patches, prompt and Skill files owned by the user, resource filters, pricing,
  UI settings, and translation corrections/cache policy.
- Do not sync installed npm/git package directories, derived catalog cache,
  request payloads, transient proxy state, or OS credential-store material.
- Snapshots need a manifest, schema/platform version, per-artifact hashes and
  sizes, device identifier, creation time, and an apply preview. Download is a
  staged import with backup and rollback, never direct replacement while
  reading remote bytes.
- Automatic sync must detect divergent local and remote revisions. It must not
  choose a winner silently when both changed.
- The user selected resource-level three-way merge from the last common
  snapshot. Independent resource changes merge automatically; concurrent edits
  to the same resource retain both versions for explicit resolution. Encrypted
  credentials resolve per item and are never plaintext-merged.

## Pi Session Management

- CCSwitch's session UI provides full-text search, provider/directory grouping,
  message viewing, resume-in-terminal, selection, and batch deletion
  (`src/components/sessions/SessionManagerPage.tsx:189`).
- Its backend uses provider-specific parsers and validates a canonical session
  source path against allowed roots before deletion
  (`src-tauri/src/session_manager/mod.rs:145`).
- Pi already documents a single authoritative format: JSONL files under
  `~/.pi/agent/sessions/`, grouped by working directory, with `id`/`parentId`
  trees (`Pi docs/sessions.md:5` and `Pi docs/session-format.md:3`).
- Pi supports resume, naming, tree navigation, fork, clone, compaction, HTML
  export, and deletion through its own CLI/TUI contract (`Pi docs/sessions.md:22`).

### Pi Switch Consequences

- Parse Pi's versioned session schema and preserve its tree, compaction, branch
  summary, model-change, and extension entries. Do not flatten and rewrite the
  source JSONL.
- Provide cross-project search, metadata and branch-aware reading, native Pi
  resume/fork/export commands, and deletion through trash when available.
- Treat malformed or future-version entries as isolated diagnostics. One bad
  session must not block the rest of the library.
- Session indexing is derived and rebuildable. The source JSONL remains the
  authority and should be watched for changes made by active Pi processes.
