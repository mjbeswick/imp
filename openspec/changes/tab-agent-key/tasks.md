# Tasks

## 1. Tests first

- [x] 1.1 Test: Tab with an empty draft and no picker changes the active agent; with two agents it returns to the first after the last. Confirm it fails before the change.
- [x] 1.2 Test: Shift+Tab changes the mode and leaves the agent alone; Ctrl+B changes the mode. Confirm it fails before the change.
- [x] 1.3 Test: Tab on a draft beginning with `/` completes the command and does not change the agent; Tab on a draft holding text changes nothing.

## 2. Implementation

- [x] 2.1 Route Tab in the composer: empty draft cycles the agent, a `/` draft completes, other drafts unchanged (`src/tui.rs`).
- [x] 2.2 Route Shift+Tab to the mode cycle, and keep Ctrl+B on it (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update the agent and mode key tests that assumed Shift+Tab cycles the agent.
- [x] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check Tab and Shift+Tab in a real terminal and record the result in design.md.
