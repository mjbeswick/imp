# Proposal

## Why

The slash commands are defined in more than one place. `src/help.rs` lists
31 commands, the chat dispatcher in `src/tui.rs` handles them, and line mode in
`src/main.rs` handles fewer. So `/help` in line mode lists commands that line
mode then rejects as unknown, and the "did you mean" hint can name a command
that line mode does not have. The tui spec says `/help`, `--help` and line mode
share one command table, and it says "Twenty-five slash commands, no more",
which no longer matches the code.

## What Changes

- One command table holds each command's name, description, and the surfaces
  it works on: chat, line mode, or both. Help, the `/` picker, the unknown
  command hint, and both dispatchers read from it.
- Line mode runs the commands the table marks for it. A command marked chat-only
  in line mode gets a one-line reply that says so, not "unknown command".
- The "did you mean" hint suggests only commands that work on the current surface.
- `/goal edit` matches the word `edit` exactly, so a goal whose text starts with
  "edit" is set as a goal.
- The `/mode` names in help, in the error message and in line mode come from the
  same list the parser accepts, which includes `auto`.
- `/new <prompt>` starts a new live session, switches to it, and sends the prompt
  as its first message. Line mode accepts it too.
- `/background <prompt>` starts a live session with the prompt and stays on the
  current one. Its attention and limit rules are the inbox's.
- `/background` with no prompt is refused with a usage line. `/background` is
  chat-only, because line mode runs one session.
- A prompt that begins with `/` is refused, so a prompt is always a message.
- Both commands refuse with the inbox's message when four sessions are live and
  none is idle.
- The spec's command list is replaced by a rule: the table is the list.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: the requirement "Twenty-five slash commands, no more" is replaced by a
  requirement that the command table is the only list of commands.

## Impact

- `src/help.rs`: the table moves here with a surface field; `unknown()` filters
  by surface; the mode list comes from the parser.
- `src/tui.rs`: `run_command` and `command_items()` read the table; `/goal edit`
  matches the first word.
- `src/main.rs`: line mode handles the commands the table marks for it and
  replies for the rest.
- `src/tui/tests.rs` and `src/help.rs` tests: the count and the line-mode cases.
- Session start in `src/tui.rs` and the four-session limit in the inbox: both
  commands reuse the existing path, so no limit changes.
- No change to the model, the wire format or saved sessions.
