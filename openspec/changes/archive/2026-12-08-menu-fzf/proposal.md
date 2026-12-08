# The autocomplete is laid out like fzf

## Why

The autocomplete lists commands with no sense of which letters match. The user wants the layout of fzf:
matched letters highlighted, and a marker on the selected row.

## What Changes

- No query line: the composer already shows the typed text, so the rows start under the top edge. A query line with
  an `n/m` count was built first, then removed because it repeated the composer and took a row from short terminals.
- Each row shows `>` when selected, and the selected row keeps the select background across its width.
- Matched letters of each row are drawn in the accent colour.
- The autocomplete keeps no side lines.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: new requirements for the fzf-style layout and for matched-letter highlighting.

## Out of Scope

- Modals, which have the bordered frame change.
- The commands listed and how they are chosen.

## Impact

- Code: the autocomplete drawing and row layout in `src/tui.rs` (`command_menu`, `picker_row`), and its tests.
- Order: after `menu-top-edge`, `prompt-divider`, and `modal-frame`, since they change the same drawing code.
