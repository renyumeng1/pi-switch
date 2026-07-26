# Pi Runtime And Configuration Contracts

## Verified Baseline

- Installed Pi CLI version: `0.82.0`.
- Installed package: `@earendil-works/pi-coding-agent`.
- Declared upstream repository:
  `https://github.com/earendil-works/pi/tree/main/packages/coding-agent`.
- Evidence comes from the installed package documentation and compiled runtime,
  so it describes the Pi version currently available on this machine.

## Settings And Scope

- Global settings live at `~/.pi/agent/settings.json`; project settings live at
  `.pi/settings.json` (`docs/settings.md:3`).
- Project settings override global settings, with nested objects merged
  (`docs/settings.md:298`).
- Project resources are gated by Pi's project-trust decision. Trusting a project
  can allow package installation and extension execution (`docs/settings.md:12`).
- The GUI must always display and preserve the target scope. A global edit and a
  project override are different operations, not two views of one record.
- Pi's settings manager parses and rewrites JSON while retaining unknown object
  fields in memory, but a broad save reformats the file
  (`dist/core/settings-manager.js:184` and `dist/core/settings-manager.js:383`).
  Pi Switch should make narrow document edits, re-read before commit, and never
  rebuild a whole file from only fields understood by the GUI.

## Models And Credentials

- Custom providers and models live in `~/.pi/agent/models.json`
  (`docs/models.md:3`). Built-in providers remain available without duplicating
  them into this file.
- Pi supports `openai-completions`, `openai-responses`,
  `anthropic-messages`, and `google-generative-ai` custom-provider APIs
  (`docs/models.md:121`).
- `apiKey` and custom headers can resolve from a leading `!command`, environment
  variables, or literals (`docs/models.md:147`). Command references are resolved
  at request time (`docs/models.md:172`).
- Pi can also resolve authentication through `/login`, `auth.json`, or the CLI
  (`docs/models.md:138`). The installed runtime's default credential backend is
  file-backed `~/.pi/agent/auth.json` (`dist/core/auth-storage.js:2`).
- Pi Switch should store app-managed secrets in the operating-system credential
  store and put only a `!<pi-switch-secret-broker> ...` reference in Pi config.
  It must not copy existing `auth.json` values into its own database.
- A model profile should resolve to a stable provider/model pair. Applying a
  profile changes Pi's effective defaults only after the referenced custom
  provider, model, and secret reference have validated successfully.
- Pi 0.82 persists default reasoning depth as `defaultThinkingLevel` in scoped
  settings. Valid values are `off`, `minimal`, `low`, `medium`, `high`, `xhigh`,
  and `max`; when absent Pi uses `medium` (`docs/settings.md:26-35`,
  `dist/core/defaults.js:1`). Project settings override the global value, and
  runtime sessions clamp unsupported levels to the active model's capabilities.
- Provider-native names are carried by the model-level `thinkingLevelMap`, whose
  keys remain the seven Pi levels and whose string values are sent to the
  provider (`pi-ai/README.md:1092-1095`). Thus a provider `ultra` value is
  represented by `max: "ultra"`, never by saving `defaultThinkingLevel: "ultra"`.
  The installed 0.82 catalog currently maps `gpt-5.6-sol` `max` to native `max`,
  so an Ultra override must be explicit rather than inferred from the model ID.

## Packages Are The Installation Unit

- A Pi package may bundle extensions, Skills, prompt templates, and themes
  (`docs/packages.md:5`). These resource kinds are not independent package
  managers.
- Authoritative package operations are `pi install`, `pi remove`, `pi list`,
  `pi update`, and `pi config` (`docs/packages.md:18` and
  `docs/packages.md:218`). Pi Switch should execute these operations through a
  bounded CLI adapter, then re-read Pi settings and installed resources to
  establish the result.
- Supported package sources are npm, git/URL, and local paths
  (`docs/packages.md:52`). Global installs and project installs use different
  settings and storage locations (`docs/packages.md:43`).
- Package resources support per-kind and per-path filters. An omitted kind loads
  everything, `[]` loads none, and include/exclude patterns narrow the package
  manifest (`docs/packages.md:190`).
- Package identity and global/project de-duplication are defined by Pi, with the
  project entry taking precedence (`docs/packages.md:222`). The GUI must not
  invent a second identity scheme.
- Third-party packages have full system access. Extensions execute code and
  Skills may direct execution (`docs/packages.md:20`). Installation requires a
  source/risk review step and must never happen merely by opening a detail view.

## Resource Views

- Local resource arrays in settings are `extensions`, `skills`, `prompts`, and
  `themes`; `packages` contributes any of those kinds (`docs/settings.md:230`).
- Prompt templates can come from global files, trusted-project files, packages,
  settings paths, or CLI arguments (`docs/prompt-templates.md:7`).
- Skills can come from Pi-specific directories, shared `.agents/skills`
  directories, trusted-project directories, packages, settings paths, or CLI
  arguments (`docs/skills.md:20`). Pi follows the Agent Skills standard while
  remaining lenient about some violations (`docs/skills.md:5`).
- The GUI therefore needs a provenance-aware resource inventory:
  `package`, `local path`, `global/project scope`, and `effective/overridden`
  state. Package-owned resources should be viewed and filtered, not edited in
  place as if they were user-owned files.
- Editing is appropriate for user-owned prompt and Skill files. Installed
  package contents are replaced by package updates, so edits there must be
  blocked or explicitly forked into a user-owned local resource.

## Integration Consequences

- The local Pi CLI and config files are the source of truth. The application
  database may hold UI preferences, profile metadata, translation cache,
  operation history, and secret identifiers, but not a competing copy of Pi's
  effective package/resource state.
- Package operations should prefer the Pi CLI because it owns source parsing,
  project trust, install locations, dependency installation, pins, and update
  semantics.
- Direct JSON writes are still needed for focused settings/model edits. They
  require precondition hashes, same-directory temporary files, validation,
  backups, OS-specific replacement, and rollback metadata.
- Pi can change independently while the GUI is open. Every mutation must re-read
  the affected source, detect conflicts, and ask the user to reload or review a
  diff instead of silently overwriting external edits.
