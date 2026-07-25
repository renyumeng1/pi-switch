# Pi MCP Adapter Contract

## Ownership

- MCP is not a Pi core configuration domain in the inspected Pi installation.
  It is supplied by the installed Pi package `pi-mcp-adapter` version `2.13.0`.
- Upstream repository: `https://github.com/nicobailon/pi-mcp-adapter`.
- Pi Switch should manage this adapter's documented configuration and status;
  it should not build a competing MCP runtime. When the adapter is absent, the
  GUI should explain the dependency and offer to install the package through the
  normal Pi Packages flow.

## Config Sources And Precedence

The adapter documents this precedence, from lowest to highest:

1. `~/.config/mcp/mcp.json`
2. `~/.agents/mcp.json`
3. `~/.agents/mcp/mcp.json`
4. `~/.pi/agent/mcp.json`
5. `.mcp.json`
6. `.pi/mcp.json`

Evidence: installed `pi-mcp-adapter/README.md:63`.

- Shared sources are loaded automatically. Pi-owned files are intended for
  Pi-specific overrides and compatibility imports (`README.md:103`).
- Enabling or disabling an inherited server writes only the `disabled` override
  to `.pi/mcp.json`; it does not rewrite the source file or copy credentials
  (`README.md:72`).
- The GUI must retain source provenance, show same-name shadowing/conflicts, and
  write the narrowest Pi-owned override that produces the requested effective
  state.
- Importing host-specific configurations is explicit. Discovery must not
  silently execute commands from those files or mutate the external host's
  config (`README.md:61`).

## Server Capabilities

- Stdio servers use `command`, `args`, optional `env`, and `cwd`.
- Remote servers use `url`; Streamable HTTP has SSE fallback
  (`README.md:175`).
- Lifecycle modes include `lazy`, `eager`, `keep-alive`, and
  `lazy-keep-alive`; lazy is the default (`README.md:190`).
- The adapter supports proxy access to MCP tools and optional `directTools`
  promotion, plus include/exclude filters (`README.md:194`).
- A server can remain visible but disabled. A literal `disabled: true` prevents
  connection, authentication, and tool/resource calls (`README.md:199`).
- Machine-readable status snapshots report connection state and counts without
  starting lazy servers or exposing credentials (`README.md:153`). This is the
  preferred status integration if the adapter exposes it to the desktop app;
  otherwise the GUI should label configuration state separately from runtime
  connection state.

## Credential Boundary

- Adapter OAuth credentials are stored in the operating-system credential store
  and bound to the configured server name and URL (`README.md:137`).
- If a secure store is unavailable, the adapter fails closed instead of falling
  back to plaintext (`README.md:203`).
- Pi Switch must preserve that behavior. It may store a secret reference for
  stdio environment variables or HTTP headers, but must not materialize a saved
  value into shared MCP JSON, logs, diffs, or diagnostics.
- Previews and exports must show placeholders and provenance, not resolved
  values. Clearing a secret must be explicit and must report which server will
  lose access.

## GUI Implications

- Show effective servers in a dense list with source, scope, transport,
  lifecycle, effective enabled state, and runtime status as separate columns.
- Editing a source-owned server should default to opening that source for a
  deliberate edit. Enable/disable and Pi-only options should use Pi override
  files.
- Connection tests are explicit side effects because they may launch commands,
  contact remote services, or start OAuth. Configuration validation remains a
  separate read-only action.
- Tests must cover precedence, same-name conflicts, narrow override writes,
  redaction, disabled behavior, and adapter-missing behavior.

