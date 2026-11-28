# Tasks

## 1. Tests first

- [ ] 1.1 Test: with the autocomplete menu open, the prompt box's top row is 80 cells of `│` in the window background colour. Confirm it fails before the change.
- [ ] 1.2 Test: with the autocomplete menu closed, the prompt box's top row is 80 cells of `▄` in the panel colour. Confirm it passes before the change and after it.
- [ ] 1.3 Test: the prompt box has the same number of rows with the menu open and closed, and the rows below the top row are identical. Confirm it fails before the change.
- [ ] 1.4 Test: at 20 columns with the menu open, the top row is 20 cells of `│`. Confirm it fails before the change.

## 2. Implementation

- [ ] 2.1 Add the centre line glyph constant `│` (U+2502) and the top row builder in `src/tui/boxes.rs`.
- [ ] 2.2 Pass the autocomplete menu state into `prompt_box` in `src/tui.rs`, and select the top row from it.
- [ ] 2.3 Keep the colour off path: with colour off, the top row is plain `│` cells with no escape codes.

## 3. Existing tests and validation

- [ ] 3.1 Update prompt box tests that assumed the top row is always the top edge.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the gap line in a tmux session: the line shows while the menu is open and the top edge returns when it closes. Record the result in design.md.
