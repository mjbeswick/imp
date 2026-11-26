//! MCP servers: the config section, the URL and credential rules, a JSON-RPC
//! client over stdio and over remote Streamable HTTP, and the hub that offers
//! the servers' tools to the model as `<server>.<tool>`.

/// How a server is reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Transport {
    /// A local child process, spoken to over its stdin and stdout.
    #[default]
    Stdio,
    /// A remote service, reached with JSON-RPC POST requests.
    Http,
}

/// What the permission gate does with a call to one of the server's tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Permission {
    #[default]
    Ask,
    Allow,
    Deny,
}

/// One `mcp.<name>.*` entry. Fields a transport does not use stay empty.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Server {
    pub name: String,
    pub transport: Transport,
    pub command: String,
    pub args: Vec<String>,
    /// Environment for the child process, as literal `NAME = value` pairs.
    pub env: Vec<(String, String)>,
    pub url: String,
    /// Header name and the environment variable that holds its value. The
    /// value itself is never stored.
    pub headers: Vec<(String, String)>,
    pub permission: Permission,
}

/// Apply one `mcp.<rest>` line. `rest` is `<name>.<field>`, where the field may
/// be `env.<VAR>` or `header.<Name>`. The server is created on first mention.
pub fn set_field(servers: &mut Vec<Server>, rest: &str, value: &str) -> Result<(), String> {
    let (name, field) = rest
        .split_once('.')
        .ok_or_else(|| format!("mcp needs a server name and a field, such as `mcp.db.command = uvx`, got mcp.{rest}"))?;
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(format!("mcp server names use letters, digits, - and _, got {name:?}"));
    }
    // Wire names are `<server>__<tool>`, so the server name must not blur where the server ends.
    if name.contains("__") || name.starts_with('_') || name.ends_with('_') {
        return Err(format!(
            "mcp server {name:?} is not allowed: its name must not contain \"__\" or begin or end with \"_\""
        ));
    }
    let index = match servers.iter().position(|s| s.name == name) {
        Some(i) => i,
        None => {
            servers.push(Server { name: name.to_string(), ..Server::default() });
            servers.len() - 1
        }
    };
    let server = &mut servers[index];
    let value = value.trim();
    if let Some(var) = field.strip_prefix("env.") {
        server.env.retain(|(k, _)| k != var);
        server.env.push((var.to_string(), value.to_string()));
        return Ok(());
    }
    if let Some(header) = field.strip_prefix("header.") {
        server.headers.retain(|(k, _)| !k.eq_ignore_ascii_case(header));
        server.headers.push((header.to_string(), value.to_string()));
        return Ok(());
    }
    match field {
        "transport" => {
            server.transport = match value {
                "stdio" => Transport::Stdio,
                "http" => Transport::Http,
                other => return Err(format!("mcp.{name}.transport is stdio or http, got {other:?}")),
            }
        }
        "command" => server.command = value.to_string(),
        "args" => server.args = value.split_whitespace().map(str::to_string).collect(),
        "url" => server.url = value.to_string(),
        "permission" => {
            server.permission = match value {
                "ask" => Permission::Ask,
                "allow" => Permission::Allow,
                "deny" => Permission::Deny,
                other => return Err(format!("mcp.{name}.permission is ask, allow or deny, got {other:?}")),
            }
        }
        other => return Err(format!("unknown mcp field {other:?} for server {name}")),
    }
    Ok(())
}

/// The URL rule for a remote server: `https` always; plain `http` only to a
/// loopback host, so a credential is never sent in the clear to another machine.
pub fn check_url(url: &str) -> Result<(), String> {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("https://") {
        return Ok(());
    }
    let Some(rest) = lower.strip_prefix("http://") else {
        // The URL itself is not echoed: it may carry a token in its query.
        return Err("an mcp url must start with https:// (http:// is for localhost only)".into());
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = match authority.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(""),
        None => authority.split(':').next().unwrap_or(""),
    };
    if matches!(host, "localhost" | "127.0.0.1" | "::1") {
        Ok(())
    } else {
        Err(format!("plain http is refused for {host}; use https, or localhost for a local server"))
    }
}

