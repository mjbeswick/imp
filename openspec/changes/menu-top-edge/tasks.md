# Tasks

## 1. Tests first

- [ ] 1.1 Test: a half-cell top edge is drawn above the autocomplete's first row, in the prompt box's top-edge style. Confirm it fails before the change.
- [ ] 1.2 Test: the autocomplete draws no left or right line with the edge. Confirm it passes before the change and after it.

## 2. Implementation

- [ ] 2.1 Draw the shared top edge above the autocomplete (`src/tui.rs`, `src/tui/boxes.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update menu tests that assumed no edge row.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the autocomplete edge in a real terminal.
