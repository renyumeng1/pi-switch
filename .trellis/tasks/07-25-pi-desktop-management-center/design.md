# Pi Desktop Management Center - Technical Design

## 1. Status And Scope

This document defines the technical architecture for the parent task described
in `prd.md`. It is a design contract, not implementation approval. The parent
task owns cross-domain requirements and integration acceptance; independently
verifiable child tasks own product code.

The first supported desktop platforms are Windows and macOS. Linux is excluded
from the first release, but platform-specific behavior is hidden behind explicit
ports so a later Linux implementation does not require domain rewrites.

## 2. Architecture Drivers

1. Pi CLI and Pi-owned files remain authoritative. Pi Switch must not create a
   second package, resource, MCP, or session truth model.
2. Configuration writes must preserve unknown data, detect external edits, and
   be recoverable after process or machine failure.
3. Secrets must not enter SQLite, renderer state after submission, logs,
   diagnostics, ordinary exports, or ordinary sync artifacts.
4. External contracts are independently versioned and fallible: Pi CLI output,
   Pi JSON/JSONL, `pi-mcp-adapter`, `pi.dev` HTML, provider APIs, WebDAV, and S3.
5. Gateway, indexing, translation, and synchronization perform long-running or
   concurrent work and must survive renderer navigation without living in React
   component state.
6. Windows and macOS differ in atomic replacement, credential storage, trash,
   terminal launching, process discovery, firewall behavior, and app lifecycle.
7. A Package is the install unit; extension, prompt, Skill, and theme views are
   projections over installed/local resources.

## 3. Chosen Technology Stack

| Area | Choice | Reason |
| --- | --- | --- |
| Desktop shell | Tauri 2 | Small native shell, Rust access to files/processes/keychains, proven by the reference app |
| Renderer | React + TypeScript (strict) + Vite | Mature desktop UI ecosystem and clear feature-module boundaries |
| Navigation and backend state | TanStack Router + TanStack Query | Route-owned view state and explicit cache invalidation for Tauri RPC |
| Forms and validation | React Hook Form + Zod | Typed form workflows and immediate user-facing validation; Rust remains authoritative |
| UI primitives | Radix primitives, Tailwind CSS, Lucide icons | Accessible controls, restrained operational layout, and familiar iconography |
| Backend runtime | Rust stable + Tokio | Safe platform integration and concurrent background services |
| Local database | SQLite through `rusqlite` with bundled SQLite | Single-user embedded persistence, FTS5, explicit transactions, simple cross-platform packaging |
| HTTP clients | `reqwest` with rustls | Shared outbound transport for catalog, translation, WebDAV, and upstream APIs |
| Local gateway | Axum + Tower | Streaming HTTP support, middleware, limits, auth, and graceful shutdown |
| Typed IPC | Tauri commands/events with generated Specta bindings | One contract owner; renderer does not cast raw payloads |
| File watching | `notify` behind a watcher port | Detect Pi changes without tying domain code to OS watchers |
| Secret storage | `keyring` plus platform-specific hardening | Windows Credential Manager and macOS Keychain behind one port |
| Vault crypto | Argon2id, HKDF-SHA-256, XChaCha20-Poly1305, `secrecy`, `zeroize` | Maintained primitives for a versioned envelope; no application-written crypto primitive |
| HTML/Markdown | html5ever/`scraper`, `ammonia`, `pulldown-cmark` | Structured parsing, sanitization, segmentation, and safe renderer output |
| S3 | Official AWS Rust SDK, feature-minimized | Correct signing and broad S3-compatible behavior |

Exact dependency versions are pinned by lockfiles during the foundation child
task after a Windows/macOS build spike. No CDN scripts, remote JavaScript, or
runtime-loaded UI code are permitted.

## 4. System Shape

```mermaid
flowchart LR
    UI["React feature modules"] --> IPC["Generated typed Tauri bindings"]
    IPC --> APP["Rust application services"]
    APP --> DOM["Domain modules and policies"]
    DOM --> PORTS["Infrastructure ports"]
    PORTS --> PI["Pi CLI and Pi files"]
    PORTS --> DB["SQLite metadata and indexes"]
    PORTS --> SEC["Windows Credential Manager / macOS Keychain"]
    PORTS --> NET["pi.dev, providers, WebDAV, S3"]
    APP --> BG["Gateway, watchers, indexers, sync supervisor"]
    BG --> DOM
```

