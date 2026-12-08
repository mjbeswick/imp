# Trim the slash commands

## Why

imp has 39 slash commands. Nine of them repeat another command, a key, or a picker action, and one is tied to
OpenSpec, which is a workflow and not a general feature. Each command costs a help row, a slash-list row, a
dispatch arm in two front-ends, and tests. A shorter list is easier to learn and makes the binary smaller.
Sessions also have no plain-text export.

## What Changes

- Remove nine commands:
  - `/cwd`: `/cd` shows the root. In line mode, bare `/cd` prints the root before its usage line.
  - `/think`: `/effort off` turns thinking off, and any other effort value turns it on. Ctrl+T still toggles it.
  - `/editor`: `/edit` opens the configured editor. It runs a terminal editor in the foreground or a GUI editor
    detached, by the order in the design. `/edit ` gets the path completion that `/editor ` has now.
  - `/skills`: the `/skill ` picker lists every skill, and its `on/off ctrl+t` row action switches a skill and
    saves the state.
  - `/next`: Ctrl+O does the same.
  - `/keys`: `?` on an empty draft opens the keys card. `/keys reset` becomes `/bind reset`.
  - `/unbind`: `/bind <chord> off` removes a binding.
  - `/change`: the command goes. An `openspec` bash command still sets a session's change name.
  - `/spawn`: `/new <prompt>` starts the session in the background and keeps the current session in view.
    Bare `/new` still switches to the new session.
- Add `/export [path]`: write the conversation to a Markdown file. It works in both front-ends.
- Change the `/btw` description to `ask a side question without tools; the answer is not kept`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: the command set, `/cd`, `/effort`, `/edit`, `/new`, help, the keys card, autocomplete, and `/export`.
- `keys`: `/bind reset` and `/bind <chord> off`.
- `inbox`: Ctrl+O only.
- `skills`: the `/skill` picker switches skills.
- `session`: the change name comes only from an `openspec` command.

## Out of Scope

- `/undo`. It joins `inline-screen`, because the click that opens revert goes away there.
- Line mode, the transcript and the screen. They are `inline-screen`.
- Old config keys. `visual` and `editor` keep their meaning.

## Impact

- Code: `src/help.rs`, the dispatch and pickers in `src/tui.rs`, line mode in `src/main.rs`, the export writer
  in `src/agent.rs`.
- Tests: `src/tui/tests.rs`, `src/help.rs`, `src/main.rs`.
- Size: a small net change; the design states the expected bytes.
