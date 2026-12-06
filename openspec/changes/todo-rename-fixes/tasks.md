# Tasks

## 1. Tests first

- [x] 1.1 Test: after the worker resumes or starts a new session, the UI's to-do list is the new session's. Confirm it fails first.
- [x] 1.2 Test: `/rename` leaves the title alone until `Ev::Renamed` arrives. Confirm it fails first.
- [x] 1.3 Test: a session with `next_todo` 2 and an empty list opens and is listed. Confirm it fails first.
- [x] 1.4 Test: `/rename x` and `/todo add y` while streaming print a `saved when the turn ends` line. Confirm it fails first.
- [x] 1.5 Test: `/todo` then a newline then `add x` adds item x. Confirm it fails first.

## 2. Implementation

- [x] 2.1 Send `todos_event` after Resume, NewSession, Fork and ForkAt in the worker (`src/tui.rs`).
- [x] 2.2 Add `Ev::Renamed`; set the title only from it (`src/tui.rs`).
- [x] 2.3 Open a session whose file has `next_todo > 1` (`src/store.rs`).
- [x] 2.4 Note `saved when the turn ends` for `/rename` and `/todo` changes while streaming (`src/tui.rs`).
- [x] 2.5 Match `/todo` followed by any whitespace (`src/tui.rs`).
- [x] 2.6 Move the doc comments back onto `saved_goal` and `send_replay`; write the todos spec Purpose.

## 3. Validation

- [ ] 3.1 Run `cargo test`, `openspec validate --all --strict` and `./scripts/size.sh`; record the size in design.md.
- [x] 3.2 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
