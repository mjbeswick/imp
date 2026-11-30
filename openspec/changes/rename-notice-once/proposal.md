# Report a rename once, after it succeeds

## Why

`/rename walk two` prints `renamed to "walk two"` twice. The cause: the chat
pushes the line itself before the rename is sent (`src/tui.rs` around lines
6892, 6930, 7167), and the worker then sends its own `renamed to …` on success
(around line 10555). The local line also prints even when the save fails, so the
user can be told a rename worked when it did not.

## What Changes

- One confirmation line per rename, written after the worker reports success.
- A failed rename shows an error line and no `renamed to` line.

## Out of Scope

- The wording of the confirmation, and the `--rename` scripted form, which
  already prints once.

## Impact

- `src/tui.rs` rename paths. The worker's success message stays as the only
  confirmation.
- TUI spec: one requirement modified with a scenario for a rename.
