# Tasks

## 1. Tests first

- [x] 1.1 Test: with the autocomplete open, the prompt's top row is a full-width `─` in the window background colour on the panel background. Confirm it fails before the change.
- [x] 1.2 Test: with the autocomplete closed, the top edge is unchanged. Confirm it passes before the change and after it.

## 2. Implementation

- [x] 2.1 Draw the horizontal divider while the autocomplete is open (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update prompt-gap tests that asserted the centre line.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Open the autocomplete in a real terminal and check the divider.
