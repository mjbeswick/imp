# Tasks

## 1. Tests first

- [x] 1.1 Test: `@` after a space or at the start opens the menu with skills first, then files and folders; `@` inside a word does not. Confirm it fails before the change.
- [x] 1.2 Test: the filter after `@` narrows the list; Enter or Tab inserts `@name` or `@path` with a trailing space and closes the menu. Confirm it fails before the change.
- [x] 1.3 Test: Right or Tab opens a folder; Left goes up; a sent message with `@path` is sent unchanged with no attachment. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Open the `@` menu from the composer and build its rows from skills and the directory listing (`src/tui.rs`, `src/store.rs`).
- [x] 2.2 Insert the reference on Tab or Enter, and handle folder navigation (`src/tui.rs`).

## 3. Existing tests and validation

- [x] 3.1 Update any test that expects `@` to be plain text in the composer.
- [x] 3.2 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check `@` in a real terminal with a skill and a folder, and record the result in design.md.

## 4. Hidden directories

- [ ] 4.1 Test: `@` lists a hidden directory such as `.config/` and still omits hidden files such as `.env`. Confirm it fails before the change.
- [ ] 4.2 Implement: list hidden directories in the `@` menu and keep hidden files out (`src/tui.rs`, the Paths listing around the `starts_with('.')` check).
- [ ] 4.3 Run `cargo test`, `openspec validate --all --strict`, and `./scripts/size.sh`, then reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 4.4 Check `@.` in a real terminal and record the result in design.md.
