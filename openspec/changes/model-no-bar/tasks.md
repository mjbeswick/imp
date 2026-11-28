# Tasks

## 1. Tests first

- [x] 1.1 Test: the model picker's selected row has no left accent bar and its highlight spans the width. Confirm it fails before the change.
- [x] 1.2 Test: another picker's selected row keeps its left accent bar. Confirm it passes before the change and after it.

## 2. Implementation

- [x] 2.1 Draw the model picker's selected row without the left accent bar (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update model picker tests that asserted the bar.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [x] 3.4 Open the model picker in a real terminal and check the selected row.
