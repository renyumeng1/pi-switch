# CCSwitch Research

## Baseline

- Reference repository: `https://github.com/farion1231/cc-switch`
- Inspected commit: `878c26f31e012ba32b9772bd080bd4fa9e7d495e`
- Purpose of this research: learn from proven desktop-management workflows and
  implementation boundaries. Pi Switch will not copy CCSwitch branding, its
  multi-client information architecture, or source code.

## Technology And Project Shape

- Desktop shell: Tauri 2 with a Rust backend (`src-tauri/Cargo.toml`).
- Renderer: React 18, TypeScript, and Vite (`package.json`).
- UI and state libraries include Tailwind, Radix UI, Lucide, TanStack Query,
  Zod, and React Hook Form (`package.json`).
- Persistent application data is stored with `rusqlite`; live client files are
  projected from application-owned records (`src-tauri/src/database/` and
  `src-tauri/src/services/provider/`).
- Frontend calls are wrapped in domain API modules before invoking Tauri. For
  example, provider reads and switching are exposed through
  `src/lib/api/providers.ts:51` and `src/lib/api/providers.ts:90`, while
  `src/hooks/useProviderActions.ts:161` coordinates user actions and mutation
  feedback.

## Interaction Patterns Worth Reusing

- The provider list is the operational home view, not a marketing dashboard
  (`src/App.tsx:983`). The current provider is visible in the list and switching
  is an inline, high-frequency action (`src/components/providers/ProviderList.tsx:377`).
- Prompts, Skills, and MCP are focused subviews with their own headers and
  commands (`src/App.tsx:906`, `src/App.tsx:917`, `src/App.tsx:937`). This keeps
  complex editing out of the provider list without hiding the features in
  settings.
- A frontend adapter -> query/mutation hook -> Rust service flow keeps RPC
  details out of components and provides clear cache invalidation points.
- The backend contains format-specific live projection and backfill logic. The
  backfill path deliberately preserves fields edited outside the app before a
  provider switch (`src-tauri/src/services/provider/live.rs:673` and
  `src-tauri/src/services/provider/live.rs:825`).
- Switching is serialized per application when proxy takeover and direct file
  writes could race (`src-tauri/src/services/provider/mod.rs:2526`).

## Patterns Pi Switch Should Not Copy

- `src/App.tsx` is 1,674 lines and owns navigation, lifecycle integration,
  provider orchestration, and many feature states. Pi Switch should use domain
  modules and a small application shell from the start.
- CCSwitch needs a top-level application selector because it serves many CLI
  clients (`src/App.tsx:1398`). A Pi-only product has no such dimension; stable
  left navigation and a compact current-Pi status bar are clearer.
- The generic Windows replacement path removes the destination before renaming
  the temporary file (`src-tauri/src/config.rs:332`). A failure between
  `remove_file` and `rename` can leave no live file. Pi Switch needs an
  OS-specific replace primitive plus a recoverable transaction journal.
- In normal mode, CCSwitch updates its current-provider settings and database
  before writing the live configuration (`src-tauri/src/services/provider/mod.rs:2670`).
  If the live write fails, application state and effective state can diverge.
  Pi Switch must prepare and validate the new file first, then commit the live
  file and application metadata as one recoverable operation.
- Provider `settings_config` is stored as full JSON in SQLite
  (`src-tauri/src/database/schema.rs:27`), and provider examples include API
  keys. Pi Switch must store secret references rather than duplicate plaintext
  credentials into its database, backups, logs, or exports.

## UX Direction Derived From The Reference

- Keep current status and model switching visible without opening a modal.
- Use dense rows with explicit status, scope, and source indicators; reserve
  cards for repeated catalog items or genuinely framed tools.
- Use full-page work areas for Packages, MCP, Prompts, Skills, Recovery, and
  Settings.
- Keep destructive actions in explicit menus or confirmation dialogs and show
  the exact scope affected (global versus current project).
- Treat CCSwitch as evidence for workflows, not as a visual template. Pi's
  package/resource hierarchy and project-trust model must drive the final UI.

