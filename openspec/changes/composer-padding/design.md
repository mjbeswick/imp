# Design

## Context

- `composer` in `src/tui.rs` (around line 8336) builds one row per visible line of the input. Each row starts with the
  bar `▌` painted in `Role::Info`, or `Role::Error` in yolo mode.
- The text after the bar is unstyled, so the composer text uses the terminal's default foreground. Selection and the
  caret are the only styled parts.
- `paint_composer_row` (around line 8496) fills each row to the full width with `self.fill`.

## Decisions

1. **Strip row.** One extra row after the last text row, holding the glyph pattern repeated to the box width and cut
   at the edge. Judgement call: repeat to full width, not a fixed 11 glyphs, because the strip's purpose is to extend
   the box. Cost if wrong: a box whose width changes shows a cut pattern at the edge.
2. **Colour.** Unstyled, so it uses the default foreground, the same as the composer text above. Judgement call: match
   the text, not the bar. Cost if wrong: a theme with a tinted text colour needs a separate choice later.
3. **Bar and background.** The strip row keeps the composer background. Its left edge has no bar, so the bar stays a
   single column on the text rows only. Judgement call: no bar on the strip. Cost if wrong: the bar looks cut short.
4. **Growth.** The strip counts as one row for the composer's height. The grow rule for text is unchanged.

## Risks

- Risk: the glyphs may be drawn wider than one cell by some terminals, which would misalign the box's right edge.
  The width is checked in the real terminal (task 3.4). The row is cut by display width, not byte count.
- Risk: a very short terminal loses one row of text space. This is accepted for the padding.

## Expected bytes

A few lines in `composer`. The size change is measured with `./scripts/size.sh` after implementation. No fixed figure
is claimed.
