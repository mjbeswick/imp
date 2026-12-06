# Design: a gap line between the autocomplete menu and the prompt box

## Context

The prompt box is drawn by `prompt_box` in `src/tui.rs`, which calls `draw_box` in `src/tui/boxes.rs`. `draw_box`
puts a top edge row first, then the body rows, then a bottom edge. The top edge is `TOP_EDGE`, U+2584 LOWER HALF
BLOCK (`▄`), drawn in the panel colour as its foreground, so the panel fills the lower half of each cell facing
the body. The bottom edge is `EDGE`, U+2580 UPPER HALF BLOCK (`▀`).

The autocomplete menu is drawn above the prompt box by `command_menu` in `src/tui.rs`. It has no top or bottom
edge of its own. The menu and the box therefore meet at the box's top edge row.

## Decisions

- **The glyph is `│`, U+2502 BOX DRAWINGS LIGHT VERTICAL.** It is a thin vertical line, drawn across the full
  width of the box as one cell per column. It is a single-cell glyph, so the row width is exact at every
  column count. Judgement call: a light vertical rather than a half block, because the user asked for a thin
  centre line. Cost if wrong: the glyph constant is the only place to change, and one test pins it.
- **The colour is the window background colour.** The `│` is the foreground, and the row sets no background, so
  the terminal's own background shows around it. The window background is the colour of the area behind the
  box. Drawn in that colour, the line matches the window, so it reads as a gap rather than as a rule. Judgement
  call: the window colour comes from the same source as the existing top edge colour in `draw_box`, which does
  not use the theme background, because the theme background can differ from the terminal's real background.
  Cost if wrong: the line shows as a faint band of a different colour from the window, and the fix is one
  colour source change in `boxes.rs`.
- **The top edge `▄` is replaced only while the menu is open.** `prompt_box` takes a flag, or the box takes the
  menu state, that selects the top row. The bottom edge, the body rows, and the footer are unchanged. When the
  menu is closed, `draw_box` draws `▄` exactly as before. Judgement call: the flag is passed by the caller, not
  stored in the box, so the box stays a pure function of its inputs. Cost if wrong: a stale top row after the
  menu closes, which the "Top edge after the menu closes" scenario catches.
- **Row count does not change.** The centre line takes the top edge's row, so the box keeps its height. Nothing
  below the box moves when the menu opens or closes.
- **Colour off.** With colour off there is no foreground colour to set, so the top row is 80 cells of `│`
  with no escape codes, the same way `top_edge` returns plain glyphs when the palette is off.

## Files

- `src/tui/boxes.rs`: a constant for the centre line glyph `│`, and a top row builder that draws it in the window
  colour when the menu is open. `draw_box` takes the top row choice or calls the builder.
- `src/tui.rs`: `prompt_box` passes whether the autocomplete menu is open.
- `src/tui/tests.rs`: tests for the scenarios.

## Validation

- Tests for each scenario, written first and seen to fail before the change.
- `cargo test`, then `openspec validate --all --strict`.
- Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- A tmux check: open the autocomplete in a real terminal session, confirm the centre line sits between the menu
  and the prompt, close it, and confirm the top edge returns. Record the result in this file.

## Check result

Run at 80 columns by 30 rows in tmux, with the built binary installed at `~/.local/bin/imp`.

- With `/` typed and the command menu open, the box's top row is 80 cells of `│` (U+2502), each drawn in the
  window background colour (`38;2;26;28;34`). No `▄` is on that row. The menu rows above it are 80 cells wide.
- After the input is cleared and the menu closes, the top row is 80 cells of `▄` (U+2584) in the panel colour
  (`38;2;37;39;45`). The box's height is checked by the frame test, not by this capture.
