# Design: one-column prompt box padding

## Context

The prompt box is drawn by `boxes::draw_box`, which takes body rows already painted and fills each row across the
full width with the panel colour. The composer in `src/tui.rs` builds the input rows and the footer, adds the indent
to each one, and calls `prompt_box`. Before this change the indent was the two-space string `INDENT` and the input
column was the literal `2` returned by `prompt_width`.

The comparable implementation is the `box-top-terminal` change, which kept its glyph constants in `boxes.rs` and
used them from `tui.rs`. This change follows that pattern: the padding is a named constant in `boxes.rs`, and every
caller reads it.

## Decisions

### One constant for the padding

`boxes.rs` gets `pub(crate) const PAD: usize = 1;`. The indent becomes `pub(crate) fn indent() -> String`, which
returns `" ".repeat(PAD)`. The existing `INDENT` string constant is removed, so no call site can keep a stale width.
`prompt_width` returns `boxes::PAD`. Every place that needs the indent width calls `prompt_width` or `indent()`.

Alternative considered: keep `INDENT` as a `&str` constant set to one space, with a test that its length equals
`PAD`. Rejected, because two constants can drift; a function derived from `PAD` cannot.

### Right padding

The composer reserves one column at the right edge for the caret at the end of a row. The width of the input rows is
`cols - (prompt_width + 1)`, so the text ends one column before the right edge and the last column is the caret or
panel fill. Changing the constant keeps that reserve, so the right padding stays one column and the rest of the row
stays panel fill.

### Places that depend on the indent width

- `composer`: the suggestion row, the input rows, and the footer width, all through `prompt_width`.
- `paint_composer_row`: cuts the indent off each row with `prompt_width`, which is safe because the indent is ASCII spaces.
- `draft_rows_now` and `drawn_caret`: the caret row and column for Up and Down, through `prompt_width`.
- `prompt_box`: the footer row's indent, through `indent()`.
- The composer's wrap width, through `prompt_width`.

The input has no mouse hit targets. The composer pushes no click targets, and the drag selection copies screen text
without mapping columns to the draft, so no hit target needs updating. This is recorded as a judgement call.

### Tests

Tests that asserted the input or footer at column 2, or that asserted the two-space prefix, read `boxes::PAD` and
`boxes::indent()`. Tests for the picker, the command menu and the tool rows keep their own indents, because those
are not the prompt box.

## Risks

- A test that hard-codes `"  "` for a prompt row would fail after the change. Each such test is updated to the
  constant and recorded.
- Terminal width below the reserve: `draft_rows_now` and `composer` already fall back when the width is small, so
  the one-column change does not add a new edge case.
