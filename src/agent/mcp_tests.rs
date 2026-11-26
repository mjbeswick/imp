//! Tests for MCP tools in the agent: offered beside the built-in tools, shown
//! with a dot, and each call decided by the permission gate.

use super::*;
use crate::api::ToolCall;
use crate::config::Config;
use crate::mcp::{transport_tests::hub_with_fake_tool, Permission};
use serde_json::json;

/// Records each confirmation the gate asks and each tool row shown, and answers with a fixed choice.
struct Record {
    asked: Vec<String>,
    started: Vec<String>,
    answer: bool,
}

impl Record {
    fn new(answer: bool) -> Record {
        Record { asked: Vec::new(), started: Vec::new(), answer }
    }
}

impl Hooks for Record {
    fn ui(&mut self, event: Ui) {
        if let Ui::ToolStart { name, .. } = event {
            self.started.push(name);
        }
    }
    fn confirm(&mut self, what: &str) -> bool {
        self.asked.push(what.to_string());
        self.answer
    }
    fn ask(&mut self, _: &str, _: &[String]) -> Option<String> {
        None
    }
}

fn session_with_db(mut cfg: Config, permission: Permission) -> Session {
    cfg.set("permissions", "yolo").unwrap();
    let d = std::env::temp_dir().join(format!("imp-mcp-test-{}-{:?}", std::process::id(), permission));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let mut s = Session::new(
        cfg,
        d.clone(),
        d.join("out"),
        String::new(),
        Agent::builtin(),
        Vec::new(),
        std::sync::Arc::new(std::sync::atomic::AtomicU16::new(0)),
    );
    s.mcp = hub_with_fake_tool(permission);
    s
}

#[test]
fn an_mcp_tool_is_offered_and_asks_first_even_in_yolo() {
    let mut s = session_with_db(Config::default(), Permission::Ask);
    let offered = s.active_tools();
    assert!(offered.iter().any(|t| t["function"]["name"] == "db__query"), "{offered:?}");

    let mut hooks = Record::new(false);
    let (ok, out) = s.run_tool("db__query", &json!({}), &mut hooks);
    assert!(!ok, "{out}");
    assert!(out.contains("declined"), "{out}");
    assert_eq!(hooks.asked.len(), 1);
    assert!(hooks.asked[0].contains("db.query"), "{:?}", hooks.asked);

    hooks.answer = true;
    let (ok, out) = s.run_tool("db__query", &json!({}), &mut hooks);
    assert!(ok, "{out}");
    assert_eq!(out, "ran \"query\"");
    assert_eq!(hooks.asked.len(), 2);
}

#[test]
fn the_tool_row_shows_the_dotted_name_and_the_wire_name_stays_internal() {
    let mut s = session_with_db(Config::default(), Permission::Allow);
    let mut hooks = Record::new(false);
    let call = ToolCall { id: "c1".into(), name: "db__query".into(), arguments: "{}".into() };
    let out = s.dispatch(&call, &mut hooks);
    assert_eq!(out, "ran \"query\"");
    assert_eq!(hooks.started, ["db.query"]);
}

#[test]
fn an_allowed_mcp_server_runs_without_asking() {
    let mut s = session_with_db(Config::default(), Permission::Allow);
    let mut hooks = Record::new(false);
    let (ok, out) = s.run_tool("db__query", &json!({}), &mut hooks);
    assert!(ok, "{out}");
    assert!(hooks.asked.is_empty(), "{:?}", hooks.asked);
}

#[test]
fn a_denied_mcp_server_is_refused_with_a_reason() {
    let mut s = session_with_db(Config::default(), Permission::Deny);
    let mut hooks = Record::new(true);
    let (ok, out) = s.run_tool("db__query", &json!({}), &mut hooks);
    assert!(!ok);
    assert!(out.starts_with("refused: "), "{out}");
    assert!(out.contains("db"), "{out}");
    assert!(hooks.asked.is_empty(), "{:?}", hooks.asked);
}

#[test]
fn an_unknown_wire_name_is_refused_before_the_gate_asks() {
    let mut s = session_with_db(Config::default(), Permission::Ask);
    let mut hooks = Record::new(true);
    let (ok, out) = s.run_tool("db__drop_all", &json!({}), &mut hooks);
    assert!(!ok);
    assert!(out.starts_with("refused"), "{out}");
    assert!(hooks.asked.is_empty(), "{:?}", hooks.asked);
}

#[test]
fn a_dotted_name_is_not_a_wire_name_and_is_refused() {
    let mut s = session_with_db(Config::default(), Permission::Allow);
    let mut hooks = Record::new(true);
    let (ok, out) = s.run_tool("db.query", &json!({}), &mut hooks);
    assert!(!ok);
    assert!(out.starts_with("refused"), "{out}");
}
