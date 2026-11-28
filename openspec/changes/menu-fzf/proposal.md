# The autocomplete is laid out like fzf

## Why

The autocomplete lists commands with no query line and no sense of how many match. The user wants the layout of fzf: a
query line with a count, matched letters highlighted, and a marker on the selected row.

## What Changes

- A query line at the top shows the typed text after `>`, with the match count `n/m` at its right.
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
