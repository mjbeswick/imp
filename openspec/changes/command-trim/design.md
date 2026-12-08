# Design: command-trim

## Decisions

### One editor command

`/edit [target]` picks the first editor that is set, in this order:

1. `editor` in the config: terminal editor, in the foreground.
2. `visual` in the config: GUI editor, detached.
3. `$EDITOR`: terminal editor, in the foreground.
4. `$VISUAL`: GUI editor, detached.
5. The OS opener (`open` or `xdg-open`), detached.

A value in the config wins over the environment, so a user who sets `visual` gets the GUI editor even with
`$EDITOR` set by the shell. The target checks, the confirmation for a target outside the session, and the path
completion stay as they are; only the command name changes from `/editor` to `/edit`. `Config::editor_argv`
gets one function that returns the argument list and whether it is a GUI editor.

### Thinking through `/effort`

`/effort off` sets thinking off and keeps the stored effort level. `/effort default|low|medium|high` sets the
level and sets thinking on. The reply is `effort: <value>`. The `/effort ` picker lists `off` first. Ctrl+T keeps
its toggle and its `thinking: on|off` reply; it calls a method, not a slash command. `/settings` keeps its
thinking row. The status line shows the same value as bare `/effort`, so it reads `off` while thinking is off.

### `/new <prompt>` stays here

`/new <prompt>` runs the code that `/spawn` runs now: a live session starts with the prompt and the current
session stays in view. Bare `/new` still switches to the new session, because there is nothing to wait for.
Line mode runs one session, so `/new <prompt>` there still clears the history and sends the prompt.

### Skills in one picker

`/skill ` lists every skill with `on` or `off` in its description, as `/skills` does now. Enter queues an enabled
skill, as now. The row action `on/off ctrl+t` switches the highlighted skill, saves `skill.<name>.enabled`, and
keeps the picker open with the row updated. The toast still says the change applies on `/reload`. Ctrl+T is the
thinking key outside a picker; inside a picker, a row action takes the key first, as Ctrl+X does for delete.

### Bindings in `/bind`

`/bind <chord> off` removes a binding. `/bind reset` removes every binding. `off` and `reset` are not commands,
because a command starts with `/`, so neither can clash with a binding.

### `/export [path]`

The worker writes the file, because it holds the history. The default path is `imp-<session id>.md` in the
session directory. A relative path resolves against the session directory. An existing file is refused, so an
export never overwrites. The file holds:

- a `# <session title>` heading,
- one `## You` or `## imp` section per user or assistant message, with its text,
- one `- tool: <name>` line per tool call, under its assistant message.

System messages, reasoning, tool results and images are left out. The reply is `exported to <path>`.

### `/change` removed

The sidecar keeps the change name set by an `openspec` bash command, and the session picker still shows it.
`PickKind::Change`, `change_items` and the `/change` dispatch go.

### Help

`/help` ends with one line pointing to `?` for the keys. The `Interface` group loses `/keys` and `/unbind`.

## Size

Expected: about 1 KB smaller, between 3 KB smaller and 1 KB larger. The removals take out dispatch arms, the
change picker, the unbind and next paths, and nine help rows. `/export` adds one writer of about 1.5 KB.

## Risks

- A user with `bind.* = /skills` or another removed command gets an unknown-command reply when the key runs.
  The reply already names the nearest command.
- `/new <prompt>` no longer switches. The transcript says the session runs in the background, as `/spawn` did.

## Measured

- `cargo test`: 1137 unit tests, 10 line-mode tests and 5 terminal tests pass.
- `openspec validate --all --strict`: 49 pass.
- Size: 1122848 bytes, 32 bytes smaller than 1122880. The estimate was about 1 KB smaller. The removed arms
  were small, and `/export` with its error paths cost about as much as they saved.

## Real-terminal check

Run on 2026-12-08 in tmux at 100×30 with the installed release build, from a scratch folder.

- `/effort off`: the status line reads `normal · off`. `/effort low` turns thinking on: `think` shows at the left
  and the figure reads `low`. The first run showed `default` after `/effort off`, which task 1.12 fixed.
- `/effort `: the list is `off`, `default`, `low`, `medium`, `high`, with `off` marked current.
- `/edit op`: the path list offers `openspec/`, and the prompt row keeps `/edit op`.
- `/skill rg`, then Ctrl+T: the row reads `off · switched off` and the list stays open. The status line shows
  `on/off ctrl+t`. Ctrl+T again turns it back on.
- `/new say hi`: the view stays; the transcript reads `running in the background; ctrl+O reaches it when it needs
  you`, and the status line shows `1/2`.
- `/export`: `exported to …/imp-513b0705c.md`; the file starts with `# imp session`.
- `?` on an empty draft: the keys card opens.

Noted for `picker-style`: the skill list cuts its labels to the shortest label's width (`mac…`), and a switched-off
skill shows `off · switched off` because its description is not loaded.
