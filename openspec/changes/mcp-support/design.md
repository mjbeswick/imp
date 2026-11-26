# Design

## Context

- The agent builds its tool list from `schema()` in `src/agent.rs` (around line 254) and dispatches calls in
  `dispatch_inner` (around line 1312), which parses `call.arguments` as JSON before the call runs.
- Permissions are decided in `src/perm.rs` with `Decision::Allow`, `Ask`, or `Deny(reason)`.
- Named providers are a list in `Config` (`src/config.rs` around line 144), loaded from the config file. MCP servers
  follow the same pattern.
- `src/http.rs` is a libcurl FFI wrapper that sends one POST and streams the body into a callback. It already sets
  timeouts, user agent, and protocol limits, so remote MCP uses it rather than a new HTTP stack.
- `serde_json` is the only crate dependency, so the JSON-RPC client is written in-house.

## Decisions

1. **Config.** A list `mcp` in the config file. Each entry has `name` and `transport`.
   - `transport = "stdio"` (default): `command`, `args`, and an optional `env` map.
   - `transport = "http"`: `url`, and an optional `headers` map from header name to the name of an environment
     variable. Judgement call: a header value is read from the environment at call time and never stored in config.
     Cost if wrong: a server that needs a secret must have it exported in the shell that starts imp.
2. **Lifecycle.** A server starts the first time a turn needs its tools. A stdio server stops when the session ends.
   Judgement call: lazy start, so an unused server costs nothing. Cost if wrong: the first call pays the start time.
3. **Protocol.** JSON-RPC 2.0, one request at a time per server, with `initialize`, the `notifications/initialized`
   notification, `tools/list`, and `tools/call`. A server that does not answer `initialize` or `tools/list` within 30
   seconds, or `tools/call` within 5 minutes, is stopped and its tools are removed for that turn. See Decision 10.
4. **Remote transport.** Each message is an HTTP POST with `Content-Type: application/json` and
   `Accept: application/json, text/event-stream`.
   - The response is either a JSON body or an SSE stream. For an SSE stream, imp reads `data:` lines and returns the
     event whose JSON-RPC `id` matches the request.
   - The `Mcp-Session-Id` header from the `initialize` response is echoed on every later request.
   - At session end imp sends a `DELETE` to the same URL with that session id. This is best effort and its failure is
     not an error.
   - Judgement call: the GET stream for server-initiated messages is not opened. Cost if wrong: a server that only
     pushes messages on that stream cannot notify imp of changed tools.
5. **Remote safety.** `https` is required. Plain `http` is refused unless the host is `localhost`, `127.0.0.1`, or
   `::1`. Redirects are not followed, so a credential header is never sent to a second host.
6. **Naming.** Each tool has a wire name `<server>__<tool>` (Decision 9), so two servers cannot clash with each other
   or with built-ins. The user sees the same tool as `<server>.<tool>`.
7. **Permissions.** Each MCP call goes through `perm.rs` as `Ask` by default, as `bash` does. A server can be set to
   `allow` in its config, and `deny` blocks it. Judgement call: `Ask` by default, even in `yolo`, because a server is
   code or a service the user did not write in this repo. Cost if wrong: `yolo` users confirm each MCP call.
8. **Output.** A tool result is returned as text, capped at the same size as `bash` output. Images are not returned.
9. **Wire name.** Providers reject dots in function names, so the name sent to the model is `<server>__<tool>`. The
   UI, the permission prompt, and the transcript show `<server>.<tool>`. A call maps the wire name back to its
   server and tool through the list imp offered; a name it did not offer is refused. A server name must not contain
   `__`, and must not begin or end with `_`, so the first `__` in a wire name always marks the end of the server name.
   The server name is rejected in config with an error that names it. Judgement call: the rule against a leading or
   trailing `_` goes beyond the `__` rule the user asked for, so the split is unambiguous. Cost if wrong: a server
   named with an edge underscore is rejected and must be renamed.
   This resolves the earlier risk that a dotted name is rejected by the provider.
10. **Timeouts.** `initialize` and `tools/list` are answered within 30 seconds, or the server is stopped. `tools/call`
    gets 5 minutes, because a tool may legitimately run for minutes. Both limits apply to stdio and remote servers.
    Judgement call: a single 30-second limit for every request would stop a slow but working tool. Cost if wrong: a
    tool that runs longer than 5 minutes is stopped and its tools are off for the turn.

## Risks

- Resolved: a provider rejecting dotted function names. The wire name is `<server>__<tool>` (Decision 9). The
  dotted form is shown only to the user.
- Risk: a stdio server that writes to stdout outside the protocol breaks the stream. The client reads only complete
  JSON lines and logs anything else.
- Risk: a server with many tools widens the model's tool list. The list is capped at 50 tools per server, with the
  rest dropped and reported.
- Risk: a server can run arbitrary code or receive data the model sends it. The permission default is `Ask`, and the
  design does not sandbox a stdio server.
- Risk: `src/http.rs` sends one POST and does not expose response headers to the caller. Reading `Mcp-Session-Id`
  needs a header callback, which the wrapper must gain. Cost if wrong: remote servers that require a session id fail
  at their second request.
- Risk: a credential read from the environment may be echoed in an error message. Error text names the variable,
  never its value.

## Expected bytes

The change adds a JSON-RPC client, two transports, a config section, and a dispatch branch. The size change is
measured with `./scripts/size.sh` after implementation. No fixed figure is claimed.
