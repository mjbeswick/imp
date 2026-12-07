# Tasks

## 1. Tests first

- [x] 1.1 Test: the Background modal lists a running child agent and a running job, each with name, step, elapsed time, and last line. Confirm it fails before the change.
- [x] 1.2 Test: `/background` with nothing running says so. Confirm it fails before the change.
- [x] 1.3 Test: Enter opens an agent's transcript or a job's log, and Escape returns to the list. Confirm it fails before the change.
- [x] 1.4 Test: a finished job's row is removed while the modal is open. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Add the Background list, its rows, and the `/background` command (`src/tui.rs`).
- [x] 2.2 Open the list from the status row count, and refresh it while open (`src/tui.rs`).
- [x] 2.3 Enter drills into an agent's transcript or a job's log, Escape returns (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update status row tests that assumed the count does nothing when clicked.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Run an agent and a job, open the Background modal in a real terminal, and record the result in design.md. Superseded by `picker-only`, which removes this modal; not done.
