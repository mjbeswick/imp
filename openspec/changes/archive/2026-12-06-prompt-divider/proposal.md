# A horizontal divider between the autocomplete and the prompt

## Why

While the autocomplete is open, the prompt's top row is a row of thin vertical centre-line glyphs. The user wants a
horizontal line instead, in the window background colour, on the same background as the prompt box.

## What Changes

- While the autocomplete is open, the prompt's top row is a full-width horizontal `─` line.
- Its glyph colour is the window background, and its background is the prompt box's panel colour.
- When the autocomplete closes, the top edge is drawn as before.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the horizontal divider, superseding the centre line of the prompt gap change.

## Impact

- Code: the divider row in the prompt box drawing in `src/tui.rs`, and its tests.
- Order: after `toast-style` applies, since both touch the same drawing code.

## Superseded (2026-12-06)

Closed without applying its spec. It drew a divider in the prompt box top row; `prompt-simple` replaced the box with a rule above the input that is always drawn. Found in the open-change audit against a pty capture of the installed build. Archived with `--skip-specs`.
