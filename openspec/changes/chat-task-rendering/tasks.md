# Tasks

## 1. Tests first

- [ ] 1.1 Test: the finish line row does not start with `~`. Confirm it fails before the change.
- [ ] 1.2 Test: a `task` call with agent and prompt describes as `task reviewer: <prompt>`. Confirm it fails before the change.
- [ ] 1.3 Test: a prompt over 60 characters or with newlines is flattened and cut with `…`. Confirm it fails before the change.
- [ ] 1.4 Test: a `task` call without `agent` describes as `task: <prompt>`.

## 2. Implementation

- [ ] 2.1 Add `Role::Summary` and draw the finish line with it (`src/tui.rs`).
- [ ] 2.2 Add the `task` arm to `describe` (`src/agent.rs`).

## 3. Validation

- [ ] 3.1 Run `cargo test` and `openspec validate chat-task-rendering --strict`.
- [ ] 3.2 Run `./scripts/size.sh` and record the change in the archive commit message.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