/// Turn `(header, variable)` pairs into `(header, value)` by reading each
/// variable through `lookup`. A missing or blank variable is named, never valued.
pub fn resolve_headers(
    headers: &[(String, String)],
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<(String, String)>, String> {
    headers
        .iter()
        .map(|(name, var)| {
            lookup(var)
                .filter(|v| !v.trim().is_empty())
                .map(|v| (name.clone(), v))
                .ok_or_else(|| format!("header {name} needs the environment variable {var}, which is not set"))
        })
        .collect()
}

use crate::http;
use serde_json::{json, Value};
use std::cell::Cell;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The MCP protocol revision imp speaks.
pub const PROTOCOL: &str = "2025-06-18";
/// How long a server may take to answer one request.
pub const REPLY_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a `tools/call` may stay silent: a tool may legitimately run for minutes.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(300);
/// Tools offered per server. The rest are dropped and reported.
pub const TOOL_CAP: usize = 50;
/// Pages of `tools/list` read from one server.
const PAGE_LIMIT: usize = 10;
/// Most reply bytes kept from one remote response.
const REPLY_CAP: usize = 4 << 20;
/// Characters of a stray line shown in the transcript.
const LOG_CLIP: usize = 120;

/// Reads a named environment variable. Injected so tests never touch the real environment.
pub type Lookup = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// One way of talking to a server. `exchange` sends a message. With `reply`
/// set it waits for the response whose JSON-RPC id matches the request.
pub trait Link: Send {
    fn exchange(&mut self, msg: &Value, reply: bool, timeout: Duration) -> Result<Option<Value>, String>;

    /// Lines the link set aside because they were not protocol.
    fn take_notes(&mut self) -> Vec<String> {
        Vec::new()
    }
}

/// A tool a server listed, before it gets its `<server>.` prefix.
pub struct RemoteTool {
    pub name: String,
    pub description: String,
    pub schema: Value,
}

/// A JSON-RPC session with one server, one request at a time.
pub struct Client {
    link: Box<dyn Link>,
    next_id: u64,
    /// How long `initialize` and `tools/list` may stay silent.
    reply_timeout: Duration,
    /// How long `tools/call` may stay silent.
    call_timeout: Duration,
    /// Notes the link set aside, not yet shown.
    pub notes: Vec<String>,
}

impl Client {
    /// Run the `initialize` handshake and send `notifications/initialized`.
    /// `timeout` is the silence limit for `initialize` and the listing; calls get `CALL_TIMEOUT`.
    pub fn connect(link: Box<dyn Link>, timeout: Duration) -> Result<Client, String> {
        let mut client = Client { link, next_id: 1, reply_timeout: timeout, call_timeout: CALL_TIMEOUT, notes: Vec::new() };
        client.request(
            "initialize",
            json!({
                "protocolVersion": PROTOCOL,
                "capabilities": {},
                "clientInfo": {"name": "imp", "version": env!("CARGO_PKG_VERSION")},
            }),
            timeout,
        )??;
        client.notify("notifications/initialized")?;
        Ok(client)
    }

    /// Every tool the server lists, across its pages.
    pub fn list_tools(&mut self) -> Result<Vec<RemoteTool>, String> {
        let mut out = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..PAGE_LIMIT {
            let params = match &cursor {
                Some(c) => json!({"cursor": c}),
                None => json!({}),
            };
            let limit = self.reply_timeout;
            let result = self.request("tools/list", params, limit)??;
            for tool in result["tools"].as_array().into_iter().flatten() {
                let Some(name) = tool["name"].as_str() else { continue };
                out.push(RemoteTool {
                    name: name.to_string(),
                    description: tool["description"].as_str().unwrap_or("").to_string(),
                    schema: tool.get("inputSchema").cloned().unwrap_or_else(|| json!({"type": "object"})),
                });
            }
            match result["nextCursor"].as_str() {
                Some(next) if !next.is_empty() => cursor = Some(next.to_string()),
                _ => return Ok(out),
            }
        }
        Ok(out)
    }

    /// Call one tool. The flag is false when the server reports a failed call.
    /// Only a link failure is an `Err`.
    pub fn call_tool(&mut self, name: &str, args: &Value) -> Result<(bool, String), String> {
        let limit = self.call_timeout;
        let result = match self.request("tools/call", json!({"name": name, "arguments": args}), limit)? {
            Ok(value) => value,
            Err(message) => return Ok((false, message)),
        };
        let mut text = Vec::new();
        for item in result["content"].as_array().into_iter().flatten() {
            match item["type"].as_str() {
                Some("text") => text.push(item["text"].as_str().unwrap_or("").to_string()),
                // Images and other binary content are not returned to the model.
                other => text.push(format!("[{} content not shown]", other.unwrap_or("unknown"))),
            }
        }
        Ok((!result["isError"].as_bool().unwrap_or(false), text.join("\n")))
    }

    /// Outer error: the link failed. Inner error: the server answered with a JSON-RPC error.
    fn request(&mut self, method: &str, params: Value, timeout: Duration) -> Result<Result<Value, String>, String> {
        let id = self.next_id;
        self.next_id += 1;
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let reply = self.link.exchange(&msg, true, timeout);
        self.notes.extend(self.link.take_notes());
        let reply = reply?.ok_or_else(|| format!("{method}: no reply"))?;
        if let Some(error) = reply.get("error") {
            let message = error["message"].as_str().unwrap_or("error");
            return Ok(Err(format!("{method} failed: {message}")));
        }
        Ok(Ok(reply.get("result").cloned().unwrap_or(Value::Null)))
    }

    /// Give `tools/call` its own silence limit. Tests use this to keep the wait short.
    #[cfg(test)]
    pub fn with_call_timeout(mut self, timeout: Duration) -> Client {
        self.call_timeout = timeout;
        self
    }

    fn notify(&mut self, method: &str) -> Result<(), String> {
        let msg = json!({"jsonrpc": "2.0", "method": method});
        let result = self.link.exchange(&msg, false, self.reply_timeout);
        self.notes.extend(self.link.take_notes());
        result.map(|_| ())
    }
}

/// A JSON-RPC reply to `id`: an object carrying a result or an error.
fn is_reply(value: &Value, id: &Value) -> bool {
    value.is_object() && value.get("id") == Some(id) && (value.get("result").is_some() || value.get("error").is_some())
}

fn clip(text: &str) -> String {
    text.chars().take(LOG_CLIP).collect()
}

/// A server on a child process, spoken to over its stdin and stdout.
pub struct StdioLink {
    child: Option<Child>,
    writer: Box<dyn Write + Send>,
    lines: Receiver<String>,
    notes: Vec<String>,
}

impl StdioLink {
    /// Start the server. Its environment is the config's `env` on top of imp's own.
    pub fn spawn(server: &Server) -> Result<StdioLink, String> {
        let mut child = Command::new(&server.command)
            .args(&server.args)
            .envs(server.env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("could not start `{}`: {e}", server.command))?;
        let writer = child.stdin.take().ok_or("the server has no stdin")?;
        let stdout = child.stdout.take().ok_or("the server has no stdout")?;
        let (tx, lines) = mpsc::channel();
        // One thread reads complete lines; the client waits on the channel with a deadline.
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(StdioLink { child: Some(child), writer: Box::new(writer), lines, notes: Vec::new() })
    }

    /// A link over an in-memory writer and line source, for tests.
    #[cfg(test)]
    fn from_parts(writer: Box<dyn Write + Send>, lines: Receiver<String>) -> StdioLink {
        StdioLink { child: None, writer, lines, notes: Vec::new() }
    }
}

impl Link for StdioLink {
    fn exchange(&mut self, msg: &Value, reply: bool, timeout: Duration) -> Result<Option<Value>, String> {
        let mut line = serde_json::to_string(msg).map_err(|e| e.to_string())?;
        line.push('\n');
        self.writer
            .write_all(line.as_bytes())
            .and_then(|()| self.writer.flush())
            .map_err(|e| format!("could not write to the server: {e}"))?;
        if !reply {
            return Ok(None);
        }
        let id = msg.get("id").cloned().unwrap_or(Value::Null);
        let deadline = Instant::now() + timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(text) => match serde_json::from_str::<Value>(&text) {
                    Ok(value) if is_reply(&value, &id) => return Ok(Some(value)),
                    // A notification, a request from the server, or another id: not this reply.
                    Ok(value) if value.is_object() => {}
                    _ => self.notes.push(format!("logged a line that is not protocol: {}", clip(&text))),
                },
                Err(RecvTimeoutError::Timeout) => return Err(format!("no answer within {timeout:?}")),
                Err(RecvTimeoutError::Disconnected) => return Err("the server closed its output".into()),
            }
        }
    }

    fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notes)
    }
}

