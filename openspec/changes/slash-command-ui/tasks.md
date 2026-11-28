# Tasks

## 1. Tests first

- [x] 1.1 Test: `/effort ` offers the matching effort levels inline. Confirm it fails before the change.
- [x] 1.2 Test: `/change ` offers matching change folder names. Confirm it fails before the change.
- [x] 1.3 Test: `/cd` with no argument opens the browser modal. Confirm it passes before the change and after it.
- [x] 1.4 Test: `/help` opens a scrollable modal. Confirm it fails before the change.
- [x] 1.5 Test: `/new` acts at once and shows a toast. Confirm it fails before the change, if it does not toast.

## 2. Implementation

- [x] 2.1 Autocomplete the arguments of `/effort`, `/verbosity`, `/mode`, `/change`, `/skill`, `/agent`, `/theme`, and `/provider` (`src/tui.rs`).
- [x] 2.2 Open `/help` in a scrollable modal, and open long `/diff` output in one (`src/tui.rs`).
- [x] 2.3 Toast the confirmation of the immediate commands (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update command tests that assumed transcript output for `/help`.
- [x] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Try each style in a real terminal and record the result in design.md.