The renderer can request work and observe normalized state. It cannot directly
read arbitrary files, launch arbitrary commands, resolve secrets, or construct
provider requests. Tauri capabilities expose only the minimum commands and
events required by each feature.

### 4.1 Repository Layout

```text
src/
  app/                     # shell, routes, error boundaries, providers
  features/
    overview/
    models/
    packages/
    prompts/
    skills/
    mcp/
    gateway/
    usage/
    sessions/
    sync/
    settings/
  components/              # shared UI primitives only
  bindings/                # generated Rust IPC bindings; never hand-edited
  lib/                     # formatting, query keys, frontend-only utilities

src-tauri/
  src/
    app/                    # composition root, task supervisor, command registry
    commands/               # thin typed IPC entry points
    domains/
      pi_runtime/
      models/
      packages/
      resources/
      mcp/
      translation/
      gateway/
      usage/
      sessions/
      sync/
      recovery/
    infrastructure/
      database/
      filesystem/
      process/
      network/
      platform/
      secrets/
    contracts/              # DTOs, error DTOs, versioned external decoders
  migrations/
  capabilities/

crates/
  pi-switch-secret/         # minimal broker executable invoked by Pi !command
  pi-switch-secret-store/   # small shared key naming/access contract

tests/
  fixtures/                 # sanitized Pi, MCP, catalog, session, sync fixtures
  integration/
```

Feature modules may depend on shared UI primitives and generated bindings, but
not on another feature's component internals. Rust domain modules depend on
ports/traits; the composition root selects Windows/macOS implementations.

## 5. Sources Of Truth

| Data | Authority | Pi Switch persistence |
| --- | --- | --- |
| Pi installation/version | Resolved executable and `pi --version` | Last observation and diagnostics only |
| Effective Pi settings/models | Pi global/project JSON files | Profile metadata, hashes, and recovery snapshots |
| Installed Packages and filters | Pi CLI plus Pi settings | Derived inventory/cache only |
| Prompt/Skill files | Canonical user/project/package files | Search metadata; user-owned sync artifacts where selected |
| MCP definitions | Six adapter sources in documented precedence | Derived effective view and Pi-only overrides |
| Secrets | OS credential store or existing Pi/MCP stores | Opaque IDs and non-sensitive labels only |
| Package catalog | `pi.dev` discovery metadata | Versioned stale-capable cache |
| Pi sessions | Pi JSONL files | Rebuildable metadata/FTS index, never synced |
| Gateway observations | Pi Switch gateway | Immutable local events and derived usage projection |
| App preferences/history | Pi Switch | SQLite |
| Sync snapshots | User's WebDAV/S3 remote | Local baseline metadata and staged artifacts |

SQLite is not a secret vault. The database can contain local session search
text, which may be sensitive even though it is not a credential. Session index
files use user-only permissions, are excluded from sync/diagnostics, can be
cleared, and are always rebuildable from Pi JSONL.

## 6. Cross-Layer Contracts

### 6.1 IPC

- Rust owns command input/output structs and generates TypeScript bindings.
- Commands return `Result<T, AppErrorDto>`; they never return ad hoc JSON maps.
- `AppErrorDto` contains a stable `code`, user-safe `message`, optional
  `field`, optional `operationId`, retryability, and redacted diagnostic ID.
- Secrets are write-only command fields. Successful responses return a
  `SecretRefDto` with ID, label, kind, created time, and presence, never value.
- Dates use RFC 3339 UTC strings; byte counts are integers; currency amounts use
  decimal strings plus currency code; token counts use 64-bit integers.
- Long operations return an operation ID and emit typed progress/state events.
  The UI re-queries canonical state after completion instead of treating an
  event payload as the new source of truth.

### 6.2 External Decoding

Each external format has one decoder/normalizer owner:

- `PiSettingsDocument`, `PiModelsDocument`, and their lossless mutation layer
- `PiCliResult` per supported command/version
- `McpSourceDocument` and the six-source reducer
- `CatalogPageV1` / `CatalogDetailV1`
- versioned `PiSessionEntry` variants and projections
- `SyncManifestV1` and `VaultEnvelopeV1`
- DeepLX and compatible LLM translation response decoders

