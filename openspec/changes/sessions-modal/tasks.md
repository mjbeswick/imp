# Tasks

## 1. Tests first

- [x] 1.1 Test: the session footer lists `current directory ctrl+a`, `delete ctrl+x`, and `rename ctrl+r`, and does not list `new`. Confirm it fails before the change.
- [x] 1.2 Test: the title row reads `search sessions` with the cursor at the left and `esc` at the right, and shows no count. Confirm it fails before the change.
- [x] 1.3 Test: a row with a change name shows it muted at the right; a row without one shows nothing there; a narrow row drops the name first. Confirm it fails before the change.
- [x] 1.4 Test: Ctrl+X deletes the highlighted session after confirmation, and Ctrl+D does not delete. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Change `SESSION_ACTIONS` to the three footer actions, with delete bound to Ctrl+X (`src/tui.rs`).
- [x] 2.2 Draw the search-prompt title row in `session_picker` and drop the count from the title.
- [x] 2.3 Read the change name from the session store, adding it as an optional field if absent, and draw it at the right of each row.
- [x] 2.4 Map the title, headings, labels, and footer onto theme slots.

## 3. Existing tests and validation

- [x] 3.1 Update session picker and footer tests that expected `new ctrl+n`, `delete ctrl+d`, or the count title.
- [x] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Open the sessions modal in a real terminal and compare it with the reference image. Record the result in design.md. Superseded by `picker-only`, which removes this modal; not done.

## 4. Live session status

- [ ] 4.1 Show live session status on the session row. Not built. Deferred: the requirement is taken out of this change's spec before the archive, and is proposed again on the picker after `picker-only`.
