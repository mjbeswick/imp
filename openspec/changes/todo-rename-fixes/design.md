## Context

Review findings on archived changes todo-command and rename-notice-once. Small fixes; no new modules.

## Decisions

- **Confirmed rename.** A new `Ev::Renamed(title)` is sent by the worker after a successful save, beside the existing
  `renamed to` line, and sets the title unconditionally. `Ev::Title` stays for the summary title, which keeps its
  "a rename stays" guard.
- **Feedback during a turn.** The worker runs a turn on its own thread of control and reads commands only between turns,
  so the reply cannot come sooner without new threading. The UI adds one info line, `saved when the turn ends`, when a
  `/rename` or `/todo` change is sent while streaming. Cheaper than a second worker path.
- **Openable after clear.** `next_todo > 1` in the session file shows the session has had a to-do; with the empty list
  that is the only trace, and it keeps numbering going.
- **To-dos on session change.** Reuse `todos_event` after each command that swaps the worker's log.

## Size

Expected under 1 KB: one enum variant, a few sends and a format string.
