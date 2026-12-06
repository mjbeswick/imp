# Top edge shows the terminal background

## Why

The top edge of the prompt box is drawn with the theme's `Slot::Background` colour as its glyph foreground, with the
panel colour behind it. The upper half of that cell therefore shows the theme's background RGB. The theme's RGB can
differ from the terminal's real background, so the upper half of the top row looks like a different colour from the
terminal around it. The user wants the upper half of the top row to be the terminal's own background.

## What Changes

- The top edge of every box is a full-width row of `▄` (U+2584, LOWER HALF BLOCK) instead of `▀`.
- The top edge's glyph is drawn with the panel colour as its foreground and the terminal default background, the
  same colours as the bottom edge. The lower half of each top cell shows the panel colour, facing the body, and the
  upper half shows the terminal's own background, because nothing is painted there.
- The bottom edge is unchanged: a full-width row of `▀` in the panel colour on the terminal default background.
- The constant for the bottom edge stays `▀`. The top edge gets its own glyph constant with a clear name.
- With colour off, both edges still return the bare glyphs.
- The input, the footer, the blank row, and the status row are unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the box edges. It supersedes the top edge colour rule of the `box-exact-half`
  requirement. The top edge is no longer drawn in the window colour, and it no longer uses a painted background.

## Out of Scope

- The menus, the picker, and the command menu, which keep their current drawing.
- The theme colours, the panel colour, and the window background colour.
- The input rows, the footer text, and the status row.
- Installing the release binary into `~/.local/bin`. This change builds the release binary only.
