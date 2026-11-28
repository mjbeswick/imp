# Tasks

## 1. Tests first

- [x] 1.1 Test: `/btw` shows the answer in a modal and does not add the question or answer to the history. Confirm it fails before the change.
- [x] 1.2 Test: a main turn keeps running while a `/btw` answer is in flight. Confirm it fails before the change.
- [x] 1.3 Test: `/btw` with no question sends nothing and says so. Confirm it fails before the change.
- [x] 1.4 Test: a `/btw` request carries no tool definitions. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Add the side request with no tools and no history write (`src/agent.rs`).
- [x] 2.2 Add the `/btw` command and the answer modal (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update command-list tests that count the slash commands.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Ask a side question during a turn in a real terminal, and record the result in design.md.
