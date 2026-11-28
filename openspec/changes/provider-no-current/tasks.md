# Tasks

## 1. Tests first

- [x] 1.1 Test: the provider picker shows no `current` text and no `■` mark. Confirm it fails before the change.
- [x] 1.2 Test: two configured and active providers both show `active`, and neither shows `current`. Confirm it fails before the change.
- [x] 1.3 Test: other pickers, such as the model picker, still mark their current entry. Confirm it passes before the change and after it.

## 2. Implementation

- [x] 2.1 Remove the current marker from provider rows and show `active`, `off`, or `no key` instead (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update provider picker tests that expected `current`.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the provider picker in a real terminal with two providers active, and record the result in design.md.