Unknown variants are preserved or isolated as diagnostics at the boundary.
React components never parse raw JSON/HTML/JSONL or infer source precedence.

## 7. Platform Ports

The following traits are defined in Rust domain-facing interfaces:

- `AppPathsPort`: Pi, app data, cache, logs, backups, and helper locations.
- `ExecutableLocatorPort`: resolves `pi`, Node/npm/git, and records provenance.
- `AtomicFilePort`: same-directory temp writes, durability, replace, backup, and
  file identity/hash checks.
- `SecretStorePort`: create/read/update/delete opaque secret entries.
- `TrashPort`: recoverable deletion with canonical-root validation.
- `TerminalPort`: launch Pi resume/fork workflows without renderer shell access.
- `NetworkInterfacePort`: enumerate concrete unicast addresses and bind only
  selected LAN interfaces.
- `AutostartPort`: optional app startup registration, disabled by default.
- `FileWatcherPort`: coalesced change events and overflow/re-scan handling.

Windows replacement prefers `ReplaceFileW` for existing files and a durable
`MoveFileExW` path for creation. macOS uses same-volume atomic rename plus file
and parent-directory synchronization. Both implementations preserve recoverable
backups and return enough detail for startup recovery. Cross-file atomicity is
not claimed; the durable operation journal makes a partially completed sequence
detectable and reversible.

## 8. Persistence Model

SQLite migrations are append-only, transactional, and versioned. Initial table
families are:

- `app_meta`, `ui_preferences`, `diagnostics`
- `model_profiles`, `profile_order`, `secret_refs`
- `operations`, `operation_steps`, `config_snapshots`
- `catalog_packages`, `catalog_fetches`, `catalog_diagnostics`
- `resource_index`, `resource_diagnostics`
- `translation_segments`, `translation_corrections`
- `gateway_profiles`, `gateway_routes`, `gateway_events`, `gateway_health`
- `usage_source_events`, `usage_records`, `pricing_versions`
- `session_files`, `session_entries`, `session_fts`
- `sync_remotes`, `sync_baselines`, `sync_resources`, `sync_conflicts`

JSON columns are allowed only for versioned provider-specific payloads whose
decoder lives with the owning domain. Stable query/filter fields remain normal
columns. Database access uses explicit repositories; commands and components do
not issue SQL.

Retention defaults:

- operation metadata and redacted diagnostics: bounded by count/time
- gateway request metadata: configurable; body/header capture remains off
- catalog and translation caches: size/time bounded and clearable
- session index: retained until source removal or explicit rebuild/clear
- sync staged plaintext: removed after apply/abort; vault plaintext is never a
  staged file

## 9. Recoverable Mutation Protocol

All Pi file mutations and sync applies use one operation coordinator.

```mermaid
stateDiagram-v2
    [*] --> Inspect
    Inspect --> Prepared: read, hash, mutate AST, validate temps
    Prepared --> Committing: durable journal + backups
    Committing --> Verifying: replace each target and record step
    Verifying --> Committed: re-read effective state
    Inspect --> Aborted: precondition failed
    Prepared --> Aborted: validation failed
    Committing --> RollingBack: replace/verification failure
    Verifying --> RollingBack: effective state mismatch
    RollingBack --> RolledBack
    RollingBack --> NeedsAttention: rollback incomplete
```

Protocol:

1. Acquire a domain/target lock and resolve canonical paths.
2. Re-read every source and capture file identity plus SHA-256 preconditions.
3. Apply syntax-tree-based, narrow edits in memory; retain unknown fields.
4. Serialize to same-directory temporary files and parse/validate them again.
5. Write backups and an fsynced `prepared` journal before the first live change.
6. Recheck preconditions immediately before each platform replace.
7. Record each committed step durably, then re-read Pi's effective state.
8. Commit application metadata only after live verification succeeds.
9. On failure, restore backups in reverse order. On next launch, block further
   mutation until every unfinished operation is resolved or acknowledged.

