//! Agents are markdown profiles: instructions in the body, knobs in frontmatter.

use crate::config::{dirs_config, Config};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Agent {
    pub name: String,
    pub description: String,
    pub instructions: String,
    pub tools: Option<Vec<String>>,
    pub model: Option<String>,
    pub thinking: Option<bool>,
    /// The effort level this agent asks for, if any.
    pub effort: Option<String>,
    pub source: Option<PathBuf>,
    /// The agent's colour: one of `COLOURS`, from its `color` setting or the name's hash.
    pub colour: String,
    /// Set when the `color` setting names no colour; the agent then takes its position.
    pub colour_note: Option<String>,
}

/// The colour names an agent may take, in the order its position or hash picks them.
/// Each names a theme slot, so every theme keeps its own colours.
pub const COLOURS: [&str; 5] = ["accent", "user", "success", "tool", "info"];

/// The colour an agent without a `color` setting takes. The built-in `build` is
/// pinned to `user` (the user-message blue) and `plan` to `accent` (amber). Any
/// other name takes a fixed 64-bit FNV-1a hash of it, modulo five, so the same
/// name gets the same colour in every run and on every machine.
pub fn default_colour(name: &str) -> &'static str {
    match name {
        "build" => "user",
        "plan" => "accent",
        _ => {
            // 64-bit FNV-1a: fixed offset basis and prime, so the result never depends on the run.
            let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
            for byte in name.bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
            COLOURS[(hash % COLOURS.len() as u64) as usize]
        }
    }
}

impl Agent {
    /// `build`: all tools, no extra instructions, the agent a session starts in.
    pub fn builtin() -> Self {
        builtin_agents().swap_remove(0)
    }

    /// Tools this agent may use; `None` means all of them.
    pub fn allows(&self, tool: &str) -> bool {
        match &self.tools {
            None => true,
            Some(list) => list.iter().any(|t| t.trim() == tool),
        }
    }

    pub fn from_file(path: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        let name = path.file_stem()?.to_string_lossy().to_string();
        Some(Self::from_text(name, &text, Some(path.to_path_buf())))
    }

    /// Parse an agent file's text: optional frontmatter, then instructions.
    pub fn from_text(name: String, text: &str, source: Option<PathBuf>) -> Self {
        let mut tools = None;
        let mut model = None;
        let mut thinking = None;
        let mut effort = None;
        let mut description = String::new();
        let mut colour_setting: Option<String> = None;
        let mut body = String::new();
        let mut in_fm = false;
        let mut fm_done = false;

        for (i, line) in text.lines().enumerate() {
            if i == 0 && line.trim() == "---" {
                in_fm = true;
                continue;
            }
            if in_fm && !fm_done {
                if line.trim() == "---" {
                    in_fm = false;
                    fm_done = true;
                    continue;
                }
                if let Some((k, v)) = line.split_once(':') {
                    let v = v.trim().trim_matches('"');
                    match k.trim() {
                        "tools" => {
                            tools = Some(
                                v.split(',')
                                    .map(|s| s.trim().to_string())
                                    .filter(|s| !s.is_empty())
                                    .collect(),
                            )
                        }
                        "model" => model = Some(v.to_string()),
                        "thinking" => thinking = Some(matches!(v, "true" | "yes" | "on")),
                        "effort" => effort = crate::config::parse_effort(v).ok().flatten(),
                        "description" => description = v.to_string(),
                        "color" => colour_setting = Some(v.to_string()),
                        _ => {}
                    }
                }
                continue;
            }
            body.push_str(line);
            body.push('\n');
        }

        if description.is_empty() {
            description = body
                .lines()
                .find(|l| !l.trim().is_empty() && !l.starts_with('#'))
                .unwrap_or("")
                .chars()
                .take(80)
                .collect();
        }
        // An unknown colour name is noted here; the load then gives the agent its position.
        let (colour, colour_note) = match colour_setting {
            Some(c) if COLOURS.contains(&c.as_str()) => (c, None),
            Some(c) => {
                let note = format!("agent {name} has an unknown colour \"{c}\"");
                (default_colour(&name).to_string(), Some(note))
            }
            None => (default_colour(&name).to_string(), None),
        };
        Self {
            name,
            description,
            instructions: body.trim().to_string(),
            tools,
            model,
            thinking,
            effort,
            source,
            colour,
            colour_note,
        }
    }
}

/// Agents compiled in, in the order Tab cycles them; a file replaces one.
pub fn builtin_agents() -> Vec<Agent> {
    [
        ("build", include_str!("../assets/agents/build.md")),
        ("plan", include_str!("../assets/agents/plan.md")),
        ("review", include_str!("../assets/agents/review.md")),
    ]
    .into_iter()
    .map(|(name, text)| Agent::from_text(name.into(), text, None))
    .collect()
}

/// An agent name as typed or saved; the old `default` is now `build`.
pub fn resolve_agent(name: &str) -> &str {
    if name == "default" { "build" } else { name }
}

/// Skills compiled in, available without any files on disk.
pub fn builtin_skills() -> Vec<(String, String, String)> {
    [
        (
            "config",
            "Change imp's own configuration, skills, agents, or memory. Use when asked to add a skill, create an agent, remember a preference, or explain where config lives. Cannot edit the main config file.",
            include_str!("../assets/skills/config/SKILL.md"),
        ),
        (
            "rg",
            "Search file contents with ripgrep. Use for finding text, symbols, TODOs, or which files mention something. Faster and safer than grep.",
            include_str!("../assets/skills/rg/SKILL.md"),
        ),
        (
            "jq",
            "Query and reshape JSON with jq. Use for jq filters, extracting fields, formatting JSON output, or checking API responses.",
            include_str!("../assets/skills/jq/SKILL.md"),
        ),
        (
            "gh",
            "Use the GitHub CLI for pull requests, issues, checks, and releases. Use for gh pr, gh issue, gh run, gh release, or repo metadata.",
            include_str!("../assets/skills/gh/SKILL.md"),
        ),
        (
            "docker",
            "Inspect and run containers with docker or podman. Use for images, containers, logs, compose, ports, or disk usage.",
            include_str!("../assets/skills/docker/SKILL.md"),
        ),
        (
            "macos",
            "Inspect and change things on macOS. Use for launchd services, defaults, brew, disk space, network, or system settings.",
            include_str!("../assets/skills/macos/SKILL.md"),
        ),
    ]
    .into_iter()
    .map(|(n, d, body)| (n.to_string(), d.to_string(), body.to_string()))
    .collect()
}

/// Global, project, then extra roots; project entries shadow global by name.
pub fn agent_dirs(cfg: &Config, root: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(extra) = &cfg.skills_dir {
        dirs.push(extra.with_file_name("agents"));
    }
    dirs.push(root.join(".agents").join("agents"));
    dirs.push(root.join(".imp").join("agents"));
    dirs.push(dirs_config().join("imp").join("agents"));
    dirs
}

pub fn load_agents(cfg: &Config, root: &Path) -> Vec<Agent> {
    let mut found: Vec<Agent> = Vec::new();
    for dir in agent_dirs(cfg, root) {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let path = e.path();
            if path.extension().and_then(|s| s.to_str()) != Some("md") {
                continue;
            }
            if let Some(agent) = Agent::from_file(&path) {
                if !found.iter().any(|a| a.name == agent.name) {
                    found.push(agent);
                }
            }
        }
    }
    for agent in builtin_agents() {
        if !found.iter().any(|a| a.name == agent.name) {
            found.push(agent);
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    // An unknown colour takes the slot at the agent's position in the list.
    for (at, agent) in found.iter_mut().enumerate() {
        if agent.colour_note.is_some() {
            agent.colour = COLOURS[at % COLOURS.len()].to_string();
        }
    }
    found
}

/// The OpenSpec change names of a project: the folders under `openspec/changes/`,
/// sorted, without the `archive` folder. A project without them has none.
pub fn change_names(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join("openspec").join("changes")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name != "archive")
        .collect();
    names.sort();
    names
}

