# Tasks

## 1. Tests first

- [x] 1.1 Test: a configured stdio server's tool is offered as `<server>.<tool>`, and a server listing 60 tools offers 50 and reports 10 dropped. Confirm it fails before the change.
- [x] 1.2 Test: an MCP call asks by default, asks in `yolo`, runs without asking when the config sets `allow`, and is refused with a reason when it sets `deny`. Confirm it fails before the change.
- [x] 1.3 Test: a server silent for 30 seconds is stopped and its tools are absent for the turn, with one transcript line naming it. Confirm it fails before the change.
- [x] 1.4 Test: a plain text line on a stdio server's stdout is logged and does not break the next JSON reply. Confirm it fails before the change.
- [x] 1.5 Test: a remote server's tool is offered as `<server>.<tool>`, and the `Mcp-Session-Id` from `initialize` is echoed on later requests. Confirm it fails before the change.
- [x] 1.6 Test: a remote reply as an event stream returns the event matching the request id and ignores a notification. Confirm it fails before the change.
- [x] 1.7 Test: a plain `http` URL that is not loopback is refused, a loopback one is accepted, and a redirect is not followed. Confirm it fails before the change.
- [x] 1.8 Test: a header value comes from its environment variable, the config file never holds it, and a missing variable is named without its value. Confirm it fails before the change.
- [x] 1.9 Test: a server name with `__` (or an edge `_`) is rejected by config and the error names it; the wire name `db__query` maps to server `db` and tool `query`, and is shown as `db.query`; a call to an unknown wire name is refused. Confirm it fails before the change.
- [x] 1.10 Test: a `tools/call` answered after 2 minutes is not stopped, a silent `tools/list` is stopped at its 30-second limit, and a silent `tools/call` is stopped at 5 minutes with its tools absent for the turn. Limits are injected in tests; the 5-minute value is checked against its constant. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Add the `mcp` config section, its `transport` field, and its loader (`src/config.rs`).
- [x] 2.2 Write the JSON-RPC client over stdio with the handshake, `tools/list`, and `tools/call` (new module).
- [x] 2.3 Add the remote transport over `src/http.rs`: POST, the event-stream reader, the session id header, and the best-effort `DELETE`. Extend the wrapper with a response header callback.
- [x] 2.4 Enforce the HTTPS and loopback rule, no redirects, and the environment-only credentials.
- [x] 2.5 Offer MCP tools in `schema()` and dispatch `<server>.<tool>` calls through the permission gate (`src/agent.rs`, `src/perm.rs`).
- [x] 2.6 Stop stdio servers at session end and on timeout, and end remote sessions.
- [x] 2.7 Use `<server>__<tool>` as the wire name and `<server>.<tool>` for display, reject server names with `__` or an edge `_` in config, map wire names back to their server and tool and refuse unknown ones, and give `tools/call` a 5-minute limit while `initialize` and `tools/list` keep 30 seconds (`src/mcp.rs`, `src/agent.rs`, `src/config.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update tool-set tests that assumed a fixed list of tools.
- [x] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Run a real stdio MCP server and a real remote MCP server in a real terminal, and record the results in design.md.
