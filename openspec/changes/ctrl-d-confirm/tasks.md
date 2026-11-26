# Tasks

## 1. Tests first

- [x] 1.1 Test: Ctrl+D on an empty composer shows `Ctrl+D again to quit` and does not exit. Confirm it fails before the change.
- [x] 1.2 Test: a second Ctrl+D within two seconds exits; after two seconds it does not. Confirm it fails before the change.
- [x] 1.3 Test: any other key after the first Ctrl+D cancels the pending quit. Confirm it fails before the change.
- [x] 1.4 Test: Ctrl+D with a draft still keeps the draft. Confirm it passes before the change and after it.

## 2. Implementation

- [x] 2.1 Add the pending-quit state and the two-second window for Ctrl+D, beside the Ctrl+C handler (`src/tui.rs`).
- [x] 2.2 Clear the pending quit on any other key.

## 3. Existing tests and validation

- [x] 3.1 Update the Ctrl+D quit test in `src/tui/tests.rs` and `tests/tty.rs` to send the second press.
- [x] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Press Ctrl+D once and then twice in a real terminal, and record the result in design.md.