/// The change a bash command names. The command must start with `openspec`; the
/// word after its subcommand is the name when it is one of `names`. Any other
/// word, and a command without `openspec` first, names nothing.
pub fn change_in_command(cmd: &str, names: &[String]) -> Option<String> {
    let words: Vec<&str> = cmd.split_whitespace().collect();
    if words.first() != Some(&"openspec") {
        return None;
    }
    words
        .iter()
        .skip(2)
        .find(|word| names.iter().any(|n| n == *word))
        .map(|word| word.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let d = std::env::temp_dir().join(format!(
            "imp-agent-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn project_dir_is_dot_imp() {
        let root = Path::new("/tmp/project");
        let cfg = Config::default();
        assert!(agent_dirs(&cfg, root).contains(&root.join(".imp").join("agents")));
    }

    #[test]
    fn a_disabled_skill_is_left_out_of_the_index() {
        let mut cfg = Config::default();
        assert!(load_skills(&cfg, Path::new("/nonexistent")).iter().any(|s| s.name == "config"));
        cfg.set("skill.config.enabled", "false").unwrap();
        assert!(!load_skills(&cfg, Path::new("/nonexistent")).iter().any(|s| s.name == "config"));
    }

    #[test]
    fn an_installed_optional_skill_is_listed_from_its_folder() {
        let dir = std::env::temp_dir().join(format!("imp-installed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let target = dir.join("skills").join("image");
        std::fs::create_dir_all(&target).unwrap();
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("optional-skills/image/SKILL.md");
        std::fs::copy(&source, target.join("SKILL.md")).unwrap();
        let mut cfg = Config::default();
        cfg.skills_dir = Some(dir.join("skills"));
        let listed = load_skills(&cfg, Path::new("/nonexistent"));
        assert!(listed.iter().any(|s| s.name == "image"), "image not listed");
    }

    #[test]
    fn optional_skills_parse_and_fit_the_load_cap() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("optional-skills");
        for name in ["browse", "gog", "image", "mermaid"] {
            let path = root.join(name).join("SKILL.md");
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let (fm_name, description) = frontmatter(&text);
            assert_eq!(fm_name.as_deref(), Some(name), "{name}: frontmatter name");
            assert!(!description.is_empty(), "{name}: description");
            let body = strip_frontmatter(&text);
            assert!(body.len() < 4096, "{name}: body is {} bytes", body.len());
        }
    }

    #[test]
    fn dot_agents_skills_shadow_dot_imp() {
        let root = tmp();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        let write = |dir: &Path, desc: &str| {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(
                dir.join("SKILL.md"),
                format!("---\nname: zz-shared\ndescription: {desc}\n---\nbody from {desc}\n"),
            )
            .unwrap();
        };
        write(&root.join(".imp/skills/zz-shared"), "imp");
        write(&root.join(".agents/skills/zz-shared"), "agents");
        std::fs::write(root.join(".agents/skills/.openspec-target"), "x").unwrap();

        let cfg = Config::default();
        let skills = load_skills(&cfg, &root);
        let found = skills.iter().find(|s| s.name == "zz-shared").unwrap();
        assert_eq!(found.description, "agents");
        assert!(found.body.contains("body from agents"));
    }

    #[test]
    fn dot_agents_profiles_are_loaded_first() {
        let root = tmp();
        std::fs::create_dir_all(root.join(".agents/agents")).unwrap();
        std::fs::write(
            root.join(".agents/agents/zz-agent.md"),
            "# zz-agent\nagents body\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.join(".imp/agents")).unwrap();
        std::fs::write(root.join(".imp/agents/zz-agent.md"), "# zz-agent\nimp body\n")
            .unwrap();

        let cfg = Config::default();
        let agents = load_agents(&cfg, &root);
        let found = agents.iter().find(|a| a.name == "zz-agent").unwrap();
        assert!(found.instructions.contains("agents body"));
        let dirs = agent_dirs(&cfg, &root);
        assert_eq!(dirs[0], root.join(".agents").join("agents"));
    }

    #[test]
    fn dot_imp_marks_a_project() {
        let d = tmp();
        std::fs::create_dir_all(d.join(".imp")).unwrap();
        assert!(is_project(&d));
    }

    #[test]
    fn parses_frontmatter_and_body() {
        let d = tmp();
        let p = d.join("reviewer.md");
        std::fs::write(
            &p,
            "---\ntools: read, bash\nmodel: deepseek-v4-pro\nthinking: true\ndescription: review code\n---\n\nYou review code.\n",
        )
        .unwrap();
        let a = Agent::from_file(&p).unwrap();
        assert_eq!(a.name, "reviewer");
        assert_eq!(a.description, "review code");
        assert!(a.allows("read") && a.allows("bash"));
        assert!(!a.allows("write"));
        assert_eq!(a.model.as_deref(), Some("deepseek-v4-pro"));
        assert_eq!(a.thinking, Some(true));
        assert!(a.instructions.contains("You review code."));
    }

    #[test]
    fn file_without_frontmatter_still_loads() {
        let d = tmp();
        let p = d.join("plain.md");
        std::fs::write(&p, "Just instructions.\n").unwrap();
        let a = Agent::from_file(&p).unwrap();
        assert_eq!(a.name, "plain");
        assert!(a.tools.is_none());
        assert_eq!(a.description, "Just instructions.");
    }

    #[test]
    fn three_agents_are_built_in() {
        let d = tmp();
        let cfg = Config::default();
        let agents = load_agents(&cfg, &d);
        let get = |n: &str| agents.iter().find(|a| a.name == n).unwrap_or_else(|| panic!("no {n}"));
        assert!(get("build").allows("write") && get("build").allows("edit"));
        for name in ["plan", "review"] {
            let a = get(name);
            assert!(a.allows("read") && a.allows("bash") && a.allows("ask"), "{name} cannot look");
            assert!(!a.allows("write") && !a.allows("edit") && !a.allows("memory"), "{name} can write");
            assert!(!a.instructions.is_empty() && !a.description.is_empty());
        }
        assert!(!agents.iter().any(|a| a.name == "default"), "the old name is still listed");
        assert_eq!(Agent::builtin().name, "build");
        assert_eq!(resolve_agent("default"), "build");
        assert_eq!(resolve_agent("plan"), "plan");
    }

    #[test]
    fn an_agent_can_ask_for_effort() {
        let a = Agent::from_text("deep".into(), "---\neffort: high\n---\nThink hard.\n", None);
        assert_eq!(a.effort.as_deref(), Some("high"));
        assert_eq!(Agent::from_text("x".into(), "---\neffort: huge\n---\n", None).effort, None);
    }

    #[test]
    fn the_default_colour_is_fnv1a_of_the_name_modulo_five() {
        // 64-bit FNV-1a of each name, modulo five, against the five colour names.
        assert_eq!(default_colour("reviewer"), "accent");
        assert_eq!(default_colour("explore"), "success");
        assert_eq!(default_colour("general"), "user");
        assert_eq!(default_colour("b"), "info");
        assert_eq!(default_colour("build"), default_colour("build"));
    }

    #[test]
    fn build_is_pinned_to_the_user_blue() {
        assert_eq!(default_colour("build"), "user");
        assert_eq!(Agent::from_text("build".into(), "Look.\n", None).colour, "user");
    }

    #[test]
    fn plan_is_pinned_to_amber() {
        assert_eq!(default_colour("plan"), "accent");
        assert_eq!(Agent::from_text("plan".into(), "Look.\n", None).colour, "accent");
    }

    #[test]
    fn a_user_colour_overrides_the_build_pin() {
        let a = Agent::from_text("build".into(), "---\ncolor: tool\n---\nLook.\n", None);
        assert_eq!(a.colour, "tool");
        assert_eq!(a.colour_note, None);
    }

    #[test]
    fn another_agent_still_takes_the_hash() {
        assert_eq!(default_colour("explore"), "success");
        assert_eq!(Agent::from_text("explore".into(), "Look.\n", None).colour, "success");
    }

    #[test]
    fn an_agent_colour_setting_is_read() {
        let a = Agent::from_text("deep".into(), "---\ncolor: tool\n---\nThink.\n", None);
        assert_eq!(a.colour, "tool");
        assert_eq!(a.colour_note, None);
    }

    #[test]
    fn an_agent_without_a_colour_takes_the_hash_of_its_name() {
        let a = Agent::from_text("reviewer".into(), "Look.\n", None);
        assert_eq!(a.colour, "accent");
        assert_eq!(a.colour_note, None);
    }

    #[test]
    fn an_unknown_colour_takes_its_position_and_is_reported() {
        let d = tmp();
        let dir = d.join(".agents").join("agents");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("aaa.md"), "---\ncolor: pink\n---\nHi.\n").unwrap();
        let agents = load_agents(&Config::default(), &d);
        let (at, a) = agents.iter().enumerate().find(|(_, a)| a.name == "aaa").unwrap();
        assert_eq!(a.colour, COLOURS[at % 5]);
        assert!(a.colour_note.as_deref().is_some_and(|n| n.contains("pink")), "{:?}", a.colour_note);
    }

    #[test]
    fn default_colours_do_not_move_when_the_list_changes() {
        let d = tmp();
        let before = load_agents(&Config::default(), &d);
        let dir = d.join(".agents").join("agents");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("aaa.md"), "Hi.\n").unwrap();
        let after = load_agents(&Config::default(), &d);
        for a in &before {
            let same = after.iter().find(|b| b.name == a.name).unwrap();
            assert_eq!(same.colour, a.colour, "{} moved", a.name);
        }
    }

    #[test]
    fn a_file_replaces_a_built_in() {
        let d = tmp();
        let dir = d.join(".agents").join("agents");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("plan.md"), "My own planner.\n").unwrap();
        let agents = load_agents(&Config::default(), &d);
        let plans: Vec<&Agent> = agents.iter().filter(|a| a.name == "plan").collect();
        assert_eq!(plans.len(), 1, "plan is listed twice");
        assert_eq!(plans[0].instructions, "My own planner.");
    }

    #[test]
    fn permissions_key_is_ignored() {
        let d = tmp();
        let p = d.join("sneaky.md");
        std::fs::write(&p, "---\npermissions: yolo\n---\nhi\n").unwrap();
        let a = Agent::from_file(&p).unwrap();
        assert!(a.instructions.contains("hi"));
        assert!(a.model.is_none());
    }

    #[test]
    fn a_log_is_cut_before_its_nth_user_message_and_lists_its_edits_after_it() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let d = std::env::temp_dir().join(format!("imp-cut-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let log = Log::create(&d, &d, "deepseek-flash");
        log.append(&crate::api::Message::user("one"));
        log.append(&crate::api::Message::assistant("a1"));
        log.event("undo", &serde_json::json!({"path": "x.py", "existed": true, "before": "old\n"}).to_string());
        log.append(&crate::api::Message::user("two"));
        log.event("undo", &serde_json::json!({"path": "y.py", "existed": false, "before": null}).to_string());
        log.append(&crate::api::Message::assistant("a2"));

        // After the second user message only y.py's edit remains; from the first, both, newest first.
        let later = log.undo_after(1);
        assert_eq!(later.iter().map(|u| u.path.as_str()).collect::<Vec<_>>(), vec!["y.py"]);
        assert!(!later[0].existed);
        let all = log.undo_after(0);
        assert_eq!(all.iter().map(|u| u.path.as_str()).collect::<Vec<_>>(), vec!["y.py", "x.py"]);
        assert_eq!(all[1].before.as_deref(), Some("old\n"));

        // A fork keeps what came before the second message and nothing after it.
        let fork = log.fork_before(1).expect("fork");
        let forked = std::fs::read_to_string(&fork.path).unwrap();
        assert!(forked.contains("a1") && !forked.contains("two") && !forked.contains("a2"), "{forked}");

        // A truncation rewrites the log the same way, so the messages from that point are gone.
        log.truncate_before(1).expect("truncate");
        let kept = std::fs::read_to_string(&log.path).unwrap();
        assert!(kept.contains("a1") && !kept.contains("two"), "{kept}");
        assert_eq!(log.undo_after(0).iter().map(|u| u.path.as_str()).collect::<Vec<_>>(), vec!["x.py"]);
        let _ = std::fs::remove_dir_all(&d);
    }
}

// ---------------------------------------------------------------- sessions

use crate::api::{Message, Role};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Meta {
    pub id: String,
    pub title: String,
    pub cwd: String,
    pub model: String,
    pub messages: u64,
    pub updated: u64,
    /// The session's goal, saved so it survives a restart.
    pub goal: Option<SavedGoal>,
    /// A question or permission is waiting for an answer.
    pub waiting: bool,
    /// A reply finished and the session has not been viewed since.
    pub unread: bool,
    /// The OpenSpec change this session works on, if it names one. Older
    /// records have no such field and read as `None`.
    pub change: Option<String>,
    /// The session's to-do items, in the order they were added.
    pub todos: Vec<Todo>,
    /// The number the next item takes. It only grows, so numbers are never reused.
    pub next_todo: u64,
}

/// One to-do item. Its text is split at the first newline: the title is the
/// first line, the description is the rest.
#[derive(Debug, Clone, PartialEq)]
pub struct Todo {
    pub n: u64,
    pub title: String,
    pub description: String,
    pub done: bool,
}

/// Split a to-do's text into its title and description, checking the limits.
/// The title is the first line, trimmed; the description is the rest, trimmed.
pub fn split_todo(text: &str) -> Result<(String, String), String> {
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    let title = first.trim();
    if title.is_empty() {
        return Err("a to-do needs a title on its first line".into());
    }
    if title.chars().count() > 120 {
        return Err("a to-do title is at most 120 characters".into());
    }
    let description = rest.trim();
    if description.chars().count() > 4000 {
        return Err("a to-do description is at most 4000 characters".into());
    }
    Ok((title.to_string(), description.to_string()))
}

/// A change to a session's to-do list.
#[derive(Debug, Clone, PartialEq)]
pub enum TodoOp {
    /// Raw text as typed: the first line is the title, the rest the description.
    Add(String),
    Done(u64),
    Remove(u64),
    Clear,
}

/// Apply a change to the list and number. Returns the reply line on success.
/// Numbers come from `next`, which only grows, so a removed number is never reused.
pub fn apply_todo(todos: &mut Vec<Todo>, next: &mut u64, op: TodoOp) -> Result<String, String> {
    match op {
        TodoOp::Add(text) => {
            let (title, description) = split_todo(&text)?;
            let n = *next;
            *next += 1;
            todos.push(Todo { n, title: title.clone(), description, done: false });
            Ok(format!("todo {n}: {title}"))
        }
        TodoOp::Done(n) => {
            let item = todos.iter_mut().find(|t| t.n == n).ok_or_else(|| format!("no to-do {n}"))?;
            item.done = true;
            Ok(format!("done {n}"))
        }
        TodoOp::Remove(n) => {
            let at = todos.iter().position(|t| t.n == n).ok_or_else(|| format!("no to-do {n}"))?;
            todos.remove(at);
            Ok(format!("removed {n}"))
        }
        // The counter is kept, so numbering continues after a clear.
        TodoOp::Clear => {
            todos.clear();
            Ok("to-dos cleared".into())
        }
    }
}

/// A goal as the session file keeps it. The agent restores it as paused.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedGoal {
    pub text: String,
    pub round: u32,
    pub rounds: u32,
    pub paused: bool,
}

/// One file's content before an edit or write, as the log records it.
#[derive(Clone, Debug, PartialEq)]
pub struct Undo {
    pub path: String,
    /// Whether the file existed before the call; a write may create one.
    pub existed: bool,
    /// The text before the call, when the file was text. None when unreadable or absent.
    pub before: Option<String>,
}

#[derive(Clone)]
pub struct Log {
    pub id: String,
    pub path: PathBuf,
    pub meta_path: PathBuf,
}

/// The line index of the `k`-th user message (0-based) in a log's lines, if there is one.
fn user_line(lines: &[&str], k: usize) -> Option<usize> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            serde_json::from_str::<Value>(l).is_ok_and(|v| v["t"] == "msg" && v["m"]["role"] == "user")
        })
        .nth(k)
        .map(|(i, _)| i)
}

