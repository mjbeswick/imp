# Tasks

## 1. Tests first

- [ ] 1.1 Test: the selected picker row has no `▶` in front of it and carries the select background across its width. Confirm it fails before the change.

## 2. Implementation

- [ ] 2.1 Remove the `▶` marker from the selected row of pickers and dialogs (`src/tui.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update picker tests that asserted the `▶` marker.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check a picker in a real terminal.
