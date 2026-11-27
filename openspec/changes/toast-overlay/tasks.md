# Tasks

## 1. Tests first

- [x] 1.1 Test: a toast draws at the top right with its variant colour on the left border. Confirm it fails before the change.
- [x] 1.2 Test: a second toast waits and shows after the first leaves. Confirm it fails before the change.
- [ ] 1.3 Test: a toast leaves after five seconds, pauses while the pointer is over it, and leaves at once on a click. Confirm it fails before the change.
- [x] 1.4 Test: a failed action shows an error toast with the error text. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Replace the status-line toast with a queued overlay (`src/tui.rs`).
- [ ] 2.2 Add variants and their border colours, the pointer pause, and the click dismiss.

## 3. Existing tests and validation

- [x] 3.1 Update toast tests that expected the status-line toast or the three-second time.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Raise two toasts in a real terminal and check the overlay, the queue, and the pause. Record the result in design.md.
