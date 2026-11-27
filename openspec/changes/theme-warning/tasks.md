# Tasks

## 1. Tests first

- [x] 1.1 Test: every theme except `mono` reaches 4.5:1 for its warning colour on its own window background and on its own Select highlight, at 24-bit colour. Confirm it fails for the four light themes before the change.
- [x] 1.2 Test: every theme except `mono` has a warning colour whose hue lies between 30 and 42 degrees. Confirm it passes before the change, and that it guards the new values.

## 2. Implementation

- [x] 2.1 Add a `warning` entry to the colour table of every theme in `src/theme.rs`, using the values in design.md, and remove the shared `WARNING` constant.
- [x] 2.2 Make `Slot::Warning` read the active theme's entry in `Theme::rgb`, and leave every other token unchanged.

## 3. Validation and install

- [x] 3.1 Run `cargo test` in full and record the counts.
- [x] 3.2 Run `openspec validate --all --strict` and read the full output.
- [x] 3.3 Reinstall with `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`.
- [ ] 3.4 Check the warning colour in a real terminal, in `default-light` and one dark theme, and record the result in design.md.