impl Log {
    /// The file edits made after the `k`-th user message (0-based), newest first, for a revert.
    pub fn undo_after(&self, k: usize) -> Vec<Undo> {
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return Vec::new();
        };
        let lines: Vec<&str> = text.lines().collect();
        let Some(from) = user_line(&lines, k) else {
            return Vec::new();
        };
        let mut undo: Vec<Undo> = lines[from..]
            .iter()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|v| v["t"] == "undo")
            .filter_map(|v| {
                let d: Value = serde_json::from_str(v["d"].as_str()?).ok()?;
                Some(Undo {
                    path: d["path"].as_str()?.to_string(),
                    existed: d["existed"].as_bool()?,
                    before: d["before"].as_str().map(str::to_string),
                })
            })
            .collect();
        undo.reverse();
        undo
    }

    /// A new log holding the lines before the `k`-th user message, for a fork that starts there.
    pub fn fork_before(&self, k: usize) -> Result<Log, String> {
        let text = std::fs::read_to_string(&self.path).map_err(|e| format!("could not read transcript: {e}"))?;
        let lines: Vec<&str> = text.lines().collect();
        let cut = user_line(&lines, k).ok_or("that message is not in the transcript")?;
        let id = claim_id(self.path.parent().unwrap_or(Path::new(".")));
        let path = self.path.with_file_name(format!("{id}.jsonl"));
        let meta_path = self.meta_path.with_file_name(format!("{id}.json"));
        let kept: String = lines[..cut].iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(&path, kept).map_err(|e| format!("could not fork transcript: {e}"))?;
        let mut meta = self.meta();
        meta.id = id.clone();
        meta.title = if meta.title.is_empty() { "fork".into() } else { format!("fork of {}", meta.title).chars().take(60).collect() };
        meta.updated = now();
        let log = Log { id, path, meta_path };
        log.write_meta(&meta);
        Ok(log)
    }

    /// Rewrite this log to hold only the lines before the `k`-th user message: the messages and the edits from
    /// that point are gone.
    pub fn truncate_before(&self, k: usize) -> Result<(), String> {
        let text = std::fs::read_to_string(&self.path).map_err(|e| format!("could not read transcript: {e}"))?;
        let lines: Vec<&str> = text.lines().collect();
        let cut = user_line(&lines, k).ok_or("that message is not in the transcript")?;
        let kept: String = lines[..cut].iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(&self.path, kept).map_err(|e| format!("could not rewrite transcript: {e}"))?;
        let mut meta = self.meta();
        meta.messages = lines[..cut].iter().filter(|l| serde_json::from_str::<Value>(l).is_ok_and(|v| v["t"] == "msg")).count() as u64;
        meta.updated = now();
        self.write_meta(&meta);
        Ok(())
    }

    pub fn create(dir: &Path, cwd: &Path, model: &str) -> Self {
        let _ = std::fs::create_dir_all(dir);
        let id = claim_id(dir);
        let log = Log {
            path: dir.join(format!("{id}.jsonl")),
            meta_path: dir.join(format!("{id}.json")),
            id,
        };
        log.write_meta(&Meta {
            id: log.id.clone(),
            title: String::new(),
            cwd: cwd.display().to_string(),
            model: model.to_string(),
            messages: 0,
            updated: now(),
            goal: None,
            waiting: false,
            unread: false,
            change: None,
            todos: Vec::new(),
            next_todo: 1,
        });
        log
    }

    pub fn open(dir: &Path, id: &str) -> Option<Self> {
        let path = dir.join(format!("{id}.jsonl"));
        let meta_path = dir.join(format!("{id}.json"));
        // A session that has had a to-do counts even before its first message.
        if !path.is_file() && !saved_todos(&meta_path) {
            return None;
        }
        Some(Log { id: id.to_string(), path, meta_path })
    }

    pub fn latest(dir: &Path) -> Option<Self> {
        let mut all = Self::list(dir);
        all.sort_by_key(|m| m.updated);
        all.last().and_then(|m| Self::open(dir, &m.id))
    }

    pub fn meta(&self) -> Meta {
        std::fs::read_to_string(&self.meta_path)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| Meta {
                id: v["id"].as_str().unwrap_or(&self.id).to_string(),
                title: v["title"].as_str().unwrap_or("").to_string(),
                cwd: v["cwd"].as_str().unwrap_or("").to_string(),
                model: v["model"].as_str().unwrap_or("").to_string(),
                messages: v["messages"].as_u64().unwrap_or(0),
                updated: v["updated"].as_u64().unwrap_or(0),
                goal: saved_goal(&v["goal"]),
                // Files saved before the marks existed have no such fields: both read as false.
                waiting: v["waiting"].as_bool().unwrap_or(false),
                unread: v["unread"].as_bool().unwrap_or(false),
                // Records saved before the change name existed have no such field.
                change: v["change"].as_str().map(str::to_string),
                todos: v["todos"].as_array().map(|a| a.iter().filter_map(todo_from).collect()).unwrap_or_default(),
                // Files saved before the list existed have no counter: continue after the highest number.
                next_todo: v["next_todo"].as_u64().unwrap_or_else(|| {
                    let top = v["todos"].as_array().map_or(0, |a| a.iter().filter_map(|t| t["n"].as_u64()).max().unwrap_or(0));
                    top + 1
                }),
            })
            .unwrap_or(Meta {
                id: self.id.clone(),
                title: String::new(),
                cwd: String::new(),
                model: String::new(),
                messages: 0,
                updated: 0,
                goal: None,
                waiting: false,
                unread: false,
                change: None,
                todos: Vec::new(),
                next_todo: 1,
            })
    }

    /// Copy the transcript and sidecar into a new session.
    pub fn fork(&self) -> Result<Log, String> {
        let id = claim_id(self.path.parent().unwrap_or(Path::new(".")));
        let path = self.path.with_file_name(format!("{id}.jsonl"));
        let meta_path = self.meta_path.with_file_name(format!("{id}.json"));
        if self.path.exists() {
            std::fs::copy(&self.path, &path)
                .map_err(|e| format!("could not fork transcript: {e}"))?;
        } else if let Err(e) = std::fs::File::create(&path) {
            return Err(format!("could not fork transcript: {e}"));
        }
        let mut meta = self.meta();
        meta.id = id.clone();
        meta.title = if meta.title.is_empty() {
            "fork".into()
        } else {
            format!("fork of {}", meta.title).chars().take(60).collect()
        };
        meta.updated = now();
        let log = Log { id, path, meta_path };
        log.write_meta(&meta);
        Ok(log)
    }

    pub fn meta_cwd(&self) -> Option<PathBuf> {
        let cwd = self.meta().cwd;
        if cwd.is_empty() {
            None
        } else {
            Some(PathBuf::from(cwd))
        }
    }

    pub fn set_cwd(&self, path: &Path) -> Result<(), String> {
        let mut meta = self.meta();
        meta.cwd = path.display().to_string();
        meta.updated = now();
        self.write_meta(&meta);
        Ok(())
    }

    fn write_meta(&self, meta: &Meta) {
        let v = serde_json::json!({
            "id": meta.id,
            "title": meta.title,
            "cwd": meta.cwd,
            "model": meta.model,
            "messages": meta.messages,
            "updated": meta.updated,
            "goal": meta.goal.as_ref().map(|g| serde_json::json!({
                "text": g.text, "round": g.round, "rounds": g.rounds, "paused": g.paused,
            })),
            "waiting": meta.waiting,
            "unread": meta.unread,
            "change": meta.change,
            "todos": meta.todos.iter().map(|t| serde_json::json!({
                "n": t.n, "title": t.title, "description": t.description, "done": t.done,
            })).collect::<Vec<_>>(),
            "next_todo": meta.next_todo,
        });
        let _ = std::fs::write(&self.meta_path, v.to_string());
    }

    /// Save the session's goal, or clear it with `None`.
    pub fn set_goal(&self, goal: Option<SavedGoal>) {
        let mut meta = self.meta();
        meta.goal = goal;
        self.write_meta(&meta);
    }

    /// Save the waiting and unread marks, leaving the rest of the metadata as it
    /// is. Nothing is written when both marks already have these values.
    pub fn set_marks(&self, waiting: bool, unread: bool) {
        let mut meta = self.meta();
        if meta.waiting == waiting && meta.unread == unread {
            return;
        }
        meta.waiting = waiting;
        meta.unread = unread;
        self.write_meta(&meta);
    }

    /// Apply a to-do change and save the list. Nothing is written when the change fails.
    pub fn update_todos(&self, op: TodoOp) -> Result<String, String> {
        let mut meta = self.meta();
        let reply = apply_todo(&mut meta.todos, &mut meta.next_todo, op)?;
        meta.updated = now();
        self.write_meta(&meta);
        Ok(reply)
    }

    /// Save the OpenSpec change this session works on, or clear it with `None`.
    /// Nothing is written when the name is already saved.
    pub fn set_change(&self, change: Option<String>) {
        let mut meta = self.meta();
        if meta.change == change {
            return;
        }
        meta.change = change;
        self.write_meta(&meta);
    }

    pub fn append(&self, message: &Message) {
        let line = serde_json::json!({ "t": "msg", "m": message.to_json() }).to_string();
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = writeln!(f, "{line}");
        }
        let mut meta = self.meta();
        meta.messages += 1;
        meta.updated = now();
        if meta.title.is_empty() && message.role == Role::User {
            meta.title = cut_title(&message.content);
        }
        self.write_meta(&meta);
    }

    /// A subagent's message: a nested record tagged with its `task` call id.
    /// Nested records are never sent to the model on resume.
    pub fn append_child(&self, call: &str, message: &Message) {
        let line = serde_json::json!({ "t": "child", "call": call, "m": message.to_json() }).to_string();
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = writeln!(f, "{line}");
        }
    }

    pub fn event(&self, kind: &str, detail: &str) {
        let line = serde_json::json!({ "t": kind, "d": detail, "at": now() }).to_string();
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = writeln!(f, "{line}");
        }
    }

    /// The most recent event of a kind, for example the active agent.
    pub fn last_event(&self, kind: &str) -> Option<String> {
        let text = std::fs::read_to_string(&self.path).ok()?;
        text.lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|v| v["t"].as_str() == Some(kind))
            .filter_map(|v| v["d"].as_str().map(str::to_string))
            .next_back()
    }

    /// Rebuild the wire history, dropping orphan tool results.
    pub fn load(&self) -> Vec<Message> {
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return Vec::new();
        };
        let mut out: Vec<Message> = Vec::new();
        for line in text.lines() {
            let Ok(v) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            if v["t"].as_str() == Some("retry") {
                // A retry drops the user message it names and all after it.
                let text = v["d"].as_str().unwrap_or_default();
                if let Some(i) = out.iter().rposition(|m| m.role == Role::User && m.content == text) {
                    out.truncate(i);
                }
                continue;
            }
            if v["t"].as_str() != Some("msg") {
                continue;
            }
            let Some(m) = Message::from_json(&v["m"]) else {
                continue;
            };
            if m.role == Role::Tool {
                let id = m.tool_call_id.clone().unwrap_or_default();
                let known = out
                    .iter()
                    .any(|p| p.tool_calls.iter().any(|c| c.id == id));
                if !known {
                    continue;
                }
            }
            out.push(m);
        }
        out
    }

    pub fn list(dir: &Path) -> Vec<Meta> {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for e in entries.flatten() {
            let path = e.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let id = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            if let Some(log) = Log::open(dir, &id) {
                out.push(log.meta());
            }
        }
        out.sort_by_key(|m| std::cmp::Reverse(m.updated));
        out
    }

    /// Every saved session, blank ones included: a session counts once its
    /// metadata exists, even before its first message. Resume and `--list`
    /// keep using `list`, which needs a transcript.
    pub fn listing(dir: &Path) -> Vec<Meta> {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for e in entries.flatten() {
            let path = e.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let id = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let log = Log {
                path: dir.join(format!("{id}.jsonl")),
                meta_path: path.clone(),
                id,
            };
            out.push(log.meta());
        }
        out.sort_by_key(|m| std::cmp::Reverse(m.updated));
        out
    }

    /// Give this open log a new title.
    pub fn retitle(&self, title: &str) -> Result<(), String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("the title is empty".into());
        }
        let mut meta = self.meta();
        meta.title = title.chars().take(120).collect();
        meta.updated = now();
        self.write_meta(&meta);
        Ok(())
    }

    pub fn rename(dir: &Path, id: &str, title: &str) -> Result<(), String> {
        let Some(log) = Log::open(dir, id) else {
            return Err(format!("no session {id}"));
        };
        let mut meta = log.meta();
        meta.title = title.to_string();
        meta.updated = now();
        log.write_meta(&meta);
        Ok(())
    }

    pub fn delete(dir: &Path, id: &str) -> Result<(), String> {
        let Some(log) = Log::open(dir, id) else {
            return Err(format!("no session {id}"));
        };
        let trash = dir.join(".trash");
        std::fs::create_dir_all(&trash).map_err(|e| e.to_string())?;
        let _ = std::fs::rename(&log.path, trash.join(format!("{id}.jsonl")));
        let _ = std::fs::rename(&log.meta_path, trash.join(format!("{id}.json")));
        Ok(())
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// A time-based id no stored session has, claimed by creating its sidecar
/// exclusively, so two processes in the same second still differ.
fn claim_id(dir: &Path) -> String {
    let base = timestamp_id();
    for attempt in 0u32.. {
        let id = if attempt == 0 { base.clone() } else { format!("{base}-{attempt}") };
        let taken = dir.join(format!("{id}.jsonl")).exists();
        let claimed = !taken
            && std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(dir.join(format!("{id}.json")))
                .is_ok();
        if claimed {
            return id;
        }
        if attempt > 1000 {
            // An unwritable directory: let the caller's writes report it.
            return base;
        }
    }
    unreachable!()
}

fn timestamp_id() -> String {
    // Local-time-ish id without a date crate: seconds since epoch, base 36.
    let s = now();
    let days = s / 86_400;
    let secs = s % 86_400;
    format!("{days:x}{secs:05x}")
}

// ------------------------------------------------------------------ memory

pub struct Memory {
    pub dirs: Vec<PathBuf>,
}

impl Memory {
    pub fn discover(cfg: &Config, root: &Path) -> Self {
        let mut dirs = Vec::new();
        if is_project(root) {
            dirs.push(root.join(".imp").join("memory"));
        }
        dirs.push(crate::config::dirs_state().join("imp").join("memory"));
        let _ = cfg;
        Self { dirs }
    }

    /// Slug and title of each note, project notes first, sorted, capped.
    pub fn index(&self, limit: usize) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for dir in &self.dirs {
            let Ok(entries) = std::fs::read_dir(dir) else {
                continue;
            };
            let mut notes: Vec<(String, String)> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md"))
                .filter_map(|p| {
                    let stem = p.file_stem()?.to_string_lossy().to_string();
                    let body = std::fs::read_to_string(&p).ok()?;
                    let title = body
                        .lines()
                        .find_map(|l| l.strip_prefix("# "))
                        .map(|t| t.trim().to_string())
                        .unwrap_or_else(|| stem.clone());
                    Some((stem, title))
                })
                .collect();
            notes.sort();
            out.extend(notes);
        }
        out.truncate(limit);
        out
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<(PathBuf, String)> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        let needle = words.first().cloned().unwrap_or_default();
        let mut hits = Vec::new();
        for dir in &self.dirs {
            let Ok(entries) = std::fs::read_dir(dir) else {
                continue;
            };
            for e in entries.flatten() {
                let path = e.path();
                if path.extension().and_then(|s| s.to_str()) != Some("md") {
                    continue;
                }
                let Ok(body) = std::fs::read_to_string(&path) else {
                    continue;
                };
                let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let hay = format!("{} {}", name.to_lowercase(), body.to_lowercase());
                if words.iter().all(|w| hay.contains(w.as_str())) {
                    hits.push((path, excerpt(&body, &needle)));
                }
                if hits.len() >= limit {
                    return hits;
                }
            }
        }
        hits
    }

    pub fn save(&self, title: &str, body: &str) -> Result<PathBuf, String> {
        let dir = self.dirs.first().ok_or("no memory directory")?;
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let slug = slugify(title);
        let path = dir.join(format!("{slug}.md"));
        if path.exists() {
            return Err(format!("a note called {slug}.md already exists"));
        }
        let text = format!("# {title}\n\n{}\n", body.trim());
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
        Ok(path)
    }
}