impl Drop for StdioLink {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// The value of a header line, when its name matches case-insensitively.
fn header_value<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let (key, value) = line.split_once(':')?;
    key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
}

/// The reply to `id` in a `text/event-stream` body. Other events are ignored.
fn reply_in_events(text: &str, id: &Value) -> Option<Value> {
    for event in text.replace("\r\n", "\n").split("\n\n") {
        let data: Vec<&str> = event
            .lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .map(|d| d.strip_prefix(' ').unwrap_or(d))
            .collect();
        if data.is_empty() {
            continue;
        }
        if let Ok(value) = serde_json::from_str::<Value>(&data.join("\n")) {
            if is_reply(&value, id) {
                return Some(value);
            }
        }
    }
    None
}

/// The reply to `id` in a JSON body, which may be a single message or a batch.
fn reply_in_json(text: &str, id: &Value) -> Option<Value> {
    match serde_json::from_str::<Value>(text).ok()? {
        Value::Array(items) => items.into_iter().find(|item| is_reply(item, id)),
        other => is_reply(&other, id).then_some(other),
    }
}

/// A remote server over Streamable HTTP: one POST per message, the session id echoed.
pub struct HttpLink {
    url: String,
    /// Header name and the environment variable that holds its value.
    headers: Vec<(String, String)>,
    lookup: Lookup,
    session: Option<String>,
}

impl HttpLink {
    pub fn new(url: String, headers: Vec<(String, String)>, lookup: Lookup) -> HttpLink {
        HttpLink { url, headers, lookup, session: None }
    }

    /// Header lines for one request. Credential values are read here, at call time.
    fn header_lines(&self) -> Result<Vec<String>, String> {
        let mut lines = vec![
            "Accept: application/json, text/event-stream".to_string(),
            format!("MCP-Protocol-Version: {PROTOCOL}"),
        ];
        for (name, value) in resolve_headers(&self.headers, &*self.lookup)? {
            lines.push(format!("{name}: {value}"));
        }
        if let Some(session) = &self.session {
            lines.push(format!("Mcp-Session-Id: {session}"));
        }
        Ok(lines)
    }
}

impl Link for HttpLink {
    fn exchange(&mut self, msg: &Value, reply: bool, timeout: Duration) -> Result<Option<Value>, String> {
        let mut lines = vec!["Content-Type: application/json".to_string()];
        lines.extend(self.header_lines()?);
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let body = serde_json::to_vec(msg).map_err(|e| e.to_string())?;
        let id = msg.get("id").cloned().unwrap_or(Value::Null);
        let mut session: Option<String> = None;
        let mut buf: Vec<u8> = Vec::new();
        let event_stream = Cell::new(false);
        let status = Cell::new(0u16);
        let done = AtomicBool::new(false);
        let outcome = http::post_until(
            &self.url,
            &refs,
            &body,
            timeout.as_millis() as u64,
            &done,
            |line| {
                if let Some(sid) = header_value(line, "mcp-session-id") {
                    session = Some(sid.to_string());
                }
                if let Some(kind) = header_value(line, "content-type") {
                    event_stream.set(kind.starts_with("text/event-stream"));
                }
                if line.starts_with("HTTP/") {
                    status.set(line.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0));
                }
            },
            |chunk| {
                if buf.len() < REPLY_CAP {
                    buf.extend_from_slice(chunk);
                }
                // A server may keep an event stream open after its reply, so the
                // reply is taken as soon as it arrives.
                if reply && event_stream.get() && reply_in_events(&String::from_utf8_lossy(&buf), &id).is_some() {
                    done.store(true, Ordering::Relaxed);
                }
            },
        );
        let (code, sse) = match outcome {
            Ok(response) => (response.status, response.content_type.starts_with("text/event-stream")),
            // Ended by us once the reply was in hand; the status line gave the code.
            Err(_) if done.load(Ordering::Relaxed) => (status.get(), event_stream.get()),
            Err(e) => return Err(format!("the request failed: {e}")),
        };
        if code == 0 || code >= 300 {
            let note = if (300..400).contains(&code) { " (redirects are not followed)" } else { "" };
            return Err(format!("the server answered HTTP {code}{note}"));
        }
        if let Some(sid) = session {
            self.session = Some(sid);
        }
        if !reply {
            return Ok(None);
        }
        let text = String::from_utf8_lossy(&buf);
        let found = if sse { reply_in_events(&text, &id) } else { reply_in_json(&text, &id) };
        found.map(Some).ok_or_else(|| "the reply had no matching id".to_string())
    }
}

impl Drop for HttpLink {
    /// Best effort: the session is deleted when the link ends, and a failure is ignored.
    fn drop(&mut self) {
        let Some(session) = self.session.take() else { return };
        let mut lines: Vec<String> = resolve_headers(&self.headers, &*self.lookup)
            .unwrap_or_default()
            .into_iter()
            .map(|(name, value)| format!("{name}: {value}"))
            .collect();
        lines.push(format!("MCP-Protocol-Version: {PROTOCOL}"));
        lines.push(format!("Mcp-Session-Id: {session}"));
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let _ = http::call("DELETE", &self.url, &refs, None, false, 5_000, 0);
    }
}

