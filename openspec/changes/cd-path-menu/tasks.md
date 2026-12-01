# Tasks

## 1. Tests first

- [ ] 1.1 Test: choosing `/cd` with Tab leaves `/cd ` in the composer and opens no picker. Confirm it fails before the change.
- [ ] 1.2 Test: with `/cd ~/Pro` typed, the menu lists folders whose names contain `Pro`, each as `name/`, and no files. Confirm it fails before the change.
- [ ] 1.3 Test: Tab on a folder row sets the composer to `/cd <absolute path>/` and lists that folder's children. Confirm it fails before the change.
- [ ] 1.3b Test: after Tab completes `~/Projects/imp/`, the menu lists its folders and the next Tab completes the next segment. Confirm it fails before the change.
- [ ] 1.4 Test: Enter on a folder row changes the root to that folder and closes the menu. Confirm it fails before the change.
- [ ] 1.5 Test: bare `/cd` reports the root as `/cwd` does and opens no picker. Confirm it fails before the change.
- [ ] 1.6 Test: a typed path that names no folder opens no menu, and Enter runs it. Confirm it passes before the change and after it.

## 2. Implementation

- [ ] 2.1 Remove `cd` from the value-picker table and add `PickKind::CdPath` with `sync_cd` (`src/tui.rs`).
- [ ] 2.2 Handle typing, Tab, and Enter for the path menu; draw it with the command menu (`src/tui.rs`).
- [ ] 2.3 Report the root for bare `/cd`; remove the `/cd` browser and any unused `PickKind::Dir` code (`src/tui.rs`).

## 3. Existing tests and validation

- [ ] 3.1 Update the tests that opened the `/cd` browser (`cd_with_no_argument_opens_the_browser_modal`, the browser navigation tests).
- [ ] 3.2 Run `cargo test` and `openspec validate cd-path-menu --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check `/cd` in a real terminal.