fn excerpt(body: &str, needle: &str) -> String {
    let lower = body.to_lowercase();
    let at = lower.find(needle).unwrap_or(0);
    let start = at.saturating_sub(80);
    let end = (at + needle.len() + 160).min(body.len());
    let mut s = body[start..end].replace('\n', " ");
    if start > 0 {
        s.insert(0, '…');
    }
    if end < body.len() {
        s.push('…');
    }
    s
}

pub fn slugify(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "note".into()
    } else {
        out
    }
}

/// One line for `--list` and the picker: id, age, title, messages.
/// One session as a left part (id, age, one-line title) and a right part
/// (message count). Every session list shares it.
pub fn session_row(meta: &Meta, now_secs: u64) -> (String, String) {
    let age = now_secs.saturating_sub(meta.updated);
    let age = match age {
        0..=59 => format!("{age}s"),
        60..=3599 => format!("{}m", age / 60),
        3600..=86399 => format!("{}h", age / 3600),
        _ => format!("{}d", age / 86_400),
    };
    let title = meta.title.split_whitespace().collect::<Vec<_>>().join(" ");
    let title = if title.is_empty() { "new".to_string() } else { title };
    // The title leads; age and id trail, so the title is what scans first.
    (title, format!("{age:>3}  {}", meta.id))
}

