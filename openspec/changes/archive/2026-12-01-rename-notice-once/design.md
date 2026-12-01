# Design

## Context

- Local pushes of `renamed to …` at src/tui.rs around lines 6892 (the inline
  rename), 6930 (the picker-value rename), 7167 (the rename prompt).
- The worker sends `Ev::Info("renamed to …")` after `log.retitle` succeeds
  (src/tui.rs around line 10555). On failure it reports the error instead.
- `main.rs` line 738 prints its own line for the scripted `--rename` form. That
  path is one-shot and is not affected.

## Decision

- Remove the local `renamed to` pushes. The worker's success message is the one
  confirmation. Failures already come back as errors through the same channel.
- Keep the "rename cancelled" line on Esc, which is not a success message.

## Expected size

Smaller than now: removes three formatted strings. Measured at archive.

## Risks

- The inline rename updates `self.title` before the worker confirms. If the save
  then fails, the title in the status line is wrong until the next refresh. Fix by
  setting `self.title` only on the worker's success event, or accept and note it.
  This is part of task 1.3.