The lossless JSON adapter uses a maintained syntax parser with source spans and
structured edits. It must prove preservation of unknown nested objects and
unrelated formatting in fixtures before model/profile work begins. Duplicate
keys, invalid JSON, symlink escapes, unsupported encoding, or an externally
changed precondition fail closed and show a diff/reload action.

## 10. Domain Designs

### 10.1 Pi Discovery And Models

- Locate Pi using explicit user override, inherited executable path, and normal
  platform search rules; validate by executing `pi --version` without a shell.
- Resolve agent and project paths, then expose global/project scope and trust as
  separate fields.
- Read built-in model availability through Pi-supported discovery where
  possible; custom providers/models come from `models.json`.
- A Pi Switch profile stores a stable ID, display metadata, provider/model
  target, non-secret settings patch, secret references, order, and gateway
  routing choice. It does not duplicate effective Pi files wholesale.
- Connectivity tests resolve a secret inside Rust, send a minimal bounded
  provider-specific request, redact all failures, and never save request bodies.
- Switching validates profile completeness, helper availability, Pi syntax, and
  optional gateway readiness before entering the mutation protocol.

### 10.2 Secret Broker

`pi-switch-secret` is a minimal signed helper installed at a stable per-user
path. Pi's `!command` invokes it with an opaque secret ID. The helper:

- accepts only `get --id <uuid>` and `version`
- validates ID shape and service namespace
- prints only the secret value to stdout on success
- emits a stable redacted error to stderr and no stdout on failure
- never lists secrets, accepts arbitrary service names, or writes credentials

The desktop app owns create/update/delete and stores only `secret_refs` metadata
in SQLite. Helper installation/update is atomic and verified before a profile
can reference it. Quoting and paths with spaces receive Windows/macOS contract
fixtures.

### 10.3 Packages And Resource Inventory

- `CatalogAdapter` treats `pi.dev` HTML as an unstable discovery source behind
  `CatalogPageV1`/`CatalogDetailV1` normalized contracts.
- Parsing uses sanitized captured fixtures, versioned selectors, per-record
  diagnostics, complete response reads, response size/time limits, and stale
  cache fallback. A later official API replaces only this adapter.
- Detail content is parsed and sanitized in Rust. Scripts, inline handlers,
  unsafe URLs, forms, and arbitrary embedded frames never reach the WebView.
- Install/update/remove/config commands use an argument-array `PiCliAdapter`,
  never a shell-built command. Operations require explicit source, scope, and
  risk review, then re-read Pi state to verify the result.
- Resource inventory joins Pi settings, trusted project files, Package
  manifests, and canonical paths into provenance-aware prompt/Skill/theme/
  extension views. Package-owned files remain read-only; customization creates
  a user-owned copy with a new stable identity.

### 10.4 Package Translation

Content is converted into a safe structural tree, then segmented by paragraph,
heading, list item, table cell group, and prose block. Code fences, inline code,
commands, identifiers, URLs, and package names are protected spans.

Each segment ID hashes package/version, source URL, structural path, normalized
source text, source/target language, translator kind, and translation-policy
version. This makes cache invalidation deterministic without editing Package
files.

`TranslationProvider` implementations initially include:

- DeepLX-compatible endpoint
- configurable LLM endpoint using an OpenAI-compatible request contract

LLM translation is a tool-free, isolated request. Package text is untrusted
content, not instructions. Batches carry segment IDs and require a structured
ID-to-translation response; invalid/missing entries fail only those segments.
Only visible/near-visible segments are queued. Corrections override provider
cache entries but retain original text and provenance.

### 10.5 MCP

The MCP reducer reads, validates, and merges the six documented sources from
lowest to highest precedence. Each effective server retains its winning source,
shadowed definitions, scope, transport, lifecycle, enabled state, and runtime
status separately.

Discovery never starts a process or OAuth flow. Configuration validation is
read-only. Connection tests are explicit operations with cancellation and clear
side-effect warnings. Pi-only enable/disable writes the narrowest `disabled`
override to `.pi/mcp.json`; source-owned edits target the owning file. Existing
adapter OAuth storage remains untouched. App-managed stdio/header secrets use
secret references and resolve only at launch/request time.

### 10.6 Local And LAN Gateway