/// A tool as the model sees it.
#[derive(Clone)]
struct Tool {
    /// The name the model sees and calls: `<server>__<tool>`.
    wire: String,
    /// The name the user sees: `<server>.<tool>`.
    display: String,
    /// The server's own name for the tool.
    remote: String,
    description: String,
    schema: Value,
}

struct Slot {
    server: Server,
    client: Option<Client>,
    tools: Vec<Tool>,
}

/// Every configured server, started per turn and stopped with the session.
pub struct Hub {
    lookup: Lookup,
    slots: Vec<Slot>,
    notes: Vec<String>,
}

impl Hub {
    pub fn new(servers: Vec<Server>) -> Hub {
        Hub::with_lookup(servers, Arc::new(|name: &str| std::env::var(name).ok()))
    }

    pub fn with_lookup(servers: Vec<Server>, lookup: Lookup) -> Hub {
        let slots = servers.into_iter().map(|server| Slot { server, client: None, tools: Vec::new() }).collect();
        Hub { lookup, slots, notes: Vec::new() }
    }

    /// Start each configured server that is not running. A denied server is never started.
    pub fn begin_turn(&mut self) {
        for i in 0..self.slots.len() {
            if self.slots[i].client.is_some() || self.slots[i].server.permission == Permission::Deny {
                continue;
            }
            let name = self.slots[i].server.name.clone();
            match self.connect(i) {
                Ok(client) => self.load(i, client),
                Err(e) => self.notes.push(format!("mcp `{name}` did not start: {e}")),
            }
        }
    }

    fn connect(&self, i: usize) -> Result<Client, String> {
        let server = &self.slots[i].server;
        let link: Box<dyn Link> = match server.transport {
            Transport::Stdio => {
                if server.command.trim().is_empty() {
                    return Err("no command is set".into());
                }
                Box::new(StdioLink::spawn(server)?)
            }
            Transport::Http => {
                check_url(&server.url)?;
                resolve_headers(&server.headers, &*self.lookup)?;
                Box::new(HttpLink::new(server.url.clone(), server.headers.clone(), self.lookup.clone()))
            }
        };
        Client::connect(link, REPLY_TIMEOUT)
    }

    /// Ask the server for its tools. On failure the client is dropped, which stops it.
    fn load(&mut self, i: usize, mut client: Client) {
        let name = self.slots[i].server.name.clone();
        let listed = client.list_tools();
        self.notes.extend(client.notes.drain(..).map(|note| format!("mcp `{name}`: {note}")));
        match listed {
            Ok(tools) => {
                let total = tools.len();
                if total > TOOL_CAP {
                    self.notes.push(format!(
                        "mcp `{name}` lists {total} tools; {} beyond the first {TOOL_CAP} are dropped",
                        total - TOOL_CAP
                    ));
                }
                self.slots[i].tools = tools
                    .into_iter()
                    .take(TOOL_CAP)
                    .map(|t| Tool {
                        wire: wire_name(&name, &t.name),
                        display: shown_name(&name, &t.name),
                        remote: t.name,
                        description: if t.description.is_empty() { "An MCP tool.".into() } else { t.description },
                        schema: t.schema,
                    })
                    .collect();
                self.slots[i].client = Some(client);
            }
            Err(e) => self.notes.push(format!("mcp `{name}` stopped: {e}; its tools are off for this turn")),
        }
    }

    /// The tool entries offered to the model, named by their wire name `<server>__<tool>`.
    pub fn schema(&self) -> Vec<Value> {
        self.slots
            .iter()
            .flat_map(|s| s.tools.iter())
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {"name": t.wire, "description": t.description, "parameters": t.schema},
                })
            })
            .collect()
    }

    /// The name a user sees for a wire name, `<server>.<tool>`, when a running server offers it.
    pub fn display_name(&self, wire: &str) -> Option<String> {
        self.slots.iter().flat_map(|s| s.tools.iter()).find(|t| t.wire == wire).map(|t| t.display.clone())
    }

    /// Whether a running server offers this wire name.
    pub fn offers(&self, wire: &str) -> bool {
        self.display_name(wire).is_some()
    }

    /// The permission of the configured server a wire name belongs to, when the name has that shape.
    pub fn permission_of(&self, name: &str) -> Option<Permission> {
        let (server, _) = split_wire(name)?;
        self.slots.iter().find(|s| s.server.name == server).map(|s| s.server.permission)
    }

    /// Run one tool. An `Err` means the call did not run, so the server is stopped.
    pub fn call(&mut self, name: &str, args: &Value) -> Result<(bool, String), String> {
        let found = self.slots.iter().enumerate().find_map(|(i, s)| {
            s.tools.iter().find(|t| t.wire == name).map(|t| (i, t.remote.clone(), t.display.clone()))
        });
        let Some((i, remote, shown)) = found else {
            return Err(format!("refused: no running MCP tool {name}"));
        };
        let server = self.slots[i].server.name.clone();
        let slot = &mut self.slots[i];
        let Some(client) = slot.client.as_mut() else {
            return Err(format!("{shown} is not running"));
        };
        let result = client.call_tool(&remote, args);
        let mut notes: Vec<String> = client.notes.drain(..).map(|n| format!("mcp `{server}`: {n}")).collect();
        match result {
            Ok((ok, text)) => {
                self.notes.extend(notes);
                Ok((ok, cap_text(text)))
            }
            Err(e) => {
                slot.client = None;
                slot.tools.clear();
                notes.push(format!("mcp `{server}` stopped: {e}; its tools are off for the rest of this turn"));
                self.notes.extend(notes);
                Err(format!("{shown} did not answer: {e}"))
            }
        }
    }

    /// Notes for the transcript, since the last call.
    pub fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notes)
    }

    /// Stop every running server. A stdio process is killed; a remote session is deleted.
    pub fn stop_all(&mut self) {
        for slot in &mut self.slots {
            slot.client = None;
            slot.tools.clear();
        }
    }
}