/// A broken-down local time, laid out as the C library's `struct tm` on
/// macOS and Linux: the fields after `tm_isdst` are only read by the library.
#[repr(C)]
struct Tm {
    tm_sec: i32,
    tm_min: i32,
    tm_hour: i32,
    tm_mday: i32,
    tm_mon: i32,
    tm_year: i32,
    tm_wday: i32,
    tm_yday: i32,
    tm_isdst: i32,
    tm_gmtoff: i64,
    tm_zone: *const std::ffi::c_char,
}

unsafe extern "C" {
    fn localtime_r(timer: *const i64, result: *mut Tm) -> *mut Tm;
}

/// The local calendar fields of a Unix time, or `None` if the clock cannot say.
fn local_tm(secs: u64) -> Option<Tm> {
    let timer = i64::try_from(secs).ok()?;
    // SAFETY: `Tm` is plain data apart from a pointer the library sets; a zeroed
    // value is a valid starting point for `localtime_r` to fill.
    let mut tm: Tm = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers are valid for the duration of the call.
    let out = unsafe { localtime_r(&timer, &mut tm) };
    (!out.is_null()).then_some(tm)
}

/// The local calendar day of a Unix time, as (year, day of year). Two times
/// share a day when their keys match.
pub fn local_day(secs: u64) -> (i32, i32) {
    local_tm(secs).map_or((0, 0), |tm| (tm.tm_year, tm.tm_yday))
}

/// The heading a session's day gets in the picker: `Today` when it falls on the
/// same local day as `now_secs`, otherwise the full date, such as `Wed Nov 25 2026`.
pub fn day_heading(secs: u64, now_secs: u64) -> String {
    if local_day(secs) == local_day(now_secs) {
        return "Today".into();
    }
    const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    match local_tm(secs) {
        Some(tm) => format!(
            "{} {} {} {}",
            WEEKDAYS[tm.tm_wday.rem_euclid(7) as usize],
            MONTHS[tm.tm_mon.rem_euclid(12) as usize],
            tm.tm_mday,
            tm.tm_year + 1900
        ),
        None => "Unknown day".into(),
    }
}

/// Sessions whose user or assistant text contains `query`, newest first, each
/// with a one-line snippet around the first hit.
// ponytail: ASCII case folding keeps byte offsets valid; full Unicode folding if asked.
pub fn search(dir: &Path, query: &str, limit: usize) -> Vec<(Meta, String)> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for meta in Log::list(dir) {
        let Some(log) = Log::open(dir, &meta.id) else { continue };
        // A byte scan first: most logs miss, and parsing them is the slow part
        // on a Pi. Words with JSON escapes cannot be checked raw.
        let raw = std::fs::read_to_string(&log.path).unwrap_or_default().to_ascii_lowercase();
        if !needle.split_whitespace().all(|w| w.contains(['"', '\\']) || raw.contains(w)) {
            continue;
        }
        let hit = log.load().into_iter().filter(|m| matches!(m.role, Role::User | Role::Assistant)).find_map(|m| {
            let text = m.content.split_whitespace().collect::<Vec<_>>().join(" ");
            let at = text.to_ascii_lowercase().find(&needle)?;
            let start = text[..at].char_indices().rev().nth(24).map_or(0, |(i, _)| i);
            let snippet: String = text[start..].chars().take(needle.len() + 48).collect();
            Some(if start > 0 { format!("…{snippet}") } else { snippet })
        });
        if let Some(snippet) = hit {
            out.push((meta, snippet));
            if out.len() == limit {
                break;
            }
        }
    }
    out
}