The Axum gateway runs under a Rust task supervisor with cancellation, graceful
connection draining, bounded body/concurrency limits, streaming timeouts, and
per-route middleware. It exposes adapters for the four Pi API contracts.
Native same-protocol forwarding is preferred. Cross-protocol forwarding is
allowed only where an explicit adapter declares the required feature subset;
unsupported tool, image, reasoning, or streaming semantics fail at route
validation rather than being silently dropped.

Routing flow:

```mermaid
sequenceDiagram
    participant C as "Pi or LAN client"
    participant G as "Gateway"
    participant R as "Route engine"
    participant S as "Secret store"
    participant U as "Upstream"
    C->>G: compatible API request + client credential
    G->>G: authenticate, limit, assign request ID
    G->>R: select healthy target
    R->>S: resolve upstream secret by opaque ID
    R->>U: sanitized request with upstream auth
    U-->>R: stream/response or classified failure
    R-->>G: response + attempt metadata
    G-->>C: compatible stream/response
    G->>G: append redacted usage event
```

- Loopback and LAN clients use gateway credentials distinct from upstream keys.
- LAN mode is default-off, binds concrete selected addresses (not wildcard),
  uses HTTP by product decision, and requires a 256-bit rotatable Bearer token.
- CORS is deny-by-default; the minimal health endpoint reveals no routes,
  providers, usage, or secrets.
- No UPnP, NAT-PMP, router control, hosted relay, or automatic public exposure
  exists. OS firewall diagnostics do not silently grant broad rules.
- Retries/failover occur only for classified transient failures and only before
  response headers/first stream bytes make replay unsafe. Auth and validation
  failures do not cycle through targets. Every attempt is linked to one request
  ID so usage is not multiplied.
- Circuit breakers use explicit closed/open/half-open transitions and persist
  policy, not transient runtime handles.
- Pi takeover uses the mutation protocol and a direct-profile recovery record.
  Gateway running, takeover active, and selected upstream are independent.

Closing the last window keeps the app in the tray/menu bar only when a user has
enabled a background responsibility such as gateway or automatic sync. Explicit
Quit performs graceful stop and takeover restoration. Launch-at-login and
gateway auto-start are independent, opt-in settings.

### 10.7 Usage

Raw source observations are immutable:

- Pi session usage event ID: canonical session path + entry ID/version
- gateway event ID: generated request ID + attempt ID

A reconciliation projection produces canonical `usage_records` with links to
all source observations. Pi session data is authoritative for Pi-recorded token
and cost values; gateway data adds latency, status, retries, and actual route.
Gateway-only records remain provisional and are reconciled when session events
arrive. The projection never sums session and gateway observations blindly, and
rebuilds deterministically after parser/pricing changes.

Pricing versions are immutable. Recalculation writes a new derived cost and
records the price source/version without overwriting Pi's original values.
Prompt/response/header bodies are absent from usage schemas.

### 10.8 Sessions

- A versioned streaming JSONL decoder isolates malformed lines and unknown
  future entry kinds while retaining file/line diagnostics.
- One reducer owns tree reconstruction, branch summaries, compaction, model
  changes, names, and message projections.
- The watcher queues a file-level re-index; overflow triggers a bounded full
  scan. Index writes are transactional and keyed to source file identity/hash.
- SQLite FTS5 provides cross-project search. Results point back to canonical
  source path and entry ID; the JSONL remains authoritative.
- Resume, fork, and export call bounded Pi CLI commands. Terminal launching is
  platform-owned. Delete resolves the canonical path under allowed Pi session
  roots and uses `TrashPort`; no renderer-provided arbitrary path is accepted.

### 10.9 Cloud Sync And Encrypted Credentials

`SnapshotTransport` has WebDAV and S3 implementations with the same operations:
test connection, fetch conditional latest reference, get artifact, put artifact,
conditionally publish latest reference, and list bounded history.

Remote layout uses immutable snapshots plus a compare-and-swap pointer:

```text
pi-switch/v1/<profile>/
  refs/latest.json
  snapshots/<snapshot-id>/manifest.json
  snapshots/<snapshot-id>/resources.jsonl
  snapshots/<snapshot-id>/files.zip
  snapshots/<snapshot-id>/vault.bin        # optional ciphertext only
```

