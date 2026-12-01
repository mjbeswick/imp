# Design

## Context

- The Enter handler for the command picker (src/tui.rs around line 7516) calls
  `self.submit` when a command matches. When nothing matches it pushes
  `crate::help::unknown(&typed, true)` as an error and returns, leaving
  `self.input` as it was.
- The other call site, `src/tui.rs` around line 6910, reports an unknown verb in
  `run_command`.
- The composer has selection: Shift+arrows and Shift+Home/End select (README,
  Keys). Its selection state lives in the same struct as `input` and `cursor`.

## Decision

- After the unknown-command reply on the Enter path, mark the whole draft as
  selected, with the cursor at its end. Typing a printable key then replaces the
  selection, which is the normal behaviour of a selection in the composer.
- Backspace or Delete on a selection deletes it. No new key is added.

## Expected size

About +150 bytes. Measured at archive.

## Risks

- If the composer's selection code only handles Shift+arrows, a helper to set the
  selection is needed. That is the main cost in this change.
- The owner may prefer clearing outright (option 2 in the proposal). That
  would change the spec scenario and the test, not the design.