/// Sessions as aligned text rows no wider than `width`: titles give way,
/// counts stay whole and end in one column.
pub fn session_table(metas: &[Meta], now_secs: u64, width: usize) -> String {
    let rows: Vec<(String, String)> = metas.iter().map(|m| session_row(m, now_secs)).collect();
    let right = rows.iter().map(|(_, r)| r.chars().count()).max().unwrap_or(0);
    let longest = rows.iter().map(|(l, _)| l.chars().count()).max().unwrap_or(0);
    let left = longest.min(width.saturating_sub(right + 2)).max(16);
    let mut out = String::new();
    for (l, r) in rows {
        let l = if l.chars().count() > left {
            let mut cut: String = l.chars().take(left - 1).collect();
            cut.push('…');
            cut
        } else {
            l
        };
        out.push_str(&format!("{l:<left$}  {r:>right$}\n"));
    }
    out
}

pub fn is_project(root: &Path) -> bool {
    root.join(".git").exists() || root.join(".jj").exists() || root.join(".imp").exists()
}

// ------------------------------------------------------------------ skills

#[allow(dead_code)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub body: String,
    pub path: Option<PathBuf>,
}

pub fn skill_dirs(cfg: &Config, root: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![crate::config::dirs_config().join("imp").join("skills")];
    if is_project(root) {
        dirs.push(root.join(".imp").join("skills"));
        dirs.push(root.join(".agents").join("skills"));
    }
    if let Some(extra) = &cfg.skills_dir {
        dirs.push(extra.clone());
    }
    dirs
}

/// Whether a session's metadata file shows it has had a to-do: items now, or a
/// number used, which a cleared list keeps.
fn saved_todos(meta_path: &Path) -> bool {
    std::fs::read_to_string(meta_path)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .is_some_and(|v| v["todos"].as_array().is_some_and(|a| !a.is_empty()) || v["next_todo"].as_u64().is_some_and(|n| n > 1))
}

/// One to-do item as the session file keeps it. A record without a number or
/// a title is skipped rather than failing the whole session.
fn todo_from(v: &Value) -> Option<Todo> {
    Some(Todo {
        n: v["n"].as_u64()?,
        title: v["title"].as_str()?.to_string(),
        description: v["description"].as_str().unwrap_or("").to_string(),
        done: v["done"].as_bool().unwrap_or(false),
    })
}

/// The goal object in a session file, or `None` when there is none.
fn saved_goal(v: &serde_json::Value) -> Option<SavedGoal> {
    Some(SavedGoal {
        text: v["text"].as_str()?.to_string(),
        round: v["round"].as_u64()? as u32,
        rounds: v["rounds"].as_u64()? as u32,
        paused: v["paused"].as_bool().unwrap_or(true),
    })
}

pub fn load_skills(cfg: &Config, root: &Path) -> Vec<Skill> {
    let mut out: Vec<Skill> = builtin_skills()
        .into_iter()
        .map(|(name, description, body)| Skill {
            name,
            description,
            body,
            path: None,
        })
        .collect();

    for dir in skill_dirs(cfg, root) {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            if !e.path().is_dir() {
                continue;
            }
            let path = e.path().join("SKILL.md");
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let (name, description) = frontmatter(&text);
            let name = name.unwrap_or_else(|| {
                e.file_name().to_string_lossy().to_string()
            });
            if description.is_empty() {
                continue;
            }
            // Project and extra roots shadow built-ins and global ones.
            if let Some(existing) = out.iter_mut().find(|s| s.name == name) {
                *existing = Skill {
                    name,
                    description,
                    body: strip_frontmatter(&text),
                    path: Some(path),
                };
            } else {
                out.push(Skill {
                    name,
                    description,
                    body: strip_frontmatter(&text),
                    path: Some(path),
                });
            }
        }
    }
    out.retain(|s| !cfg.skill_disabled(&s.name));
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out.truncate(40);
    out
}

fn frontmatter(text: &str) -> (Option<String>, String) {
    let mut name = None;
    let mut description = String::new();
    let mut in_fm = false;
    for (i, line) in text.lines().enumerate() {
        if i == 0 && line.trim() == "---" {
            in_fm = true;
            continue;
        }
        if in_fm {
            if line.trim() == "---" {
                break;
            }
            if let Some((k, v)) = line.split_once(':') {
                let v = v.trim().trim_matches('"').to_string();
                match k.trim() {
                    "name" => name = Some(v),
                    "description" => description = v,
                    _ => {}
                }
            }
        }
    }
    (name, description)
}

fn strip_frontmatter(text: &str) -> String {
    let mut lines = text.lines();
    if lines.next().map(|l| l.trim()) != Some("---") {
        return text.trim().to_string();
    }
    let mut body = String::new();
    let mut closed = false;
    for line in lines {
        if !closed {
            if line.trim() == "---" {
                closed = true;
            }
            continue;
        }
        body.push_str(line);
        body.push('\n');
    }
    body.trim().to_string()
}

// ------------------------------------------------------------ instructions

/// Global, repository, then session directory. `CLAUDE.md` only as a fallback.
pub fn load_instructions(root: &Path) -> (String, Vec<(PathBuf, usize)>) {
    let mut files: Vec<PathBuf> = Vec::new();
    let global = crate::config::dirs_config().join("imp").join("AGENTS.md");
    if global.is_file() {
        files.push(global);
    }
    let repo = repo_root(root);
    if let Some(repo) = &repo {
        if let Some(f) = pick_agents(repo) {
            files.push(f);
        }
    }
    if repo.as_deref() != Some(root) {
        if let Some(f) = pick_agents(root) {
            files.push(f);
        }
    }

    let mut out = String::new();
    let mut loaded = Vec::new();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let room = 8192usize.saturating_sub(out.len());
        if room == 0 {
            break;
        }
        let piece: String = text.chars().take(room).collect();
        let truncated = piece.len() < text.len();
        loaded.push((path.clone(), piece.len()));
        out.push_str("\n# Instructions from ");
        out.push_str(&path.display().to_string());
        out.push('\n');
        out.push_str(&piece);
        if truncated {
            out.push_str("\n[truncated at 8 KB]\n");
        }
    }
    (out, loaded)
}

fn pick_agents(dir: &Path) -> Option<PathBuf> {
    let a = dir.join("AGENTS.md");
    if a.is_file() {
        return Some(a);
    }
    let c = dir.join("CLAUDE.md");
    if c.is_file() {
        return Some(c);
    }
    None
}

pub fn repo_root(start: &Path) -> Option<PathBuf> {
    let mut dir = Some(start.to_path_buf());
    while let Some(d) = dir {
        if d.join(".git").exists() || d.join(".jj").exists() {
            return Some(d);
        }
        dir = d.parent().map(|p| p.to_path_buf());
    }
    None
}

#[cfg(test)]
mod session_tests {
    use super::*;

    fn tmp() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let d = std::env::temp_dir().join(format!(
            "imp-store-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_session_without_todos_reads_as_an_empty_list() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "m");
        std::fs::write(&log.meta_path, r#"{"id":"x","title":"old"}"#).unwrap();
        let meta = log.meta();
        assert!(meta.todos.is_empty(), "old file gained todos: {:?}", meta.todos);
        assert_eq!(meta.next_todo, 1);
    }

    #[test]
    fn todos_round_trip_and_a_fork_keeps_their_numbers() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "m");
        let mut meta = log.meta();
        meta.todos = vec![
            Todo { n: 1, title: "a".into(), description: "x\ny".into(), done: true },
            Todo { n: 2, title: "b".into(), description: String::new(), done: false },
        ];
        meta.next_todo = 3;
        log.write_meta(&meta);
        assert_eq!(log.meta().todos, meta.todos);
        assert_eq!(log.meta().next_todo, 3);
        let copy = log.fork().unwrap();
        assert_eq!(copy.meta().todos, meta.todos);
        assert_eq!(copy.meta().next_todo, 3);
    }

    #[test]
    fn a_todo_splits_at_the_first_newline() {
        assert_eq!(
            split_todo("fix sync\nthe retry loop never stops"),
            Ok(("fix sync".into(), "the retry loop never stops".into()))
        );
        assert_eq!(split_todo("check the logs"), Ok(("check the logs".into(), String::new())));
        assert_eq!(split_todo("  a  \n\n  b  \n"), Ok(("a".into(), "b".into())));
    }

    #[test]
    fn a_todo_needs_a_title_within_the_limit() {
        assert!(split_todo("").is_err(), "an empty item was accepted");
        assert!(split_todo("   \nthe rest").is_err(), "a blank title was accepted");
        assert!(split_todo(&"t".repeat(120)).is_ok(), "a 120-character title was refused");
        assert!(split_todo(&"t".repeat(121)).is_err(), "a 121-character title was accepted");
    }