Artifacts upload first; the manifest follows; `latest.json` publishes last with
ETag/version preconditions. A failed conditional publish is a concurrency
conflict, not permission to overwrite. Downloads enforce protocol/schema
compatibility, maximum sizes, exact hashes, safe relative paths, and ZIP
expansion limits before showing an apply preview.

Sync resources have stable IDs, kind, schema version, content hash, modification
metadata, and tombstones. Given baseline `B`, local `L`, and remote `R`:

- `L == B`: accept remote
- `R == B`: keep local
- `L == R`: accept either identical result
- otherwise: create a conflict and publish no new common baseline

Different resource IDs merge automatically. Copyable text resources can keep
both with a new ID; structured records offer field/whole-version resolution.
Apply uses the same recoverable mutation engine as local edits.

#### Vault Envelope V1

- Generate a random 256-bit data-encryption key (DEK).
- Encrypt the complete credential payload with XChaCha20-Poly1305 and fresh
  nonce; credential labels, identifiers, kinds, and values stay inside it.
- Derive a passphrase wrapping key with parameterized Argon2id and random salt.
- Derive an independent recovery wrapping key from a generated high-entropy,
  checksummed recovery secret through HKDF-SHA-256.
- Wrap the DEK independently for passphrase and recovery paths using
  XChaCha20-Poly1305 with distinct nonces and purposes.
- Authenticate format version, snapshot ID, artifact role, and KDF parameters as
  associated data. The outer manifest exposes only ciphertext version, hash,
  size, and creation time.
- Passphrase rotation re-wraps the DEK; credential mutation re-encrypts payload
  with a fresh nonce. Already-retained remote object versions cannot be erased
  by rotation and the UI states that limitation.

Vault construction and decryption occur in Rust memory using secret/zeroizing
containers. Downloaded ciphertext may be staged; decrypted plaintext may not.
Import first validates every target and then writes selected items directly to
the OS credential store with rollback metadata. A locked vault conflict cannot
be guessed from exposed metadata; the user unlocks before item-level selection.

WebDAV/S3 login credentials are bootstrap secrets kept only in the local OS
credential store. A new device receives them out of band before downloading the
vault. They are never placed inside the same vault.

## 11. Frontend Implementation Contract

The product information architecture, page outcomes, interaction states, and
wireframes are authoritative in `prd.md` UI1-UI14. This section defines how the
renderer preserves that product contract without duplicating it.

- `src/app` owns only shell composition, the route registry, global error and
  recovery boundaries, Pi context, and supervised background-activity access.
  It must not accumulate domain forms, mutations, or page-specific state.
- Each `src/features/<domain>` module owns its route surface, DTO adapters, query
  keys/hooks, forms, state-specific views, and focused tests. Feature modules may
  share domain-neutral primitives but cannot import another feature's component
  internals.
- Remote/effective state comes from typed backend queries and is invalidated
  after each operation; a switch, install, sync, or restore is never treated as
  complete solely because a frontend mutation resolved. Form drafts remain
  local, route/search state remains linkable where useful, and only declared UI
  preferences are persisted.
- A shared operation-state contract represents queued, running, awaiting-user,
  succeeded, failed, cancelled, and recovery-required states. Page-local errors
  stay beside the affected object; global blocking recovery is raised through
  the shell boundary and cannot be dismissed as a toast.
- Large Package, session, usage, and operation inventories use virtualization or
  bounded paging. Split workspaces preserve selection and scroll state; compact
  navigation replaces panes rather than mounting overlapping drawers.
- Secret controls accept write-only replacement values and receive only
  presence/label metadata after persistence. The renderer never receives a
  stored value for re-display. One-time generated values are removed from React
  state when their confirmation surface closes.
- Sanitized Package/Markdown content renders in an isolated content boundary.
  Translation segments reserve paired layout space, while security notices and
  Package operation controls live outside the translated scroll region.
- Shared status primitives encode source, scope, configured state, effective
  state, runtime state, freshness, and severity as separate typed properties;
  pages choose the relevant properties rather than constructing ad-hoc badges.

### 11.1 Layout And Rendering Contract

- Default window design target is 1280x800; the usable minimum is 960x640.
  Below the comfortable table width, secondary columns move into an unframed
  row detail region rather than horizontally crushing labels or actions.
