# Keep modal rows inside the terminal and off the status line

## Why

Three layout faults found in the walkthrough:

- The `/help` modal wraps the `/btw` row, so its last word falls onto a second
  row. The spec requires every drawn row to be clamped to the terminal width.
- The mode picker's bottom border is drawn over the status line
  (`mode: auto · b╰─ Enter choose…`).
- At 48 columns the keys modal drops every description, and the status line loses
  its path and hint.

## What Changes

- Help and palette rows that do not fit are cut with `…` on the row, not wrapped.
- Pickers and modals keep their bottom border on their own rows, above the status
  line.
- At narrow widths, the keys modal keeps the description column and cuts the keys
  first, so the meaning stays visible.

## Out of Scope

- The empty rows in the theme and model pickers, which are a separate size change.
- Changing the content of any help text.

## Impact

- `src/tui.rs` (modal drawing) and `src/help.rs` (row text), with tests on the
  drawn rows at 100 and 48 columns.
- TUI spec: one new requirement for modal fit.
