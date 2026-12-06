# Half-cell box edges and one box function

## Why

The prompt box is a filled panel with a heavy left bar and a half row under its footer. The half row is drawn
by its own code, and it uses an upper half block and a heavy up corner. The user wants the box to read as a
panel that is half a character taller at its top and bottom, with no left bar, and wants every box in the
interface, including menus added later, drawn by one reusable function. The `prompt-simplify` proposal, which
removed the bar and the edge row, is withdrawn, and this change replaces it.

## What Changes

- The prompt box draws a top edge row above its blank row and a bottom edge row below its footer. Each edge is
  a full-width row of the glyph `🮄` (U+1FB84, UPPER FIVE EIGHTHS BLOCK).
- The top and bottom edges show the panel colour in the half of the cell that faces the box interior. The
  bottom edge uses the glyph's own orientation. The top edge inverts the colours, so the panel colour fills
  the lower part of its cell.
- The heavy left bar `┃` is removed from every box row. The input keeps its two-column indent of panel fill.
- The `╹` corner and the `▀` half row are removed. The status row sits directly below the bottom edge.
- One function, `draw_box`, draws every box. It takes the box's body rows and width and returns the rows of
  the whole box, including its edges. The prompt box calls it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for box edges and the reusable box function. It supersedes the composer's heavy bar
  requirement and the half-row requirement in the unarchived `agent-accents` change. When `agent-accents` is
  archived, its bar and half-row requirements are reconciled against this one, and the `prompt-simplify` text
  is not used.

## Out of Scope

- The menus, the picker, and the command menu. They keep their current drawing and may adopt `draw_box` later.
- The theme colours and the window background colour. The window colour comes from the active theme.
- The status row, the footer text, and the agent and mode colours in the footer.

## Impact

- Code: `src/tui/boxes.rs` (new), `prompt_box`, `half_row`, and the composer rows in `src/tui.rs`, and their
  tests in `src/tui/tests.rs`.
- Cost: the box is two rows taller than the input alone, one row on each edge. The glyph is one cell wide.

## Superseded (2026-12-06)

Closed without applying its spec. Its `🮄` edges were replaced by the `▄`/`▀` edges of `box-top-terminal` and the user-message box. Found in the open-change audit against a pty capture of the installed build. Archived with `--skip-specs`.
