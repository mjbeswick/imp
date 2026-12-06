# A gap line between the autocomplete menu and the prompt box

## Why

When the autocomplete menu is open, it sits directly above the prompt box. The box's top edge is a row of lower
half blocks, so the menu and the box meet with no visible separation. The user cannot tell where the menu ends and
the prompt begins. A thin centre line in the window background colour, drawn in the top row of the box while the
menu is open, gives a clear gap between the two without adding a row.

## What Changes

- While the autocomplete menu is open, the prompt box's top row is drawn as a thin centre line `│` across the full
  width of the box, in the window background colour.
- The line reads as a gap between the autocomplete and the prompt box.
- When the autocomplete closes, the top row returns to the top edge: the lower half blocks `▄`.
- The box keeps the same number of rows in both states, so nothing below it moves.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the prompt box's top row while the autocomplete menu is open. It does not change the
  box's layout, footer, or bottom edge.

## Out of Scope

- The autocomplete menu's own borders, rows, and scroll track. These are covered by `menu-no-left`.
- The prompt box's bottom edge, footer, and input layout.
- Any other box in the interface, such as the picker.

## Impact

- Code: `prompt_box` and the box drawing in `src/tui/boxes.rs`, where the top edge is drawn, and the menu state that
  tells the prompt box the menu is open. Tests in `src/tui/tests.rs`.

## Superseded (2026-12-06)

Closed without applying its spec. Its centre line was replaced by `prompt-divider`, and that by the rule of `prompt-simple`. Found in the open-change audit against a pty capture of the installed build. Archived with `--skip-specs`.