impl Drop for Hub {
    fn drop(&mut self) {
        self.stop_all();
    }
}

/// The wire name the model calls a server's tool by: `<server>__<tool>`.
pub fn wire_name(server: &str, tool: &str) -> String {
    format!("{server}__{tool}")
}

/// The name the user sees for a server's tool: `<server>.<tool>`.
pub fn shown_name(server: &str, tool: &str) -> String {
    format!("{server}.{tool}")
}

/// Split a wire name at its first `__`. A server name cannot contain `__` or
/// begin or end with `_`, so that first `__` always ends the server name.
pub fn split_wire(name: &str) -> Option<(&str, &str)> {
    let (server, tool) = name.split_once("__")?;
    (!server.is_empty() && !tool.is_empty()).then_some((server, tool))
}

/// Tool output is capped at the same size as an inline bash result.
fn cap_text(text: String) -> String {
    let cap = crate::tools::INLINE_CAP;
    if text.len() <= cap {
        return text;
    }
    let mut end = cap;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n[output cut at {cap} bytes]", &text[..end])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn config_section_reads_stdio_and_http_servers() {
        let cfg = Config::from_str(
            "mcp.db.command = uvx\nmcp.db.args = mcp-db --ro\nmcp.db.env.LOG = debug\nmcp.db.permission = allow\n\
             mcp.tracker.transport = http\nmcp.tracker.url = https://t.example/mcp\nmcp.tracker.header.Authorization = TRACKER_TOKEN\n",
        )
        .unwrap();
        assert_eq!(cfg.mcp.len(), 2);
        let db = &cfg.mcp[0];
        assert_eq!(db.name, "db");
        assert_eq!(db.transport, Transport::Stdio);
        assert_eq!(db.command, "uvx");
        assert_eq!(db.args, ["mcp-db", "--ro"]);
        assert_eq!(db.env, [("LOG".to_string(), "debug".to_string())]);
        assert_eq!(db.permission, Permission::Allow);
        let tracker = &cfg.mcp[1];
        assert_eq!(tracker.transport, Transport::Http);
        assert_eq!(tracker.url, "https://t.example/mcp");
        assert_eq!(tracker.headers, [("Authorization".to_string(), "TRACKER_TOKEN".to_string())]);
        assert_eq!(tracker.permission, Permission::Ask, "ask is the default");
    }

    #[test]
    fn config_rejects_bad_transport_permission_and_names() {
        assert!(Config::from_str("mcp.db.transport = carrier-pigeon\n").is_err());
        assert!(Config::from_str("mcp.db.permission = maybe\n").is_err());
        assert!(Config::from_str("mcp.db.colour = blue\n").is_err());
        assert!(Config::from_str("mcp..command = uvx\n").is_err());
        assert!(Config::from_str("mcp.a.b.command = uvx\n").is_err());
    }

    #[test]
    fn plain_http_is_refused_unless_loopback() {
        assert!(check_url("http://tracker.example").is_err());
        assert!(check_url("http://tracker.example:8080/mcp").is_err());
        assert!(check_url("http://localhost:8080").is_ok());
        assert!(check_url("http://127.0.0.1:9000/mcp").is_ok());
        assert!(check_url("http://[::1]:8080/mcp").is_ok());
        assert!(check_url("https://tracker.example/mcp").is_ok());
        assert!(check_url("ftp://files.example/mcp").is_err());
    }

    #[test]
    fn header_values_come_from_the_environment_and_are_never_stored() {
        let lookup = |name: &str| (name == "TRACKER_TOKEN").then(|| "s3cret-value".to_string());
        let headers = [("Authorization".to_string(), "TRACKER_TOKEN".to_string())];
        let resolved = resolve_headers(&headers, &lookup).unwrap();
        assert_eq!(resolved, [("Authorization".to_string(), "s3cret-value".to_string())]);

        let missing = |_: &str| None;
        let err = resolve_headers(&headers, &missing).unwrap_err();
        assert!(err.contains("TRACKER_TOKEN"), "{err}");
        assert!(!err.contains("s3cret-value"), "{err}");

        // The config keeps only the variable name, never the value.
        let cfg = Config::from_str("mcp.tracker.transport = http\nmcp.tracker.header.Authorization = TRACKER_TOKEN\n").unwrap();
        assert_eq!(cfg.mcp[0].headers, [("Authorization".to_string(), "TRACKER_TOKEN".to_string())]);
    }
}

#[cfg(test)]
pub(crate) mod transport_tests {
    use super::*;
    use serde_json::{json, Value};
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::{mpsc, Arc};
    use std::time::{Duration, Instant};

    fn no_env() -> Lookup {
        Arc::new(|_: &str| None)
    }

    fn stdio_server(name: &str) -> Server {
        Server { name: name.into(), command: "fake".into(), ..Server::default() }
    }

    /// The line writer the client sends into; each complete line goes to the fake server.
    struct LineWriter {
        buf: Vec<u8>,
        tx: mpsc::Sender<String>,
    }

    impl Write for LineWriter {
        fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
            self.buf.extend_from_slice(data);
            while let Some(pos) = self.buf.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = self.buf.drain(..=pos).collect();
                let _ = self.tx.send(String::from_utf8_lossy(&line[..line.len() - 1]).into_owned());
            }
            Ok(data.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A stdio server on a thread. `answer` gets each request and returns the
    /// lines the server prints. The receiver fires when the server's input closes.
    fn fake_stdio(answer: impl Fn(&Value) -> Vec<String> + Send + 'static) -> (StdioLink, mpsc::Receiver<()>) {
        let (to_server, from_client) = mpsc::channel::<String>();
        let (to_client, from_server) = mpsc::channel::<String>();
        let (done_tx, done_rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in from_client {
                if let Ok(request) = serde_json::from_str::<Value>(&line) {
                    for out in answer(&request) {
                        if to_client.send(out).is_err() {
                            break;
                        }
                    }
                }
            }
            let _ = done_tx.send(());
        });
        let writer = LineWriter { buf: Vec::new(), tx: to_server };
        (StdioLink::from_parts(Box::new(writer), from_server), done_rx)
    }

