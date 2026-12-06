# Design

## Context

- The prompt box is drawn by `prompt_box` in `src/tui.rs`. It places a blank row, the input rows, a blank row,
  the footer, and then the `half_row`. Each box row starts with the heavy bar `┃` and is filled by `fill`.
- `half_row` draws a heavy up corner `╹` in the bar colour and `▀` cells in the panel colour on the window
  background. The `agent-accents` change, not yet archived, specifies that row.
- `Palette` (`src/tui.rs`) owns the colours. `panel_rgb` returns the panel colour, `panel_bg` returns the fill
  escape, and `theme.rgb(Slot::Background)` returns the window colour. `to_256` gives the 256-colour fallback.
- The prompt box is the only box drawn today. The picker and the command menu have their own layout. The
  user wants later boxes to share one function.

## The glyph

Judgement call on the glyph: the user named `🮄`, U+1FB84. Its Unicode name, checked with
`unicodedata.name`, is UPPER FIVE EIGHTHS BLOCK. The glyph is not a half block. It fills the upper five eighths
of its cell, and the lower three eighths is empty. The user asked for half-character edges, so the visible
strip is five eighths at the bottom edge and three eighths at the top edge, not one half. The exact half blocks
are `▀` (U+2580, upper half) and `▄` (U+2584, lower half). Cost if wrong: the glyph constant is the only place to
change, and the edges become exact half cells.

## The half choice and the inversion

- **Bottom edge: no inversion.** The box body is above the bottom edge. The panel must fill the upper part of the
  cell. `🮄` fills its upper part with its foreground, so the foreground is the panel colour and the background is
  the terminal default (no fill). The panel sits in the upper five eighths, facing the body.
- **Top edge: inverted.** The box body is below the top edge. The panel must fill the lower part of the cell.
  With `🮄` as drawn, the foreground fills the upper part. The foreground must therefore be the window colour,
  and the background the panel colour, so the panel shows in the lower three eighths. The panel colour is then
  the cell background, which the user's spec allowed only as the inversion.

Judgement call: invert the top edge's colours and keep the bottom edge's. The user's rule was to invert when the
glyph fills the half that faces away from the box, and `🮄` fills the upper part, so the top edge faces away.
Cost if wrong: the top edge shows the panel above the box's body instead of below, and the fix is one colour swap
in `draw_box`.

Judgement call: the top edge's window-colour foreground uses the theme's `Slot::Background` RGB, not the terminal
default, because the terminal's default colour cannot be used as a foreground. Cost if wrong: where the terminal's
own background differs from the theme's, the top edge shows a band of a different colour. The theme background is
the colour the picker already paints as the window.

## Colour

- With colour on, the bottom edge is `ESC[38;2;r;g;bm` (or the 256-colour form) with the panel RGB, then `🮄` cells,
  then `ESC[0m`. It has no background escape, so its background is the terminal default.
- The top edge is `ESC[38;…m` with the window RGB, `ESC[48;…m` with the panel RGB, then `🮄` cells, then `ESC[0m`.
- With colour off, both edges are plain `🮄` cells with no escapes, and the body rows have no fill.

## The reusable function

The function lives in a new module `src/tui/boxes.rs`, a child of `tui`, so it can use `Palette` privately.

```rust
/// Draw a box `cols` cells wide: a top edge, the body rows each filled across the full width with the panel, and a bottom edge.
pub(crate) fn draw_box(palette: &Palette, body: &[String], cols: usize) -> Vec<String>
```

- `body` holds painted rows, which the caller builds to `cols` width. Each is filled with the panel and padded to `cols`.
- The result is `1 + body.len() + 1` rows, in order: top edge, body, bottom edge.
- The function is a pure function of its inputs: the same palette, body, and width give the same rows.
- `fill_row(palette, painted, cols)` is extracted from `App::fill` so that both the box and the other App rows
  use one fill. `App::fill` calls it.

## The prompt box

- `prompt_box(input, footer, cols)` builds `[blank, input..., blank, footer]` and calls `draw_box`.
- The input rows start with two spaces of panel fill instead of `┃ `, so the input keeps its column. The
  `prompt_width()` value of 2 is unchanged. Judgement call: the two-column indent stays, so the input and footer do
  not move. Cost if wrong: the input shifts two columns left, which means changing `prompt_width` and the composer
  width.
- `half_row` and `bar_row` are removed. `bar()` is kept for the composer's suggestion row only if still used; the
  suggestion row takes the same two-space indent.
- The accent (bar) colour is still used for the footer agent name, as before.

## Existing tests

Tests that assert `┃`, `╹`, or `▀` on composer rows change to assert the two-space indent and the edge rows. Each
changed assertion keeps its intent: the input column, the fill, and the row order.

## Judgement calls, collected

- Judgement call: the glyph is `🮄` as the user asked, though it fills five eighths and not a half. Cost if wrong:
  exact halves need `▀` and `▄` in `draw_box`.
- Judgement call: the top edge is inverted and the bottom edge is not, because `🮄` fills the upper part. Cost if
  wrong: one colour swap.
- Judgement call: the box has no left bar, and the input keeps its two-column indent. Cost if wrong: the indent
  changes in one place.
- Judgement call: the box's window colour for the top edge comes from the theme's background. Cost if wrong: a band
  of colour at the top edge.
- Judgement call: tests and the implementation are one code commit, because a commit with failing tests would not
  pass `cargo test`. Cost if wrong: the history has no red commit to review.
- Judgement call: the `prompt-simplify` change is not used or merged. Its workspace is not changed. This change
  replaces its intent.
- Judgement call: `agent-accents` is not archived here, so its bar and half-row requirements are not edited. The
  spec note in `proposal.md` says they are reconciled at its archive.
