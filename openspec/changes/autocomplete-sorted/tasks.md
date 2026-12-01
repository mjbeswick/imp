# Tasks

## 1. Tests first

- [x] 1.1 Test: the command menu lists every command alphabetically when `/` alone is typed. Confirm it fails before the change.
- [x] 1.2 Test: with `/re` typed, the prefix matches come first and each group is alphabetical. Confirm it fails before the change.

## 2. Implementation

- [x] 2.1 Sort the command menu's matches by prefix flag then label (`src/tui.rs`, `Picker::matches`).

## 3. Existing tests and validation

- [x] 3.1 Update the test that expected `/help` as the first row of the menu (`the_command_menu_has_no_title_or_footer_and_keeps_its_keys`).
- [x] 3.2 Run `cargo test` and `openspec validate autocomplete-sorted --strict`.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the `/` menu order in a real terminal.
