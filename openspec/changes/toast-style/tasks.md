# Tasks

## 1. Tests first

- [x] 1.1 Test: a toast's top row is the second screen row. Confirm it fails before the change.
- [x] 1.2 Test: no left border line is drawn beside a toast. Confirm it fails before the change.
- [x] 1.3 Test: a toast's background is its variant colour and its text reads on it. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Draw the toast one row down, without the left border, and with the variant fill (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update toast tests that assumed the top row or the left border.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [x] 3.4 Raise a toast in a real terminal and check the position and fill.