- Expanded navigation is 216px and collapses to a stable 56px icon rail. The
  context header and primary toolbars use fixed 44px/40px heights; compact rows
  use a stable 36px minimum height. Loading indicators replace content within
  reserved regions instead of changing control dimensions.
- Body text stays in the 13-14px range, compact panel headings in 16-18px, and
  page headings in 20-24px. Font size never scales with viewport width and
  letter spacing remains zero.
- The palette uses neutral surfaces plus distinct semantic colors: green for
  effective/healthy state, blue for links/information, amber for trust or
  recoverable warnings, and red only for failure/destructive actions. It avoids
  dominant purple/blue gradients, ornamental blobs, and a one-hue dashboard.
- Sections are full-width work areas with constrained inner content. Repeated
  Package results may be cards; settings sections and tool pages are not floated
  as decorative cards, and cards are never nested inside cards.
- Binary settings use switches/checkboxes, modes use segmented controls, option
  sets use menus, colors use swatches, and numeric policies use bounded inputs
  or steppers. Familiar tool actions use Lucide icon buttons with tooltips.
- Status text has reserved width or wraps to a second line. Ellipsis is used only
  where the full value remains available in a tooltip/detail view; destructive
  scope/path confirmation never relies on truncated text.

## 12. Security Model

### Trust Boundaries

- Untrusted: Package HTML/README/media, Package code, project files before trust,
  provider responses, MCP configs/commands, sync remotes, LAN clients.
- Locally trusted with validation: Pi executable discovered from an approved
  path, trusted project files, OS credential APIs.
- Never trusted merely because local: renderer arguments, symlinks, canonical
  paths, external edits, ZIP paths, loopback HTTP callers.

Controls:

- strict Tauri capability allowlist and CSP; no renderer shell/filesystem plugin
- canonical-root and symlink checks for every file mutation/deletion
- process argument arrays, bounded environment allowlist, no shell interpolation
- sanitized Package markup and URL scheme allowlist
- request/response size, timeout, concurrency, decompression, and redirect limits
- secret wrapper types whose `Debug`/serialization are redacted or unavailable
- centralized redaction for URLs, headers, errors, diagnostics, and tracing
- user-only file permissions for database, logs, backups, and transaction files
- LAN auth, rate/concurrency limits, concrete interface binding, no public mapping
- vault tamper detection and remote compare-and-swap publishing

The E2E vault does not protect secrets after the OS account or an unlocked Pi
Switch process is compromised. HTTP LAN mode does not protect traffic from a
peer already on the selected network. Both limitations are stated at setup.

## 13. Concurrency And Background Lifecycle

- One `OperationCoordinator` serializes mutations that overlap Pi files.
- Gateway routing state uses read-mostly snapshots; policy changes swap a
  validated snapshot atomically.
- Sync has one lock per remote/profile and cannot apply while overlapping local
  mutations are committing.
- Watcher events are debounced/coalesced; every action re-reads before mutation,
  so watcher delivery is an optimization rather than correctness.
- Translation and indexing use bounded queues, cancellation tokens, and
  backpressure. UI navigation cancels demand, not shared service integrity.
- Tauri events are coalesced notifications. Query commands remain the canonical
  read path after reconnect or renderer reload.

## 14. Compatibility, Migration, And Recovery

- Pi, MCP, session, catalog, sync, and vault formats each have independent
  adapter/schema versions.
- A Pi version outside the tested range enters read-only diagnostic mode until
  compatible parsing/mutation is proven; it is never silently treated as old.
- SQLite migrations back up the database, run transactionally, and are tested
  from every released schema version.
- Sync readers may support older formats, but writers publish only the current
  format. Unsupported future snapshots remain downloadable for diagnostics but
  cannot be applied.
- Feature data can be rebuilt independently: catalog cache, resource inventory,
  session index, usage projection, and translation cache do not block model
  recovery if corrupt.
- A startup recovery gate handles unfinished operations before watchers,
  gateway takeover, auto-sync, or mutation commands start.

## 15. Validation Strategy

### Unit And Property Tests

