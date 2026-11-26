# Tasks

## 1. Tests first

- [x] 1.1 Test: `/change <name>` records an existing change folder name; `/change` clears it; an unknown name is refused and the reply lists valid names. Confirm it fails before the change.
- [x] 1.2 Test: a sidecar with a change name survives a write and a read, and an old sidecar without the field still loads. Confirm it fails before the change.
- [x] 1.3 Test: `openspec validate <change> --strict` run through bash records the change; `openspec list` records nothing. Confirm it fails before the change.
- [x] 1.4 Test: a session with only chat messages has no change name. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Add the sidecar write for the change name (`src/store.rs`).
- [x] 2.2 Add the `/change` command with its refusal list (`src/tui.rs`).
- [x] 2.3 Detect an `openspec` bash command that names a change folder (`src/agent.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update session tests that assumed the change field is always empty.
- [ ] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Set a change in a real session, and check its label in the sessions picker in a real terminal. Record the result in design.md.
