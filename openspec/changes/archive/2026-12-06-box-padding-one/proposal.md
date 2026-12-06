# Prompt box padding is one column

## Why

The prompt box draws its body rows, the input and the footer, two columns in from the left edge. The indent is the
two-space string `INDENT` in `src/tui/boxes.rs`, and the input's column comes from `prompt_width` in `src/tui.rs`,
which returns 2. The user asked for one column of horizontal padding instead of two, so the input and the footer
sit one column in from the left edge and the panel fill keeps one column on the right.

## What Changes

- The prompt box's body rows, the input rows and the footer row, start with one column of panel padding instead of two.
- The input's column is one. The caret, the first character of the input, and the footer's first character all sit in column one.
- One constant, `PAD`, set to 1, defines the padding. The indent of every box body row is `PAD` spaces, and the
  input's column, `prompt_width`, returns `PAD`. Nothing else hard-codes the width.
- The wrap width of the input, the paste width, the caret and selection placement, and the footer width all follow
  from `prompt_width`, so they move with the constant and keep the same one-column reserve at the right edge.
- The panel fill still covers the full row width, so the right padding is the one column the input leaves at the
  right edge, and the rest of the row is panel fill.
- Tests that asserted column 2 for the input and the footer now assert the constant.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement for the prompt box's horizontal padding. It fixes the input and footer columns at one.

## Out of Scope

- The top and bottom edges, which keep their glyphs and colours.
- The picker, the command menu, the tool rows and every other overlay, which keep their own indents.
- The panel colour, the theme colours, and the window background.
- The status row below the box.
- Installing the release binary into `~/.local/bin`. This change builds the release binary only.
- The `composer-style` change, which is not touched.

## Superseded (2026-12-06)

Closed without applying its spec. `prompt-simple` removed the prompt box and its footer. Found in the open-change audit against a pty capture of the installed build. Archived with `--skip-specs`.
