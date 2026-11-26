# MCP server support: stdio and remote

## Why

imp's tools are fixed. A user who wants the agent to reach a database, an issue tracker, or a team service has to
wrap it in a shell command. Model Context Protocol (MCP) is the common way to expose such tools. Servers run in two
ways: as a local child process over stdio, or as a remote service over HTTPS. Both are needed: a local database
client runs over stdio, while a team's hosted tracker is only reachable as a remote server.

## What Changes

- A new config section lists MCP servers by name. Each entry has a `transport`: `stdio` (the default) with a
  `command`, `args`, and optional `env`, or `http` with a `url` and optional `headers`.
- A `stdio` server is started as a child process when a session needs its tools.
- An `http` server is called over HTTPS with JSON-RPC POST requests. Plain `http` is refused except for a loopback
  address. Header values that carry credentials are read from named environment variables, never written to config.
- Both transports run the MCP `initialize` handshake, then list the server's tools with `tools/list`.
- Each MCP tool is offered to the model alongside the built-in tools, named `<server>.<tool>`.
- Every MCP tool call asks the user first, through the same permission gate as `bash`. The gate can allow, ask, or
  deny per server. Approval never widens with a session's mode.
- Stdio servers stop when the session ends. Remote sessions end with a best-effort session delete.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tools`: new requirements for MCP tools over stdio and over remote HTTPS. The existing "tool set is small"
  requirement is updated to say that configured MCP servers add tools.

## Out of Scope

- The legacy HTTP+SSE transport. Only Streamable HTTP is in scope.
- OAuth sign-in flows. A remote server authenticates with a header value read from the environment.
- Server-initiated messages on an open GET stream. imp only sends POST requests.
- MCP resources and prompts. Only tools are in scope.
- Automatic discovery of servers. Servers come only from config.

## Impact

- Code: the config loader (`src/config.rs`), a new MCP client module with a stdio and an HTTP transport, the tool
  schema in `src/agent.rs` (around line 254), and the dispatch in `dispatch_inner` (around line 1312).
- HTTP: the existing libcurl wrapper in `src/http.rs`, which today sends one streamed POST. Remote MCP reuses it.
- Permissions: `src/perm.rs` decides each MCP call with its existing Allow, Ask, and Deny values.
- Specs: `openspec/specs/tools/spec.md` through a delta in this change.
