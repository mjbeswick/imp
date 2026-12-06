# Tasks

## 1. Tests first

- [x] 1.1 Test: the first row of the prompt box is 80 cells of `▀` (U+2580), each with the window background colour as its foreground and the panel colour as its background. Confirm it fails before the change.
- [x] 1.2 Test: the row directly below the footer is 80 cells of `▀` with the panel colour as the foreground and the default background, and the status row follows it. Confirm it fails before the change.
- [x] 1.3 Test: at a width of 12 columns both edges are 12 cells of `▀`. Confirm it fails before the change.
- [x] 1.4 Test: no edge cell is U+1FB84, and with colour off both edges are plain rows of `▀`. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Implement: change `EDGE` in `src/tui/boxes.rs` to `'▀'` and update the comments that name the glyph. Verify with the tests in section 1 and `cargo test`.
- [x] 2.2 Update the existing tests that assert `🮄` in `src/tui/tests.rs` to `▀`, keeping each assertion's intent. Verify with `cargo test`.

## 3. Validation

- [x] 3.1 Run `cargo test` in full and record the test count and the result.
- [x] 3.2 Run `openspec validate box-exact-half --strict` and `openspec validate --all --strict`, and read the full output.
- [x] 3.3 Run `cargo build --release` without installing into `~/.local/bin`, and check the top and bottom edge escape values with tmux at 80x30.
