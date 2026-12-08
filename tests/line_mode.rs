//! Line mode end to end, against a provider that cannot be reached.

use std::io::Write;
use std::process::{Command, Stdio};

fn run(input: &str) -> (String, String) {
    let home = std::env::temp_dir().join(format!("imp-line-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_imp"))
        .args(["--cli", "--provider", "custom"])
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("IMP_API_KEY", "unused")
        .env("NO_COLOR", "1")
        // Port 9 is discard: any request fails at once.
        .env("IMP_BASE_URL", "http://127.0.0.1:9")
        .current_dir(&home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn a_bang_line_runs_locally_and_sends_nothing() {
    let (out, err) = run("!echo imp-local-ok\n/quit\n");
    assert!(out.contains("$ echo imp-local-ok"), "{out}");
    assert!(out.contains("  imp-local-ok"), "{out}");
    assert!(!err.contains("127.0.0.1"), "a request was attempted: {err}");
    assert!(!out.contains("▸"), "the model ran it as a tool: {out}");
}

#[test]
fn an_unknown_option_points_to_help() {
    let out = Command::new(env!("CARGO_BIN_EXE_imp"))
        .arg("--bogus")
        .env("HOME", std::env::temp_dir())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unknown option --bogus; try imp --help"), "{err}");
    assert!(!out.status.success());
}

#[test]
fn a_bang_line_on_the_deny_list_is_refused() {
    // `mkfs` is deny-listed; `echo` keeps the probe harmless if it ran.
    let (out, _) = run("!echo mkfs-probe\n/quit\n");
    assert!(out.contains("refused"), "{out}");
    assert!(!out.contains("  mkfs-probe"), "it ran: {out}");
}

#[test]
fn mode_lists_and_sets_the_permission_mode() {
    let (out, err) = run("/mode\n/mode strict\n/mode\n/mode wild\n/quit\n");
    let lists: Vec<&str> = out.split("normal").skip(1).collect();
    assert_eq!(lists.len(), 2, "{out}");
    assert!(lists[0].lines().next().unwrap().contains("current"), "normal not current first: {out}");
    assert!(out.contains("mode: strict · every action asks"), "{out}");
    let strict_row = lists[1].lines().find(|l| l.contains("strict")).unwrap();
    assert!(strict_row.contains("current"), "strict not current: {out}");
    assert!(err.contains("unknown mode wild; use normal, strict, auto, or yolo"), "{err}");
    assert!(!err.contains("127.0.0.1"), "a request was attempted: {err}");
}

#[test]
fn new_with_a_prompt_starts_a_conversation_and_sends_it() {
    let (out, err) = run("/new fix the parser\n/quit\n");
    assert!(out.contains("new conversation"), "{out}");
    assert!(err.contains("127.0.0.1"), "the prompt was not sent: {err}");
}

#[test]
fn new_refuses_a_command_as_its_prompt_and_spawn_is_unknown() {
    let (out, err) = run("/new /compact\n/spawn fix the parser\n/quit\n");
    assert!(out.contains("a prompt cannot begin with /"), "{out}");
    assert!(out.contains("unknown command /spawn"), "{out}");
    assert!(!err.contains("127.0.0.1"), "a request was attempted: {err}");
}

#[test]
fn edit_replaces_editor_and_open_in_line_mode() {
    let (out, err) = run("/edit missing-editor-test-target\n/open\n/editor\n/quit\n");
    assert!(out.contains("missing-editor-test-target does not exist"), "{out}");
    assert!(out.contains("unknown command /open"), "{out}");
    assert!(out.contains("unknown command /editor"), "{out}");
    assert!(!err.contains("127.0.0.1"), "{err}");
}

#[test]
fn every_command_line_help_lists_is_handled() {
    let (help, _) = run("/help\n/quit\n");
    let mut names: Vec<String> = help
        .split_whitespace()
        .map(|w| w.trim_end_matches(',').to_string())
        .filter(|w| w.len() > 1 && w.starts_with('/') && w[1..].chars().all(|c| c.is_ascii_lowercase()))
        .collect();
    names.sort();
    names.dedup();
    assert!(names.len() >= 20, "line help lists too few commands: {names:?}");
    for name in names.iter().filter(|n| n.as_str() != "/quit") {
        let (out, err) = run(&format!("{name}\n/quit\n"));
        assert!(!out.contains("unknown command"), "{name} is listed but not run:\n{out}");
        assert!(!err.contains("panicked"), "{name} crashed: {err}");
    }
}

#[test]
fn effort_off_replaces_think_in_line_mode() {
    let (out, err) = run("/effort off\n/effort\n/effort low\n/think\n/quit\n");
    assert!(out.contains("effort: off\neffort: off\neffort: low"), "{out}");
    assert!(out.contains("unknown command /think"), "{out}");
    assert!(!err.contains("127.0.0.1"), "{err}");
}

#[test]
fn export_writes_a_file_and_refuses_to_overwrite_it() {
    let name = format!("imp-export-{}.md", std::process::id());
    let (out, _) = run(&format!("/export {name}\n/export {name}\n/quit\n"));
    assert!(out.contains("exported to "), "{out}");
    assert!(out.contains("exists; nothing was written"), "{out}");
}
