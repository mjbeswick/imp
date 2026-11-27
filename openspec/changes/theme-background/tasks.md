# Tasks

## 1. Tests first

- [ ] 1.1 Test: each theme has a panel colour that differs from the window background and is lighter for dark themes and darker for light themes. Confirm it fails before the change.
- [ ] 1.2 Test: every text colour of every theme reaches 4.5:1 on the window and on the highlight background, border excluded. Confirm it fails for the light themes before the change.
- [ ] 1.3 Test: the composer box uses the theme's panel colour, not the fixed grey. Confirm it fails before the change.

## 2. Implementation

- [ ] 2.1 Add the panel colour to every theme in `src/theme.rs`.
- [ ] 2.2 Darken the failing text tokens in the light themes, keeping each hue.
- [ ] 2.3 Use the panel colour for the composer box and the menus in `src/tui.rs`.

## 3. Existing tests and validation

- [ ] 3.1 Update theme and palette tests that assumed the fixed grey.
- [ ] 3.2 Run `cargo test` and `openspec validate --all --strict`.
- [ ] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check each light and dark theme in a real terminal and record the result in design.md.
