# Composer fill strip

## Why

The composer box ends at its last text row, so the box has no bottom padding and looks cut short. A strip of block
glyphs at the bottom edge extends the box and gives the text some space below it.

## What Changes

- The composer draws one extra row below its text, inside the box, holding the glyph strip
  `🬄🮄🮄🮄🮄🮄🮄🮄🮄🮄🮄`.
- The strip repeats across the full width of the box, cut at the box edge.
- The strip uses the same colour as the composer text above it: the default foreground, unstyled.
- The composer grows by one row. It does not take the bar colour or the accent colour.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the composer's bottom fill strip.

## Out of Scope

- The composer's left bar, its background, and its grow rule.
- Other boxes, such as pickers and the command menu.
- Any change to what the composer accepts.

## Impact

- Code: `composer` in `src/tui.rs` (around line 8336), which builds the rows, and `paint_composer_row` (around line 8496).
- Tests: the composer row tests in `src/tui/tests.rs`.
- Specs: `openspec/specs/tui/spec.md` through a delta in this change.
