## ADDED Requirements

### Requirement: Configured stdio MCP servers add tools

The system SHALL start each configured stdio MCP server the first time a turn needs its tools, SHALL list the server's tools with `tools/list`, SHALL offer each tool to the model under the wire name `<server>__<tool>`, shown to the user as `<server>.<tool>`, SHALL cap a server at 50 tools and report any tools dropped beyond the cap, and SHALL stop every started stdio server when the session ends.

#### Scenario: Tool offered

- **WHEN** a stdio server named `db` exposes a tool named `query`
- **THEN** the model can call `db__query`, and the user sees the call as `db.query`

#### Scenario: Cap

- **WHEN** a server lists 60 tools
- **THEN** the first 50 are offered and the other 10 are reported as dropped

#### Scenario: Stop at session end

- **WHEN** the session ends
- **THEN** every started stdio server process is stopped

### Requirement: Configured remote MCP servers add tools

The system SHALL call each configured `http` MCP server with JSON-RPC POST requests to its `url`, SHALL offer its tools under the wire name `<server>__<tool>`, SHALL echo the `Mcp-Session-Id` returned by `initialize` on every later request, and SHALL send a best-effort `DELETE` for that session when the session ends.

#### Scenario: Remote tool offered

- **WHEN** an `http` server named `tracker` exposes a tool named `search`
- **THEN** the model can call `tracker__search`, and the user sees `tracker.search`

#### Scenario: Session id echoed

- **WHEN** the `initialize` response carries `Mcp-Session-Id`
- **THEN** each later request to that server sends the same header

#### Scenario: Session end

- **WHEN** the session ends with an open remote session
- **THEN** imp sends a `DELETE` to the server's URL with its session id, and a failed delete is not reported as an error

### Requirement: Remote responses are read by request id

The system SHALL accept a remote response either as a JSON body or as a `text/event-stream` body, and SHALL return the event whose JSON-RPC `id` matches the request it sent, ignoring other events.

#### Scenario: Server-sent event reply

- **WHEN** a server replies with an event stream carrying a notification and then the reply with the matching id
- **THEN** the matching reply is used and the notification is ignored

### Requirement: Remote servers must use HTTPS

The system SHALL refuse an `http` server whose URL is not `https`, unless the host is `localhost`, `127.0.0.1`, or `::1`, and SHALL not follow redirects, so a credential header is never sent to a second host.

#### Scenario: Plain http refused

- **WHEN** the config sets `url = "http://tracker.example"`
- **THEN** the server is not started and the transcript names it with the reason

#### Scenario: Loopback allowed

- **WHEN** the config sets `url = "http://localhost:8080"`
- **THEN** the server is started

### Requirement: Remote credentials come from the environment

The system SHALL read each header value named in a server's `headers` map from the environment variable the map names, SHALL never write a header value to the config file or the transcript, and SHALL name only the variable in any error.

#### Scenario: Token from environment

- **WHEN** the config maps `Authorization` to the variable `TRACKER_TOKEN`, and that variable is set
- **THEN** each request carries that value in `Authorization`, and the config file holds only the variable name

#### Scenario: Missing variable

- **WHEN** the mapped variable is not set
- **THEN** the server is not started and the error names `TRACKER_TOKEN` and not any value

### Requirement: MCP calls ask first

The system SHALL decide every MCP tool call with the permission gate, SHALL ask the user by default even in `yolo` mode, SHALL allow a call without asking only when the server's config sets `allow`, and SHALL refuse a call when the config sets `deny`.

#### Scenario: Default ask

- **WHEN** the model calls `db.query` and the server has no permission setting
- **THEN** the user is asked before the call runs

#### Scenario: Yolo still asks

- **WHEN** the session is in `yolo` mode and the model calls `db.query`
- **THEN** the user is asked before the call runs

#### Scenario: Denied server

- **WHEN** the server's config sets `deny`
- **THEN** the call is refused with a reason and the model is told the tool is unavailable

### Requirement: A silent server does not stall a turn

The system SHALL stop a server, stdio or remote, that does not answer `initialize` or `tools/list` within 30 seconds, or does not answer `tools/call` within 5 minutes. It SHALL remove that server's tools for the rest of the turn and SHALL write one transcript line naming the server.

#### Scenario: Timeout

- **WHEN** a server does not answer `tools/list` within 30 seconds
- **THEN** the server is stopped, its tools are absent for the turn, and one line names `db`

#### Scenario: Call timeout

- **WHEN** a server does not answer a `tools/call` within 5 minutes
- **THEN** the server is stopped, its tools are absent for the turn, and one line names `db`

#### Scenario: Slow call

- **WHEN** a server answers a `tools/call` after 2 minutes, before the 5-minute limit
- **THEN** the call completes and the server is not stopped

### Requirement: Server and wire names are safe

The system SHALL refuse a server name that contains `__` or begins or ends with `_`, with an error that names the server. It SHALL map each wire name `<server>__<tool>` back to its server and tool, and SHALL refuse a call to any wire name it does not offer.

#### Scenario: Double underscore refused

- **WHEN** the config names a server `my__db`
- **THEN** the config is rejected and the error names `my__db`

#### Scenario: Unknown wire name refused

- **WHEN** the model calls `db__drop_all`, and no running server offers that tool
- **THEN** the call is refused with a reason and no server receives it

### Requirement: Stdout noise is not protocol

The system SHALL read only complete JSON-RPC lines from a stdio server's stdout and SHALL log any other line without treating it as a reply.

#### Scenario: Stray line

- **WHEN** a stdio server prints a plain text line between two replies
- **THEN** the plain line is logged and the next JSON reply is matched to its request
