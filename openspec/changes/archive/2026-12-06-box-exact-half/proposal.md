# Exact half-cell box edges

## Why

The box edges merged with `box-half-edges` use the glyph `🮄` (U+1FB84, UPPER FIVE EIGHTHS BLOCK). That glyph
fills five eighths of its cell, not half, so the box does not start and end at a half-cell line. The user wants
the edges to be exact half cells, so the box starts and ends at a line that is half a character from the row
it sits beside.

## What Changes

- The top and bottom edges of every box are a full-width row of `▀` (U+2580, UPPER HALF BLOCK). This replaces
  the `🮄` glyph of `box-half-edges`.
- The top edge's glyph is drawn with the window background colour as its foreground and the panel colour as its
  background. The upper half of the top row is the window colour and the lower half is the panel colour, so the
  box starts at the half-cell line.
- The bottom edge's glyph is drawn with the panel colour as its foreground and the terminal's default background.
  The upper half of the bottom row is the panel colour and the lower half is the window colour, so the box ends
  at the half-cell line.
- The colours of both edges are the same as in `box-half-edges`. Only the glyph changes.
- The input, the footer, the blank row between the input and the footer, and the status row are unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for exact half-cell box edges. It supersedes the glyph and the inverted-colour rules
  of the `box-half-edges` requirement. When `box-half-edges` is archived, its glyph text is replaced by this one.

## Out of Scope

- The menus, the picker, and the command menu, which keep their current drawing.
- The theme colours and the window background colour. The window colour comes from the active theme.
- The input rows, the footer text, and the status row.
- Installing the release binary into `~/.local/bin`. This change builds the release binary only.

## Impact

- Code: `src/tui/boxes.rs` (the `EDGE` constant and the comments that name the glyph) and the tests in
  `src/tui/tests.rs` that assert `🮄`.
- Cost: none in rows or columns. Each edge is still one row, one cell per column.

## Superseded (2026-12-06)

Closed without applying its spec. Its `▀` top edge was replaced by `box-top-terminal`, which draws `▄` on the terminal background, as the user-message box shows. Found in the open-change audit against a pty capture of the installed build. Archived with `--skip-specs`.
