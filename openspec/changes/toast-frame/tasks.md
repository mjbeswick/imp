# Tasks

## 1. Tests first

- [x] 1.1 Test: a toast is a bordered frame one row down at the top right, with its variant name as the top-border title in the variant colour. Confirm it fails before the change.
- [x] 1.2 Test: the frame's inside has the window background, not a variant fill. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Draw each toast as the small bordered frame (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update toast tests that asserted the filled variant toast.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Raise a toast in a real terminal and check the frame, and record the result in design.md.