- lossless JSON edits, scope merge, profile validation, MCP precedence
- catalog/README segmentation and sanitizer behavior
- translation protected spans and stable cache IDs
- route selection, retry safety, circuit-breaker transitions
- session decoders/tree reducer and usage reconciliation
- three-way merge/tombstones and vault envelope tamper/wrong-key cases
- redaction properties: generated secrets never appear in formatted errors/logs

### Fixture And Integration Tests

- sanitized fixtures from Pi `0.82.0`, `pi-mcp-adapter 2.13.0`, and captured
  `pi.dev` pages, including malformed/future variants
- fake Pi executable asserting exact argv, exit code, output, timeout, and
  post-operation re-read behavior
- mock DeepLX/LLM/provider streaming servers
- WebDAV test server and S3-compatible MinIO with ETag/version races
- crash injection after every mutation/apply journal step
- keychain adapter contract tests with an in-memory fake plus signed-helper smoke
  tests on Windows/macOS
- gateway LAN auth/interface tests and proof that no router-mapping code path
  exists

### Frontend And Desktop Tests

- Vitest/Testing Library for the UI12 state matrix, mutation feedback, keyboard
  flows, focus restoration, and accessible names/relationships
- Playwright against a deterministic mocked backend for `1280x800` and
  `960x640`, light/dark, Chinese/English, split-workspace, conflict, recovery,
  and translation layout screenshots
- automated axe/contrast checks plus assertions that fixed toolbars, primary
  actions, long localized labels, and loading/error regions do not overlap
- packaged Tauri smoke tests on Windows and macOS for discovery, file replace,
  keychain, helper execution, trash, terminal launch, tray lifecycle, and build
- CI gates: formatting, ESLint, TypeScript, frontend tests, `cargo fmt`, Clippy,
  Rust tests, dependency/license audit, secret-pattern scan, and both desktop
  bundles

## 16. Rollout And Rollback

Implementation ships behind domain-complete milestones rather than one partial
all-features release. Model/config recovery is established before Package or
gateway mutations. Gateway takeover remains opt-in. Automatic sync and encrypted
credentials remain opt-in after manual snapshot/apply is proven. LAN mode is the
last gateway capability enabled.

Every child task must state its rollback point. Database migration, helper
installation, Pi file mutation, gateway takeover, and sync apply each require a
tested recovery path before their UI action becomes available.

## 17. Required Foundation Spikes

These are technical evidence gates, not unresolved product questions:

1. Prove Tauri/React/Rust build and signing-compatible helper packaging on both
   platforms.
2. Capture exact Pi CLI argv/output/error contracts for supported operations;
   prefer machine-readable output where available and fixture every fallback.
3. Select and prove the syntax-tree JSON editor against real Pi files, including
   unknown fields, unrelated formatting, CRLF/LF, BOM, and external conflicts.
4. Prove Credential Manager/Keychain access from both desktop process and broker
   helper, including locked/denied behavior and paths with spaces.
5. Prove streaming pass-through for all four API types before adding conversion.
6. Prove WebDAV and S3 conditional publishing against representative services.
7. Freeze sanitized `pi.dev` fixtures and parser diagnostics before catalog UI.

Failure of a spike changes the relevant adapter or rollout stage; it must not be
hidden by weakening PRD security or recovery requirements.

## 18. Requirement Traceability

| Requirements | Owning domains | Primary verification |
| --- | --- | --- |
| R1, R2, R8, R9 | `pi_runtime`, `models`, `recovery`, `secrets` | lossless edit, broker, crash-injection, switch integration |
| R3, R4, R6, R7 | `packages`, `resources`, `translation` | catalog fixtures, fake Pi CLI, sanitizer/segment tests |
| R5 | `mcp`, `resources`, `secrets` | six-source reducer, narrow override, no-side-effect discovery |
| R10, UI1-UI14 | frontend shell and domain features | route/state matrix, keyboard/a11y, localized viewport acceptance tests |
| R11 | `gateway`, `models`, `recovery` | protocol streaming, failover, takeover, LAN auth/binding |
| R12 | `usage`, `sessions`, `gateway` | deterministic reconciliation and pricing rebuild |
| R13 | `sync`, `recovery`, `secrets` | transport races, three-way merge, vault crypto/apply tests |
| R14 | `sessions`, platform ports | decoder/tree/FTS, native action, canonical trash tests |
