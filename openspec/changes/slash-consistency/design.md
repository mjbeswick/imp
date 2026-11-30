# Design

## One table

`src/help.rs` already holds `COMMANDS`. It becomes a table of
`(name, description, surface)`, where `surface` is `Both` or `Chat`. There is no
line-only surface: line mode runs no command the chat lacks.
`tui::command_items()` and `help::commands()` read it. `help::unknown()` takes
the surface and suggests only names whose surface matches it.

The name list in `run_command` (`src/tui.rs`) and the match in `src/main.rs`
stay as dispatchers. A test checks that every name in the table has an arm in
each surface that it is listed for, so a new entry cannot be added without a
handler.

## Line mode

Line mode currently lacks these commands from the table: `/goal`, `/retry`,
`/copy`, `/diff`, `/edit`, `/open`, `/keys`, `/settings`, `/skills`.

Proposed split (open question, see below):
- Line mode handles `/goal`, `/retry`, `/copy`, `/diff`, `/edit`, `/open`. Each
  reuses the session logic the chat already calls, with its reply printed as a
  line.
- `/keys`, `/settings` and `/skills` are `Chat`. They open a picker or card that
  line mode has no place for. Line mode replies that they work in the chat.

## `/goal edit`

The `goal` arm checks the first word after `goal`. `goal edit` with nothing
after it is the same as before. `goal edit <text>` edits. Any other `goal <text>`
starts or replaces a goal, as the existing `goal` requirement says.

## Mode names

`help.rs` and the `/mode` error take their names from one constant next to
`Permissions::parse`, so a new mode cannot be left out of the text.

## Prompts to /new and /background

Both commands call the existing session start path. `/new <prompt>` calls
`new_session` and then queues the prompt as the first turn of the new session.
`/background <prompt>` starts a live session through the same path, without
making it current, and records the start in the transcript of the session the
user is in.

Defaults chosen for the four open questions:
- `/background` with no prompt is refused with a usage line.
- At the four-session limit with none idle, both commands use the inbox's
  message and start nothing.
- The new session keeps the title it already gets. The prompt is not used as
  the title.
- A prompt that begins with `/` is refused, so it is never run as a command.

Line mode: `/new <prompt>` clears the history and sends the prompt.
`/background` is chat-only.

## Open questions

1. Line-mode split above: are `/goal`, `/retry`, `/copy`, `/diff`, `/edit` and
   `/open` right for line mode, and are `/keys`, `/settings` and `/skills`
   chat-only?

## Verification

- A test that `/new fix the parser` makes the prompt the first message of the new session.
- A test that `/background` with no prompt shows usage and starts nothing.
- A test that `/new /compact` is refused.
- A test that both commands refuse at the four-session limit.
- A test that `/background` in line mode says it works in the chat.

## Size

Expected growth: under 3 KB of code, mostly the table and the line-mode arms.
Measured bytes go in the release section at archive time.

## Verification

- A test that every table entry has a handler on each surface it lists.
- A test that `unknown("copy")` in line mode does not suggest `/copy` unless
  `/copy` is line-mode.
- A test that `/help` in line mode lists only names with a line surface, and
  the chat `/help` lists all of them.
- A test that `/goal editor settings are slow` sets that text as the goal.
- A test that `/mode` help and the `/mode nope` error both name `auto`.
- A test that each line-mode command in the proposed split produces a reply,
  and that `/settings` in line mode produces the chat-only line.
