# Design

## Context

- `src/tui/boxes.rs` holds the one box function, `draw_box`, with `top_edge` and `bottom_edge`. Both edges
  repeat the constant `EDGE`, which is `'\u{1FB84}'` (`🮄`, UPPER FIVE EIGHTHS BLOCK).
- `top_edge` sets the foreground to `theme.rgb(Slot::Background)`, the window colour, and the background to
  `palette.panel_rgb()`. `bottom_edge` sets the foreground to `palette.panel_rgb()` and leaves the background
  at the terminal default. With colour off, both return the bare glyphs.
- The `box-half-edges` change documents these colours as an inversion made for `🮄`, which fills its upper five
  eighths. The arithmetic is the same for `▀`, so the colour code does not need to change.

## The glyph

The glyph is `▀`, U+2580 UPPER HALF BLOCK. It fills the upper half of its cell, so the foreground shows in the
upper half and the background shows in the lower half. Two half blocks make an exact half-cell split with no
partial fill from the font. `🮄` filled five eighths of the cell, so the edge was not a half cell. The user chose
`▀` over `🮄`; the choice is recorded here and in the tasks.

The constant `EDGE` changes from `'\u{1FB84}'` to `'▀'`. Both edges use the constant, so the change is one line.
The module comments that name the glyph change with it.

## The colours

- **Top edge.** The foreground is the window colour and the background is the panel colour. The upper half of the
  top row shows the window colour and the lower half shows the panel colour, facing the box body. The box starts
  at the half-cell line. This matches the code already in `top_edge`.
- **Bottom edge.** The foreground is the panel colour and the background is the terminal default, which is the
  window colour. The upper half shows the panel colour, facing the body, and the lower half shows the window
  colour. The box ends at the half-cell line. This matches the code already in `bottom_edge`.

Because the colours do not change, the edge code only changes its glyph. The tests check the escape sequences
for both edges, so a colour regression still fails.

## Risks

- A font that does not draw `▀` as exactly half a cell would show a slightly uneven line. The check in the tmux
  step reads the escape values only, so the visual result is for the user to confirm in a real terminal.
- Cost if wrong: the constant is the only glyph to change, and the colours are unchanged.