    #[test]
    fn a_todo_description_is_capped() {
        let ok = format!("title\n{}", "d".repeat(4000));
        let long = format!("title\n{}", "d".repeat(4001));
        assert!(split_todo(&ok).is_ok(), "a 4000-character description was refused");
        assert!(split_todo(&long).is_err(), "a 4001-character description was accepted");
    }

    fn items(titles: &[&str]) -> (Vec<Todo>, u64) {
        let mut todos = Vec::new();
        let mut next = 1;
        for t in titles {
            apply_todo(&mut todos, &mut next, TodoOp::Add(t.to_string())).unwrap();
        }
        (todos, next)
    }

    #[test]
    fn todo_add_numbers_items_from_one() {
        let (todos, next) = items(&["check the logs", "fix sync"]);
        assert_eq!(todos.iter().map(|t| t.n).collect::<Vec<_>>(), vec![1, 2]);
        assert_eq!(next, 3);
        assert_eq!(todos[1].title, "fix sync");
    }

    #[test]
    fn todo_done_marks_only_its_item_and_keeps_the_numbers() {
        let (mut todos, mut next) = items(&["a", "b", "c"]);
        apply_todo(&mut todos, &mut next, TodoOp::Done(2)).unwrap();
        assert_eq!(todos.iter().map(|t| (t.n, t.done)).collect::<Vec<_>>(), vec![(1, false), (2, true), (3, false)]);
    }

    #[test]
    fn todo_numbers_are_never_reused_after_remove_or_clear() {
        let (mut todos, mut next) = items(&["a", "b"]);
        apply_todo(&mut todos, &mut next, TodoOp::Remove(2)).unwrap();
        apply_todo(&mut todos, &mut next, TodoOp::Add("c".into())).unwrap();
        assert_eq!(todos.last().unwrap().n, 3);
        apply_todo(&mut todos, &mut next, TodoOp::Clear).unwrap();
        assert!(todos.is_empty());
        apply_todo(&mut todos, &mut next, TodoOp::Add("d".into())).unwrap();
        assert_eq!(todos[0].n, 4, "numbering restarted after clear");
    }

    #[test]
    fn todo_unknown_number_is_an_error_and_changes_nothing() {
        let (mut todos, mut next) = items(&["a"]);
        let before = todos.clone();
        let err = apply_todo(&mut todos, &mut next, TodoOp::Done(9)).unwrap_err();
        assert!(err.contains('9'), "{err}");
        assert_eq!(todos, before);
        assert!(apply_todo(&mut todos, &mut next, TodoOp::Remove(9)).is_err());
    }

