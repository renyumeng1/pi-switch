# pi.dev Package Catalog Contract

## Inspection

- Inspected live URL: `https://pi.dev/packages`
- Inspection date: 2026-07-25
- The catalog was checked in a real browser and against downloaded HTML. It is
  server-rendered; package entries are present without client-side API calls.
- No documented stable public package-catalog JSON API was found. The desktop
  app must treat HTML ingestion as a replaceable adapter, not a permanent domain
  contract.

## Catalog Behavior Observed

- The page reported 5,320 entries, 50 entries per page, and 107 pages at the
  time of inspection. These counts are observations, not constants.
- A separate “Recently published” list precedes the main catalog.
- Filtering uses a GET form on `/packages` with these query parameters:
  - `name`: name, description, or author search
  - `type`: empty, `extension`, `skill`, `theme`, or `prompt`
  - `sort`: `downloads`, `recent`, or `name`
  - `page`: one-based page number
- Query parameters are retained when navigating from a filtered list to a
  package detail page.
- A catalog row exposes package name, description, author, monthly downloads,
  publication age, one or more resource types, npm/repository/report links, and
  the command `pi install npm:<package>`.
- The type label can be `package` when no more specific resource type is shown.
  The app must not assume every package has exactly one type.

## Detail Page Behavior Observed

The `pi-mcp-adapter` detail page exposed:

- name and description
- npm, repository, homepage, and report links when available
- exact install command
- package version and publication date
- monthly and weekly downloads
- author, license, unpacked size, dependency counts, and resource types
- expandable Pi manifest JSON
- rendered README and media previews
- a clear warning that Pi packages can execute code and influence agent behavior

Optional fields must remain optional. A missing repository, homepage, media
preview, license, or manifest must not make the whole record unusable.

## Application Boundary

- The catalog is discovery metadata only. Installed state, scope, enabled
  resources, and operation success come from the local Pi CLI and Pi settings.
- Cache normalized catalog records with fetch time, source URL, parser version,
  and original-language fields. A stale cache remains usable when `pi.dev` is
  unavailable and must be visibly marked as stale.
- Parsing failures should be isolated to individual records when possible and
  surfaced as catalog diagnostics. They must not block local model, package, or
  resource management.
- Keep the parser behind a versioned interface and fixture tests based on
  captured, sanitized HTML. A future official API can replace the adapter
  without changing the rest of the application.
- Package metadata and README are appropriate translation-cache targets. Never
  write translations into installed executable package files.

