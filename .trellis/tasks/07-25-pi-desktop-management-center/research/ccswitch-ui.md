# CCSwitch UI And Interaction Research

## Baseline

- Reference repository: `https://github.com/farion1231/cc-switch`
- Inspected commit: `878c26f31e012ba32b9772bd080bd4fa9e7d495e`
- Local evidence checkout during planning:
  `C:/Users/renyumeng/AppData/Local/Temp/pi-switch-cc-ui-reference-878c26f`
- The goal is to reuse proven desktop-management interaction patterns. Pi Switch
  does not copy CCSwitch branding, its multi-client information architecture, or
  its page composition pixel for pixel.

## Visible Product Structure

- `assets/screenshots/main-zh.png` shows the provider list as the operational
  home: the current provider is immediately visible and switching is a primary
  list action rather than a settings workflow.
- `assets/screenshots/add-zh.png` shows a focused provider form with basic and
  advanced fields separated from the high-frequency list.
- `src/App.tsx:894` routes Prompt, Skill, MCP, and session management into
  focused work pages instead of nesting them inside provider settings.
- `src/App.tsx:1398` implements a Claude/Codex/Gemini application switcher. That
  is necessary for CCSwitch but would add a false top-level dimension to a
  Pi-only product.
- `src/components/providers/ProviderList.tsx:377` keeps current state and inline
  provider actions together, reducing the distance between comparison and
  switching.
- `src/components/sessions/SessionManagerPage.tsx:796` uses a stable list/detail
  session workspace, which fits repeated search-and-read workflows.
- `src/components/usage/UsageDashboard.tsx:388` separates request, provider, and
  model analysis rather than forcing all usage data into one dashboard surface.
- `src/components/settings/SettingsPage.tsx:216` uses settings tabs for secondary
  configuration. Pi Switch should keep recovery and advanced operational domains
  discoverable as first-class destinations instead of burying them here.
- `src/index.css:6` defines semantic light/dark tokens and an 8px radius. The
  reusable idea is a restrained token system, not the exact palette.

## Patterns To Reuse

- Make effective current state visible before asking the user to edit anything.
- Keep high-frequency switch, enable, and test actions beside the item they
  affect, with progress and final state shown in the same region.
- Give Prompts, Skills, MCP, Usage, and Sessions focused workspaces with
  contextual page actions.
- Use stable list/detail layouts for large inventories and reading workflows.
- Separate configured, effective, and runtime state instead of compressing them
  into one ambiguous enabled badge.
- Preserve explicit feedback for long-running and fallible desktop operations.

## Patterns Not To Copy

- Do not expose a multi-client selector or product concepts unrelated to Pi.
- Do not make oversized provider cards the default representation for dense
  model, resource, route, or conflict inventories.
- Do not rely on an icon-only rail as the sole information architecture; the
  expanded shell must name destinations, and collapsed icons require tooltips.
- Do not hide Gateway, Usage, Sessions, Sync, or Recovery inside a generic
  Settings page. They are operational workflows with their own status and
  failure handling.
- Do not reproduce a monolithic application component that owns routing,
  lifecycle, and every feature state.

## Pi Switch UI Consequences

- Use persistent Pi-only navigation and a compact context header that shows the
  detected Pi, current project/trust scope, and effective model.
- Use compact rows/tables for models, installed Packages, resources, MCP
  servers, routes, requests, and conflicts. Reserve cards for repeated catalog
  results where visual metadata benefits from them.
- Keep Overview operational: current model quick switch, blocking diagnostics,
  updates, gateway/sync state, and recent recoverable operations.
- Use a stable Package list/detail workspace. Translation mode belongs in the
  content toolbar and must not displace install scope, risk, or status controls.
- Use a stable session list/reader layout and give Usage separate requests,
  provider/model, trend, and pricing views.
- Treat first-run, missing Pi, untrusted project, offline catalog, external file
  edit, interrupted transaction, keychain denial, sync conflict, and partial
  translation as designed product states rather than generic error toasts.

