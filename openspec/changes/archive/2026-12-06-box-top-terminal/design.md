# Design

## Context

- `src/tui/boxes.rs` holds the one box function, `draw_box`, with `top_edge` and `bottom_edge`. Both edges
  currently repeat the constant `EDGE`, which is `'\u{2580}'` (`▀`, UPPER HALF BLOCK).
- `top_edge` sets the foreground to `palette.theme.rgb(Slot::Background)` and the background to
  `palette.panel_rgb()`. `bottom_edge` sets the foreground to `palette.panel_rgb()` and leaves the background at
  the terminal default. With colour off, both return the bare glyphs.
- `box-exact-half` set the top edge's upper half to the theme's background RGB. That RGB is taken from the active
  theme, so it can differ from the terminal's real background.

## The glyph

`▄`, U+2584 LOWER HALF BLOCK, fills the lower half of its cell. With the panel colour as the foreground and the
terminal default as the background, the lower half is the panel colour and the upper half is unpainted, so the
terminal shows its own background there. `▀` with the same colours would put the panel colour in the upper half,
which is the bottom edge's arrangement and is not what the top edge needs.

The top edge gets its own constant, `TOP_EDGE`, set to `'▄'`. The bottom edge keeps `EDGE`, set to `'▀'`. Splitting
the constant names the two glyphs and keeps the two edges from sharing one value by accident.

## The colours

- **Top edge.** The foreground is the panel colour and the background is the terminal default. No background escape
  is written, so the upper half of each cell shows the terminal's own background. The lower half shows the panel
  colour, facing the body below.
- **Bottom edge.** Unchanged. The foreground is the panel colour and the background is the terminal default, so the
  upper half shows the panel colour, facing the body above.

## Why the theme's background RGB is not used

The theme's `Slot::Background` RGB is a value the theme file declares. The terminal's real background is set by
the terminal emulator and may be a different colour. Painting the upper half with the theme's RGB makes the top row
show a colour the terminal does not use elsewhere. Leaving the upper half unpainted shows the terminal's own
background, whatever it is, so the top half matches the terminal around the box.

## Risks

- The upper half shows whatever the terminal paints by default. A terminal with a background image or
  transparency shows that default there, which is the intended result.
- The visual result depends on the font drawing `▄` as an exact lower half of its cell. The tmux check reads the
  escape values only. The user confirms the look in a real terminal.
- Cost if wrong: the top edge is two constants and one colour line in `top_edge`. The bottom edge is unchanged.
