# Tasks

## 1. Tests first

- [x] 1.1 Test: at 24 terminal rows the command menu draws the rows its window holds, so the twelfth command is drawn and highlighted. Confirm it fails before the change.
- [x] 1.2 Test: at a short terminal the menu draws only the rows that fit, and the selection stays visible. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Draw the command menu with the window rows for the terminal height, instead of `PICK_ROWS` (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update menu tests that assumed eight rows.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Scroll the command menu past the eighth row in a real terminal and record the result in design.md.
