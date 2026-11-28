# Tasks

## 1. Tests first

- [ ] 1.1 Test: a user message's transcript rows sit inside a half-cell top edge and bottom edge. Confirm it fails before the change.
- [ ] 1.2 Test: the `>` prefix stays inside the box. Confirm it passes before the change and after it.

## 2. Implementation

- [ ] 2.1 Draw user messages with the shared box function (`src/tui.rs`, `src/tui/boxes.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update transcript tests that assumed the old user-message rows.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Send a message in a real terminal and check the box.
