# Tasks

## 1. Tests first

- [ ] 1.1 Test: a highlighted provider row whose description is too long stays on one line and ends in `…`. Confirm it fails before the change.
- [ ] 1.2 Test: the model and session pickers keep one line per row when a description does not fit. Confirm it fails before the change, if the picker wraps.

## 2. Implementation

- [ ] 2.1 Stop wrapping picker descriptions in every picker, and cut them with `…` on the row (`src/tui.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update picker tests that assumed a wrapped second line.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the provider picker in a real terminal and record the result in design.md.
