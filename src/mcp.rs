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
