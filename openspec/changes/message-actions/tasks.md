# Tasks

## 1. Tests first

- [ ] 1.1 Test: clicking a sent message opens the actions modal with Jump, Revert, Copy, and Fork. Confirm it fails before the change.
- [ ] 1.2 Test: Copy copies the message text and toasts. Confirm it fails before the change.
- [ ] 1.3 Test: Fork starts a new session up to that message. Confirm it fails before the change.
- [ ] 1.4 Test: each edit and write records the pre-edit content, and Revert restores it in reverse order. Confirm it fails before the change.
- [ ] 1.5 Test: Revert warns about shell changes, and cancelling changes nothing. Confirm it fails before the change.

## 2. Implementation

- [ ] 2.1 Open the actions modal on a click of a sent message (`src/tui.rs`).
- [ ] 2.2 Record the pre-edit content for edit and write calls in the session log (`src/agent.rs`, `src/store.rs`).
- [ ] 2.3 Implement Jump, Copy, Fork, and Revert with its confirmation (`src/tui.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update tests that assumed a click on a message does nothing.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Click a sent message in a real terminal, try each action, and record the result in design.md.
