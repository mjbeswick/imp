# Tasks

## 1. Tests first

- [x] 1.1 Test: a user message's transcript rows sit inside a half-cell top edge and bottom edge. Confirm it fails before the change.
- [x] 1.2 Test: no `>` appears before a user message. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Draw user messages with the shared box function and without the prefix (`src/tui.rs`, `src/tui/boxes.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update transcript tests that assumed the `>` prefix.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [x] 3.4 Send a message in a real terminal and check the box.
