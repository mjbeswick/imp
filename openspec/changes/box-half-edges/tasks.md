# Tasks

## 1. Tests first

- [ ] 1.1 Test: the first row of the prompt box is 80 cells of `🮄` (U+1FB84), each with the window colour as its foreground and the panel colour as its background, so the panel fills the lower part of each cell. Confirm it fails before the change.
- [ ] 1.2 Test: the row directly below the footer is 80 cells of `🮄` with the panel colour as the foreground and no background fill, and the status row follows it. Confirm it fails before the change.
- [ ] 1.3 Test: at a width of 12 columns both edges are 12 cells of `🮄`, and every body row is 12 cells wide. Confirm it fails before the change.
- [ ] 1.4 Test: no edge cell takes the panel colour across its whole cell, and no box row starts with `┃`, `╹`, or `▀`. Confirm it fails before the change.
- [ ] 1.5 Test: `draw_box` returns the same rows for the same palette, body, and width, and returns one top edge, the body rows, and one bottom edge. Confirm it fails before the change, because `draw_box` does not exist yet.

## 2. Implementation

- [ ] 2.1 Implement: `src/tui/boxes.rs` with `draw_box`, `fill_row`, and the edge glyph constant. Verify with the tests in section 1 and `cargo test`.
- [ ] 2.2 Implement: `prompt_box` calls `draw_box`, the input and suggestion rows use the two-space indent, and `half_row` and `bar_row` are removed. Verify with `cargo test`.
- [ ] 2.3 Update the existing composer tests that assert `┃`, `╹`, or `▀` to the new indent and edge rows, keeping each assertion's intent. Verify with `cargo test`.

## 3. Validation

- [ ] 3.1 Run `cargo test` in full and record the test count and the result.
- [ ] 3.2 Run `openspec validate box-half-edges --strict` and `openspec validate --all --strict`, and read the full output.
- [ ] 3.3 Run `cargo build --release` and check the output with tmux at 80x24 without installing into `~/.local/bin`.

## 4. Install and real terminal

- [ ] 4.1 Install the release binary into `~/.local/bin`. Not done in this run: the instruction was to build only and not install.
