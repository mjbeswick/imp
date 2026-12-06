# Composer fill strip

## Why

The composer box ends at its footer row, so the box has no bottom edge and looks cut short. A strip of block glyphs
under the box closes it and gives the box a visible bottom.

## What Changes

- The composer draws one strip row between the bottom of the box (its footer row) and the status row. The strip is
  not part of the composer block.
- The strip holds the glyph pattern `🬄🮄🮄🮄🮄🮄🮄🮄🮄🮄🮄`, repeated across the full width of the box and cut at its edge.
- The strip's glyphs take the box's fill colour as their foreground, on the window background. The strip row is not
  painted with the panel background.
- The strip has no left bar.
- The composer block keeps its height. The box grows by exactly one row, the strip.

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

- Code: the draft path of `composer` in `src/tui.rs` appends the strip after `block`, and `fill_strip` paints the glyphs
  in the fill colour.
- Tests: the composer row tests in `src/tui/tests.rs`.
- Specs: `openspec/specs/tui/spec.md` through a delta in this change.

## Superseded (2026-12-06)

Closed without applying its spec. `prompt-simple` removed the composer box, so there is no box to close with a strip. Found in the open-change audit against a pty capture of the installed build. Archived with `--skip-specs`.
