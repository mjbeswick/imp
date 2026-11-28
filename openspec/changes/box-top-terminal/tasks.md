# Tasks

## 1. Tests first

- [ ] 1.1 Test: the first row of the prompt box is 80 cells of `▄` (U+2584), each with the panel colour as its foreground and no background escape sequence. Confirm it fails before the change.
- [ ] 1.2 Test: the top edge row contains no escape sequence that sets the theme background colour. Confirm it fails before the change.
- [ ] 1.3 Test: the row directly below the footer is 80 cells of `▀` with the panel colour as the foreground and the default background, and the status row follows it. Confirm it passes before the change and still passes after it.
- [ ] 1.4 Test: at a width of 12 columns the top edge is 12 cells of `▄` and the bottom edge is 12 cells of `▀`. Confirm it fails before the change.
- [ ] 1.5 Test: with colour off the top edge is a plain row of `▄` and the bottom edge is a plain row of `▀`. Confirm it fails before the change.

## 2. Implementation

- [ ] 2.1 Implement: add a `TOP_EDGE` constant set to `'▄'` in `src/tui/boxes.rs`, keep `EDGE` as `'▀'` for the bottom edge, and change `top_edge` to the panel foreground with no background. Verify with the tests in section 1 and `cargo test`.
- [ ] 2.2 Update the existing tests that asserted the old top-edge glyph and colours in `src/tui/tests.rs`, keeping each assertion's intent. Verify with `cargo test`.

## 3. Validation

- [ ] 3.1 Run `cargo test` in full and record the test count and the result.
- [ ] 3.2 Run `openspec validate box-top-terminal --strict` and `openspec validate --all --strict`, and read the full output.
- [ ] 3.3 Run `cargo build --release` without installing into `~/.local/bin`, and check the top and bottom edge escape values with tmux at 80x30.
