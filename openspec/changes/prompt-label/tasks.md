# Tasks

## 1. Tests first

- [x] 1.1 Test: the prompt label reads `build>` with no space before `>`. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Remove the space between the agent name and `>` in the prompt label (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update prompt tests that asserted `build >`.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the prompt label in a real terminal.