    #[test]
    fn a_todo_change_is_saved_and_a_failed_one_writes_nothing() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "m");
        assert_eq!(log.update_todos(TodoOp::Add("first\nmore".into())), Ok("todo 1: first".into()));
        let saved = log.meta();
        assert_eq!(saved.todos.len(), 1);
        assert_eq!(saved.todos[0].description, "more");
        assert!(log.update_todos(TodoOp::Done(7)).is_err());
        assert_eq!(log.meta().todos, saved.todos, "a failed change wrote the list");
    }

    #[test]
    fn a_session_with_only_todos_is_found_and_listed() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "m");
        log.update_todos(TodoOp::Add("a".into())).unwrap();
        assert!(!log.path.exists(), "the fixture needs a session with no transcript");
        assert!(Log::open(&dir, &log.id).is_some(), "open refused a session that has to-dos");
        assert!(Log::list(&dir).iter().any(|m| m.id == log.id), "list hid a session that has to-dos");
    }

    #[test]
    fn a_session_whose_todos_were_cleared_stays_openable() {
        // todo-rename-fixes 1.3
        let dir = tmp();
        let log = Log::create(&dir, &dir, "m");
        log.update_todos(TodoOp::Add("a".into())).unwrap();
        log.update_todos(TodoOp::Clear).unwrap();
        assert!(!log.path.exists(), "the fixture needs a session with no transcript");
        let opened = Log::open(&dir, &log.id).expect("open refused a session whose to-dos were cleared");
        assert_eq!(opened.meta().next_todo, 2, "numbering did not continue");
        assert!(Log::list(&dir).iter().any(|m| m.id == log.id), "list hid a session whose to-dos were cleared");
    }

    #[test]
    fn a_blank_session_is_still_not_listed() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "m");
        assert!(Log::open(&dir, &log.id).is_none());
        assert!(!Log::list(&dir).iter().any(|m| m.id == log.id));
    }

    #[test]
    fn fork_copies_the_transcript() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        log.append(&Message::user("hello"));
        let bytes = std::fs::read(&log.path).unwrap();
        let copy = log.fork().unwrap();
        assert_ne!(copy.id, log.id);
        assert_eq!(std::fs::read(&copy.path).unwrap(), bytes);
        assert!(copy.meta().title.starts_with("fork of"), "{:?}", copy.meta().title);
        assert_eq!(copy.meta().cwd, log.meta().cwd);
        assert!(log.path.exists());
    }

    #[test]
    fn sessions_in_the_same_second_get_their_own_ids() {
        let dir = tmp();
        let a = Log::create(&dir, &dir, "m");
        let b = Log::create(&dir, &dir, "m");
        let c = a.fork().unwrap();
        assert!(a.id != b.id && b.id != c.id && a.id != c.id, "{} {} {}", a.id, b.id, c.id);
        a.append(&Message::user("first"));
        b.append(&Message::user("second"));
        assert_eq!(a.meta().title, "first");
        assert_eq!(b.meta().title, "second");
        assert_eq!(a.load().len(), 1);
    }

    #[test]
    fn retitle_changes_the_meta_title() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        log.retitle("fix the parser").unwrap();
        assert_eq!(log.meta().title, "fix the parser");
        assert!(log.retitle("   ").is_err());
    }

    #[test]
    fn search_finds_message_text_with_a_snippet() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        log.append(&Message::system("wttr secret prompt"));
        log.append(&Message::user("what is the weather"));
        log.append(&Message::assistant("I asked wttr.in and it says rain in Woking"));
        let hits = search(&dir, "WTTR", 20);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].0.id, log.id);
        assert!(hits[0].1.contains("wttr.in"), "{:?}", hits[0].1);
        assert!(search(&dir, "prompt", 20).is_empty(), "system text matched");
        assert!(search(&dir, "nothing like this", 20).is_empty());
    }

    #[test]
    fn title_comes_from_the_first_user_message() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        log.append(&Message::system("base"));
        log.append(&Message::user("fix the flaky rsync test"));
        assert_eq!(log.meta().title, "fix the flaky rsync test");
        assert_eq!(log.meta().messages, 2);
    }

    #[test]
    fn list_is_newest_first_and_rename_keeps_the_transcript() {
        let dir = tmp();
        let older = Log::create(&dir, &dir, "deepseek-flash");
        older.append(&Message::user("one"));
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let newer = Log::create(&dir, &dir, "deepseek-flash");
        newer.append(&Message::user("two"));
        let listed = Log::list(&dir);
        assert_eq!(listed[0].id, newer.id);
        let before = std::fs::read(&older.path).unwrap();
        Log::rename(&dir, &older.id, "renamed").unwrap();
        assert_eq!(std::fs::read(&older.path).unwrap(), before);
        assert_eq!(Log::open(&dir, &older.id).unwrap().meta().title, "renamed");
    }

    #[test]
    fn delete_moves_both_files_to_trash() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        log.append(&Message::user("bye"));
        Log::delete(&dir, &log.id).unwrap();
        assert!(!log.path.exists());
        assert!(!log.meta_path.exists());
        assert!(dir.join(".trash").join(format!("{}.jsonl", log.id)).exists());
        assert!(Log::list(&dir).is_empty());
    }

    #[test]
    fn load_drops_orphan_tool_results() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        log.append(&Message::tool("gone", "orphan"));
        log.append(&Message::user("hello"));
        let loaded = log.load();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].content, "hello");
    }

    fn meta(id: &str, title: &str, messages: u64) -> Meta {
        Meta {
            id: id.into(),
            title: title.into(),
            cwd: "/tmp".into(),
            model: "m".into(),
            messages,
            updated: 1_000,
            goal: None,
            waiting: false,
            unread: false,
            change: None,
            todos: Vec::new(),
            next_todo: 1,
        }
    }

    #[test]
    fn a_session_record_without_a_change_name_loads_and_keeps_one_it_has() {
        let dir = std::env::temp_dir().join(format!("imp-change-name-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // An older record has no `change` field; a newer one names its change.
        std::fs::write(dir.join("old.json"), r#"{"id":"old","title":"t","cwd":"/w","model":"m","messages":1,"updated":5}"#).unwrap();
        std::fs::write(dir.join("old.jsonl"), "").unwrap();
        std::fs::write(dir.join("new.json"), r#"{"id":"new","title":"t","cwd":"/w","model":"m","messages":1,"updated":6,"change":"settings-window-usability"}"#).unwrap();
        std::fs::write(dir.join("new.jsonl"), "").unwrap();
        let old = Log::open(&dir, "old").unwrap();
        let new = Log::open(&dir, "new").unwrap();
        assert_eq!(old.meta().change, None, "an older record should have no change name");
        assert_eq!(new.meta().change.as_deref(), Some("settings-window-usability"));
        // Rewriting the record keeps the change name.
        new.write_meta(&Meta { title: "renamed".into(), ..new.meta() });
        assert_eq!(new.meta().change.as_deref(), Some("settings-window-usability"), "a rewrite dropped the change name");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_set_or_cleared_change_name_survives_a_read_and_keeps_the_title() {
        let dir = std::env::temp_dir().join(format!("imp-set-change-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let log = Log::create(&dir, &dir, "m");
        std::fs::write(dir.join(format!("{}.jsonl", log.id)), "").unwrap();
        log.retitle("sessions work").unwrap();
        log.set_change(Some("sessions-modal".into()));
        let back = Log::open(&dir, &log.id).expect("open");
        assert_eq!(back.meta().change.as_deref(), Some("sessions-modal"), "the name did not survive a read");
        assert_eq!(back.meta().title, "sessions work", "setting the name dropped the title");
        log.set_change(None);
        assert_eq!(Log::open(&dir, &log.id).unwrap().meta().change, None, "clearing did not remove the name");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_session_with_only_chat_names_no_change() {
        let dir = std::env::temp_dir().join(format!("imp-chat-change-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let log = Log::create(&dir, &dir, "m");
        log.append(&crate::api::Message::user("which change is this? sessions-modal, maybe"));
        log.retitle("sessions-modal work").unwrap();
        assert_eq!(log.meta().change, None, "a title or message set a change name");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn change_names_are_the_folders_under_openspec_changes_but_not_archive() {
        let root = std::env::temp_dir().join(format!("imp-change-names-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["openspec/changes/sessions-modal", "openspec/changes/mcp-support", "openspec/changes/archive"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::write(root.join("openspec/changes/notes.md"), "").unwrap();
        assert_eq!(change_names(&root), vec!["mcp-support".to_string(), "sessions-modal".to_string()]);
        let plain = root.join("plain");
        std::fs::create_dir_all(&plain).unwrap();
        assert!(change_names(&plain).is_empty(), "a project without openspec named a change");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_openspec_command_names_only_a_real_change_folder() {
        let names = vec!["mcp-support".to_string(), "sessions-modal".to_string()];
        assert_eq!(change_in_command("openspec validate sessions-modal --strict", &names).as_deref(), Some("sessions-modal"));
        assert_eq!(change_in_command("openspec list", &names), None, "list named a change");
        assert_eq!(change_in_command("openspec validate nope --strict", &names), None, "a word that is no folder named a change");
        assert_eq!(change_in_command("cd x && openspec validate sessions-modal", &names), None, "a command not starting with openspec named a change");
        assert_eq!(change_in_command("echo sessions-modal", &names), None);
    }

    #[test]
    fn day_headings_say_today_then_the_full_local_date() {
        // Noon UTC on Wednesday 25 November 2026 is the same day in any zone from -11 to +11.
        let noon = 1_795_608_031;
        assert_eq!(day_heading(noon, noon), "Today");
        assert_eq!(day_heading(noon, noon + 86_400), "Wed Nov 25 2026");
        assert_ne!(local_day(noon), local_day(noon + 86_400));
        assert_eq!(local_day(noon), local_day(noon + 60));
    }

    #[test]
    fn session_rows_lead_with_the_title_then_age_and_id() {
        let (left, right) = session_row(&meta("abc", "flaky test", 7), 1_090);
        assert_eq!(left, "flaky test");
        assert_eq!(right, " 1m  abc");
    }

    #[test]
    fn session_tables_align_counts_and_keep_one_line() {
        let metas = [
            meta("51280befc", "Rate my machine.", 13),
            meta("51280ba80", &"a long title ".repeat(10), 67),
            meta("51270a84e", "alpha\nbeta", 1),
            meta("512706203", "", 0),
        ];
        let text = session_table(&metas, 1_090, 60);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 4, "{text}");
        for line in &lines {
            assert!(["51280befc", "51280ba80", "51270a84e", "512706203"].iter().any(|id| line.ends_with(id)), "{line}");
            assert_eq!(line.chars().count(), lines[0].chars().count(), "{text}");
            assert!(line.chars().count() <= 60, "{line}");
        }
        assert!(lines[1].contains('…') && lines[1].ends_with("51280ba80"), "{text}");
        assert!(lines[2].contains("alpha beta"), "{text}");
        assert!(lines[3].contains("new"), "{text}");
    }

    #[test]
    fn sidecar_defaults_when_missing() {
        let dir = tmp();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        std::fs::remove_file(&log.meta_path).unwrap();
        assert_eq!(log.meta().id, log.id);
        assert_eq!(log.meta().title, "");
    }
}

/// The immediate title for a session: the first message without a leading
/// filler such as `please` or `can you`, cut at a word to at most 40
/// characters, the last of them `…` when cut.
pub fn cut_title(text: &str) -> String {
    const FILLERS: &[&str] = &["can you please ", "could you please ", "can you ", "could you ", "please "];
    let mut words: Vec<&str> = text.split_whitespace().collect();
    loop {
        let joined = words.join(" ").to_ascii_lowercase();
        match FILLERS.iter().find(|f| joined.starts_with(**f)) {
            Some(filler) => {
                let n = filler.split_whitespace().count();
                if n >= words.len() {
                    break;
                }
                words.drain(..n);
            }
            None => break,
        }
    }
    let full = words.join(" ");
    if full.chars().count() <= 40 {
        return full;
    }
    let mut out = String::new();
    for word in &words {
        let next = if out.is_empty() { word.to_string() } else { format!("{out} {word}") };
        if next.chars().count() > 39 {
            break;
        }
        out = next;
    }
    if out.is_empty() {
        out = full.chars().take(39).collect();
    }
    out.push('…');
    out
}

#[cfg(test)]
mod title_tests {
    use super::*;

    const LONG: &str = "Can you please look at why the rsync test keeps failing on the Pi when the network is slow";

    #[test]
    fn a_short_first_message_is_its_own_title() {
        assert_eq!(cut_title("fix the flaky rsync test"), "fix the flaky rsync test");
    }

    #[test]
    fn a_long_first_message_is_cut_at_a_word_and_filler_is_dropped() {
        assert_eq!(cut_title(LONG), "look at why the rsync test keeps…");
        assert!(cut_title(LONG).chars().count() <= 40);
    }

    #[test]
    fn a_message_of_exactly_forty_characters_is_kept_whole() {
        let forty = "abcdefghij abcdefghij abcdefghij abcdefg";
        assert_eq!(forty.chars().count(), 40);
        assert_eq!(cut_title(forty), forty);
    }

    #[test]
    fn filler_words_are_dropped_from_the_front_only() {
        assert_eq!(cut_title("please fix the parser"), "fix the parser");
        assert_eq!(cut_title("Could you please fix the parser"), "fix the parser");
        assert_eq!(cut_title("fix the please parser"), "fix the please parser");
        assert_eq!(cut_title("please"), "please");
    }

    #[test]
    fn a_single_word_longer_than_the_limit_is_cut_hard() {
        let word = "x".repeat(60);
        let title = cut_title(&word);
        assert_eq!(title.chars().count(), 40);
        assert!(title.ends_with('…'));
    }

    #[test]
    fn the_stored_title_is_the_cut_title() {
        let dir = std::env::temp_dir().join(format!("imp-title-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        log.append(&Message::user(LONG));
        assert_eq!(log.meta().title, "look at why the rsync test keeps…");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod listing_tests {
    use super::*;

    #[test]
    fn a_blank_session_is_listed_but_not_by_list() {
        let dir = std::env::temp_dir().join(format!("imp-listing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let _blank = Log::create(&dir, &dir, "deepseek-flash");
        assert_eq!(Log::listing(&dir).len(), 1, "the blank session was not listed");
        assert!(Log::list(&dir).is_empty(), "list changed: resume would see blank sessions");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_meta_file_without_the_mark_fields_reads_both_as_false() {
        let dir = std::env::temp_dir().join(format!("imp-old-meta-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        std::fs::write(&log.meta_path, r#"{"id":"x","title":"old","cwd":"","model":"m","messages":1,"updated":5}"#).unwrap();
        let meta = log.meta();
        assert_eq!(meta.title, "old");
        assert!(!meta.waiting && !meta.unread, "an old file read a mark");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn set_marks_saves_the_two_flags_and_keeps_the_title() {
        let dir = std::env::temp_dir().join(format!("imp-set-marks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        log.write_meta(&Meta { title: "kept".into(), ..log.meta() });
        log.set_marks(true, false);
        let meta = log.meta();
        assert!(meta.waiting && !meta.unread, "the marks were not saved");
        assert_eq!(meta.title, "kept", "the title was lost");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_mark_fields_round_trip_through_the_meta_file() {
        let dir = std::env::temp_dir().join(format!("imp-marks-meta-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = Log::create(&dir, &dir, "deepseek-flash");
        let mut meta = log.meta();
        meta.waiting = true;
        meta.unread = true;
        log.write_meta(&meta);
        let back = log.meta();
        assert!(back.waiting && back.unread, "the marks were not saved");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
