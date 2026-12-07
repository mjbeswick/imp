# Tasks

## 1. Tests first

- [x] 1.1 Test: editing a provider draws the form with the shared modal frame and title row. Confirm it fails before the change.
- [x] 1.2 Test: adding a provider draws the form with the same shared modal frame. Confirm it fails before the change.
- [x] 1.3 Test: the form's fields, caret, save, and cancel keys work unchanged inside the modal. Confirm it passes before the change and after it.

## 2. Implementation

- [x] 2.1 Draw the provider form through the shared modal component in place of `provider_form_overlay` (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update provider form tests that assumed the old frame.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Edit a provider in a real terminal and record the result in design.md. Superseded by `picker-only`, which removes this modal; not done.
