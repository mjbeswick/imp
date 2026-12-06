# Design

## Context

- `composer` in `src/tui.rs` builds the draft block through `block`: a blank row, one row per visible input line, a
  blank row, then the footer. Each input row starts with the bar `▌`, painted in `Role::Info`, or `Role::Error` in yolo mode.
- The box's fill is the panel colour, `Palette::panel_rgb`. `Palette::panel_bg` paints it as a background, and `fill`
  paints each row with it. The block's rows use this fill.
- `layout` draws the composer rows, then `paint_status` as the last screen row. A strip row placed after the
  composer's rows is therefore directly above the status row.

## Decisions

1. **Placement.** The strip is appended to the composer's rows after `block` returns, as the last composer row. It is not
   a row inside `block`, so the block keeps its four rows. Judgement call: append after the block, not inside it.
   Cost if wrong: the strip would move with the block's rows and a future change to `block` would also move it.
2. **Strip colour role.** The glyphs take the box's fill colour, `Palette::panel_rgb`, as their foreground. The
   foreground escape is built from that colour, as `paint` builds its foreground escapes. Judgement call: use the
   panel (fill) role, not the bar colour and not the text colour, because the strip is the box's bottom edge and the
   box's edge is its fill. Cost if wrong: in a theme where the panel colour is too close to the window background, the
   strip is faint.
3. **Background.** The strip row has no background, so it sits on the window background. This is the point of the
   change: the box's edge is drawn as glyphs on the window, not as a panel row. Judgement call: no `fill` on the strip.
   Cost if wrong: the strip row would look like part of the panel.
4. **Width.** The pattern repeats to the box width and is cut to `cols` by `chars().count()`, the same measure every
   other row uses. Judgement call: measure by character count, not display width. Cost if wrong: a glyph that a terminal
   draws wider than one cell misaligns the right edge.
5. **Bar.** The strip row has no bar. The bar stays on the block's rows only.
6. **Growth.** The strip is one extra composer row, so the composer and the transcript above it share one row less.
   The grow rule for text is unchanged.

## Risks

- Risk: the glyphs may be drawn wider than one cell by some terminals, which would misalign the box's right edge.
  The width is checked in the real terminal (task 3.4). The row is cut by character count.
- Risk: a very short terminal loses one row of text space. This is accepted for the strip.

## Expected bytes

A few lines in `composer` and `Palette`. The size change is measured with `./scripts/size.sh` after implementation. No
fixed figure is claimed.
