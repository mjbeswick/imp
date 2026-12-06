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

## Measured (2026-12-06)

- Size: 1139440 bytes after todo-rename-fixes and startup-keys-kept. The release builds before and after measured 1139440 / 1139456 / 1139440, within linker padding.
- `cargo test`: 1148 unit, 7 line-mode and 5 tty tests pass. The two tty tests that failed before startup-keys-kept now pass.
- `openspec validate --all --strict`: this change is valid; 4 other open changes fail (composer-style, context-percent, ctrl-d-confirm, quit-keys) because their deltas no longer match the main tui spec. Task 3.1 stays open until they are fixed.

- 3.1 done 2026-12-06: `cargo test` green (1148 unit, 7 line-mode, 5 tty); `openspec validate --all --strict` 101/101 after the four other changes were split.