    /// A hub with one stdio server, `db`, whose tool `query` has been listed.
    pub(crate) fn hub_with_fake_tool(permission: Permission) -> Hub {
        let (link, _done) = fake_stdio(mcp_answers(1, false));
        let client = Client::connect(Box::new(link), Duration::from_secs(5)).unwrap();
        let server = Server { name: "db".into(), command: "fake".into(), permission, ..Server::default() };
        let mut hub = Hub::with_lookup(vec![server], no_env());
        hub.load(0, client);
        hub
    }

    fn reply(request: &Value, result: Value) -> String {
        json!({"jsonrpc": "2.0", "id": request["id"], "result": result}).to_string()
    }

    fn tool_list(count: usize) -> Value {
        let tools: Vec<Value> = (0..count)
            .map(|i| {
                let name = if i == 0 { "query".to_string() } else { format!("tool{i}") };
                json!({"name": name, "description": "d", "inputSchema": {"type": "object"}})
            })
            .collect();
        json!({ "tools": tools })
    }

    /// A well-behaved stdio server. With `stray`, it prints one plain line before its tool list.
    fn mcp_answers(tools: usize, stray: bool) -> impl Fn(&Value) -> Vec<String> + Send + 'static {
        move |request: &Value| match request["method"].as_str() {
            Some("initialize") => vec![reply(request, json!({"protocolVersion": PROTOCOL, "capabilities": {"tools": {}}}))],
            Some("tools/list") => {
                let mut out = Vec::new();
                if stray {
                    out.push("starting up, please wait".to_string());
                }
                out.push(reply(request, tool_list(tools)));
                out
            }
            Some("tools/call") => {
                let text = format!("ran {}", request["params"]["name"]);
                vec![reply(request, json!({"content": [{"type": "text", "text": text}]}))]
            }
            _ => Vec::new(),
        }
    }

    fn names(hub: &Hub) -> Vec<String> {
        hub.schema().iter().map(|t| t["function"]["name"].as_str().unwrap_or("").to_string()).collect()
    }

    #[test]
    fn stdio_tools_are_offered_as_server__tool_and_capped_at_fifty() {
        let (link, _done) = fake_stdio(mcp_answers(60, false));
        let client = Client::connect(Box::new(link), Duration::from_secs(5)).unwrap();
        let mut hub = Hub::with_lookup(vec![stdio_server("db")], no_env());
        hub.load(0, client);
        let offered = names(&hub);
        assert_eq!(offered.len(), 50, "{offered:?}");
        assert_eq!(offered[0], "db__query");
        let notes = hub.take_notes();
        assert!(notes.iter().any(|n| n.contains("`db`") && n.contains("10") && n.contains("dropped")), "{notes:?}");
        let (ok, text) = hub.call("db__query", &json!({})).unwrap();
        assert!(ok);
        assert_eq!(text, "ran \"query\"");
    }

    #[test]
    fn a_silent_server_is_stopped_and_its_tools_are_off_for_the_turn() {
        let answer = |request: &Value| match request["method"].as_str() {
            Some("initialize") => vec![reply(request, json!({"protocolVersion": PROTOCOL}))],
            _ => Vec::new(),
        };
        let (link, done) = fake_stdio(answer);
        let client = Client::connect(Box::new(link), Duration::from_millis(200)).unwrap();
        let mut hub = Hub::with_lookup(vec![stdio_server("db")], no_env());
        hub.load(0, client);
        assert!(names(&hub).is_empty());
        let notes = hub.take_notes();
        assert_eq!(notes.len(), 1, "{notes:?}");
        assert!(notes[0].contains("`db`"), "{notes:?}");
        assert!(done.recv_timeout(Duration::from_secs(2)).is_ok(), "the stopped server's input never closed");
    }

    #[test]
    fn a_plain_stdout_line_is_logged_and_the_next_reply_still_matches() {
        let (link, _done) = fake_stdio(mcp_answers(2, true));
        let client = Client::connect(Box::new(link), Duration::from_secs(5)).unwrap();
        let mut hub = Hub::with_lookup(vec![stdio_server("db")], no_env());
        hub.load(0, client);
        assert_eq!(names(&hub), ["db__query", "db__tool1"]);
        let notes = hub.take_notes();
        assert!(notes.iter().any(|n| n.contains("starting up, please wait")), "{notes:?}");
    }

    #[test]
    fn dropping_a_stdio_link_stops_the_process() {
        let server = Server { name: "sleepy".into(), command: "sleep".into(), args: vec!["30".into()], ..Server::default() };
        let link = StdioLink::spawn(&server).unwrap();
        let started = Instant::now();
        drop(link);
        assert!(started.elapsed() < Duration::from_secs(5), "{:?}", started.elapsed());
    }

    /// A one-thread HTTP server. Each request goes to `answer`, and the raw
    /// request text goes to the receiver.
    fn serve(answer: impl Fn(&str) -> String + Send + 'static) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/mcp", listener.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                let Ok(mut conn) = conn else { break };
                let request = read_request(&mut conn);
                let _ = tx.send(request.clone());
                let _ = conn.write_all(answer(&request).as_bytes());
            }
        });
        (url, rx)
    }

    fn read_request(conn: &mut TcpStream) -> String {
        conn.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
        let mut got = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            match conn.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => got.extend_from_slice(&buf[..n]),
            }
            let text = String::from_utf8_lossy(&got).into_owned();
            if let Some((head, body)) = text.split_once("\r\n\r\n") {
                let want = head
                    .lines()
                    .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok()))
                    .unwrap_or(0);
                if body.len() >= want {
                    break;
                }
            }
        }
        String::from_utf8_lossy(&got).into_owned()
    }

    fn http_reply(status: &str, extra: &str, body: &str) -> String {
        format!("HTTP/1.1 {status}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
    }

    fn body_of(request: &str) -> Value {
        let body = request.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
        serde_json::from_str(body).unwrap_or(Value::Null)
    }

    /// A remote MCP server. It issues session `abc123`. With `sse`, its tool
    /// list comes as an event stream with a notification before the reply.
    fn remote_answers(sse: bool) -> impl Fn(&str) -> String + Send + 'static {
        move |request: &str| {
            let msg = body_of(request);
            match msg["method"].as_str() {
                Some("initialize") => {
                    let result = json!({"protocolVersion": PROTOCOL, "capabilities": {"tools": {}}});
                    let body = json!({"jsonrpc": "2.0", "id": msg["id"], "result": result}).to_string();
                    http_reply("200 OK", "Content-Type: application/json\r\nMcp-Session-Id: abc123\r\n", &body)
                }
                Some("tools/list") => {
                    let result = json!({"tools": [{"name": "search", "description": "find", "inputSchema": {"type": "object"}}]});
                    let reply = json!({"jsonrpc": "2.0", "id": msg["id"], "result": result}).to_string();
                    if sse {
                        let notice = json!({"jsonrpc": "2.0", "method": "notifications/message", "params": {}});
                        let body = format!("event: message\r\ndata: {notice}\r\n\r\ndata: {reply}\r\n\r\n");
                        http_reply("200 OK", "Content-Type: text/event-stream\r\n", &body)
                    } else {
                        http_reply("200 OK", "Content-Type: application/json\r\n", &reply)
                    }
                }
                _ => http_reply("202 Accepted", "", ""),
            }
        }
    }

    fn remote_link(url: &str, headers: Vec<(String, String)>, lookup: Lookup) -> HttpLink {
        HttpLink::new(url.to_string(), headers, lookup)
    }

    #[test]
    fn remote_tool_is_offered_as_server_dot_tool_and_the_session_id_is_echoed() {
        let (url, requests) = serve(remote_answers(false));
        let link = remote_link(&url, Vec::new(), no_env());
        let client = Client::connect(Box::new(link), Duration::from_secs(5)).unwrap();
        let mut hub = Hub::with_lookup(
            vec![Server { name: "tracker".into(), transport: Transport::Http, url: url.clone(), ..Server::default() }],
            no_env(),
        );
        hub.load(0, client);
        assert_eq!(names(&hub), ["tracker__search"]);
        let sent: Vec<String> = requests.try_iter().collect();
        assert!(sent.len() >= 3, "{sent:?}");
        assert!(!sent[0].to_ascii_lowercase().contains("mcp-session-id"), "{}", sent[0]);
        for later in &sent[1..] {
            assert!(later.contains("Mcp-Session-Id: abc123"), "{later}");
        }
    }

    #[test]
    fn a_reply_sent_as_an_event_stream_is_matched_by_id() {
        let (url, _requests) = serve(remote_answers(true));
        let client = Client::connect(Box::new(remote_link(&url, Vec::new(), no_env())), Duration::from_secs(5)).unwrap();
        let mut client = client;
        let tools = client.list_tools().unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "search");
        assert!(client.notes.is_empty(), "{:?}", client.notes);

        let stream = "data: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/message\"}\n\ndata: {\"jsonrpc\":\"2.0\",\"id\":9,\"result\":{}}\n\n";
        let got = reply_in_events(stream, &json!(9)).unwrap();
        assert_eq!(got["id"], 9);
        assert!(reply_in_events(stream, &json!(8)).is_none());
    }

    #[test]
    fn a_redirect_is_not_followed_so_the_header_never_reaches_a_second_host() {
        let (target, target_requests) = serve(remote_answers(false));
        let (url, _first) = serve(move |_| http_reply("302 Found", &format!("Location: {target}\r\n"), ""));
        let link = remote_link(&url, Vec::new(), no_env());
        let err = Client::connect(Box::new(link), Duration::from_secs(5)).err().unwrap();
        assert!(err.contains("302"), "{err}");
        assert!(target_requests.recv_timeout(Duration::from_millis(300)).is_err(), "the redirect was followed");
    }

    #[test]
    fn the_authorization_value_comes_from_the_environment_at_call_time() {
        let (url, requests) = serve(remote_answers(false));
        let lookup: Lookup = Arc::new(|name: &str| (name == "TRACKER_TOKEN").then(|| "Bearer s3cret".to_string()));
        let headers = vec![("Authorization".to_string(), "TRACKER_TOKEN".to_string())];
        let client = Client::connect(Box::new(remote_link(&url, headers, lookup)), Duration::from_secs(5)).unwrap();
        assert!(client.notes.is_empty());
        let first = requests.recv().unwrap();
        assert!(first.contains("Authorization: Bearer s3cret"), "{first}");
    }

    #[test]
    fn a_missing_header_variable_is_named_and_no_request_is_sent() {
        let (url, requests) = serve(remote_answers(false));
        let headers = vec![("Authorization".to_string(), "TRACKER_TOKEN".to_string())];
        let mut hub = Hub::with_lookup(
            vec![Server { name: "tracker".into(), transport: Transport::Http, url, headers, ..Server::default() }],
            no_env(),
        );
        hub.begin_turn();
        let notes = hub.take_notes();
        assert_eq!(notes.len(), 1, "{notes:?}");
        assert!(notes[0].contains("TRACKER_TOKEN"), "{notes:?}");
        assert!(requests.recv_timeout(Duration::from_millis(300)).is_err());
    }

    #[test]
    fn dropping_a_remote_session_sends_a_delete_with_its_id() {
        let (url, requests) = serve(remote_answers(false));
        let client = Client::connect(Box::new(remote_link(&url, Vec::new(), no_env())), Duration::from_secs(5)).unwrap();
        drop(client);
        let seen: Vec<String> = requests.try_iter().collect();
        let delete = seen.iter().find(|r| r.starts_with("DELETE ")).expect("no DELETE was sent");
        assert!(delete.contains("Mcp-Session-Id: abc123"), "{delete}");
    }

    #[test]
    fn a_sse_reply_is_used_without_waiting_for_the_server_to_close_the_stream() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/mcp", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                let Ok(mut conn) = conn else { break };
                let msg = body_of(&read_request(&mut conn));
                let answer = match msg["method"].as_str() {
                    Some("tools/list") => {
                        let reply = json!({"jsonrpc": "2.0", "id": msg["id"], "result": {"tools": [{"name": "search", "inputSchema": {"type": "object"}}]}});
                        let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n";
                        let _ = conn.write_all(format!("{head}data: {reply}\n\n").as_bytes());
                        // The stream stays open after the reply, as a server may keep it.
                        std::thread::sleep(Duration::from_secs(10));
                        continue;
                    }
                    Some("initialize") => {
                        let body = json!({"jsonrpc": "2.0", "id": msg["id"], "result": {"protocolVersion": PROTOCOL}}).to_string();
                        http_reply("200 OK", "Content-Type: application/json\r\n", &body)
                    }
                    _ => http_reply("202 Accepted", "", ""),
                };
                let _ = conn.write_all(answer.as_bytes());
            }
        });
        let mut client = Client::connect(Box::new(HttpLink::new(url, Vec::new(), no_env())), Duration::from_secs(5)).unwrap();
        let started = Instant::now();
        let tools = client.list_tools().unwrap();
        assert_eq!(tools[0].name, "search");
        assert!(started.elapsed() < Duration::from_secs(3), "waited {:?} for the stream to close", started.elapsed());
    }

    /// Slow: a remote call silent for 90 seconds is within its 5-minute limit, so it must not be cut
    /// by the 60-second stall guard that protects ordinary requests.
    #[test]
    #[ignore = "takes about 90 seconds; run with --ignored"]
    fn a_silent_remote_call_is_not_cut_at_sixty_seconds() {
        let base = remote_answers(false);
        let (url, _requests) = serve(move |request: &str| {
            let msg = body_of(request);
            if msg["method"] == "tools/call" {
                std::thread::sleep(Duration::from_secs(90));
                let body = json!({"jsonrpc": "2.0", "id": msg["id"], "result": {"content": [{"type": "text", "text": "done"}]}});
                return http_reply("200 OK", "Content-Type: application/json\r\n", &body.to_string());
            }
            base(request)
        });
        let mut client = Client::connect(Box::new(HttpLink::new(url, Vec::new(), no_env())), Duration::from_secs(5)).unwrap();
        let (ok, text) = client.call_tool("search", &json!({})).unwrap();
        assert!(ok);
        assert_eq!(text, "done");
    }

    #[test]
    fn wire_names_map_back_to_server_and_tool_and_show_with_a_dot() {
        let (link, _done) = fake_stdio(mcp_answers(1, false));
        let client = Client::connect(Box::new(link), Duration::from_secs(5)).unwrap();
        let mut hub = Hub::with_lookup(vec![stdio_server("db")], no_env());
        hub.load(0, client);
        assert_eq!(names(&hub), ["db__query"]);
        assert_eq!(hub.display_name("db__query").as_deref(), Some("db.query"));
        assert_eq!(split_wire("db__list__items"), Some(("db", "list__items")));
        assert_eq!(split_wire("db.query"), None, "a dotted name is not a wire name");
        assert_eq!(split_wire("db"), None);
        let err = hub.call("db__drop_all", &json!({})).unwrap_err();
        assert!(err.contains("db__drop_all"), "{err}");
    }

    #[test]
    fn a_server_name_with_a_double_or_edge_underscore_is_refused_by_name() {
        use crate::config::Config;
        for name in ["my__db", "_db", "db_"] {
            let err = match Config::from_str(&format!("mcp.{name}.command = uvx\n")) {
                Ok(_) => panic!("{name} was accepted"),
                Err(e) => e,
            };
            assert!(err.contains(name), "{err}");
        }
    }

    #[test]
    fn a_tool_call_has_five_minutes_while_listing_keeps_its_own_limit() {
        assert_eq!(CALL_TIMEOUT, Duration::from_secs(300));
        assert_eq!(REPLY_TIMEOUT, Duration::from_secs(30));
        // The call is answered after 600 ms: past the 200 ms listing limit, inside the call limit.
        let base = mcp_answers(1, false);
        let slow = move |request: &Value| {
            if request["method"] == "tools/call" {
                std::thread::sleep(Duration::from_millis(600));
            }
            base(request)
        };
        let (link, _done) = fake_stdio(slow);
        let mut client = Client::connect(Box::new(link), Duration::from_millis(200))
            .unwrap()
            .with_call_timeout(Duration::from_secs(5));
        let (ok, text) = client.call_tool("query", &json!({})).unwrap();
        assert!(ok);
        assert_eq!(text, "ran \"query\"");
    }

    #[test]
    fn a_silent_tool_call_is_stopped_at_its_limit_and_its_tools_are_off() {
        let answer = |request: &Value| match request["method"].as_str() {
            Some("tools/call") => Vec::new(),
            _ => mcp_answers(1, false)(request),
        };
        let (link, done) = fake_stdio(answer);
        let client = Client::connect(Box::new(link), Duration::from_secs(5))
            .unwrap()
            .with_call_timeout(Duration::from_millis(300));
        let mut hub = Hub::with_lookup(vec![stdio_server("db")], no_env());
        hub.load(0, client);
        assert_eq!(names(&hub), ["db__query"]);
        let err = hub.call("db__query", &json!({})).unwrap_err();
        assert!(err.contains("did not answer"), "{err}");
        assert!(names(&hub).is_empty());
        let notes = hub.take_notes();
        assert!(notes.iter().any(|n| n.contains("`db`")), "{notes:?}");
        assert!(done.recv_timeout(Duration::from_secs(2)).is_ok(), "the stopped server's input never closed");
    }
}
