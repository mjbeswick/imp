# Tasks: shifted letters in the kitty keyboard form

## 1. Tests

- [x] 1.1 Test: `ESC [ 97 ; 2 u` decodes to `Key::Char('A')` and `ESC [ 98 ; 2 u` decodes to `Key::Char('B')`. Covered by `disambiguated_letters_keep_their_case_and_ctrl`.
- [x] 1.2 Test: `ESC [ 97 u` decodes to `Key::Char('a')`, and `ESC [ 97 ; 5 u` still decodes to `Key::Ctrl('a')`. Covered by `disambiguated_letters_keep_their_case_and_ctrl`.
- [x] 1.3 Test: Enter, Tab, Esc, Backspace, and Shift+Enter decode as before. Covered by `disambiguated_control_keys_are_unchanged_by_the_letter_fix`.
- [x] 1.4 Test: decoding `ESC [ 97 ; 2 u` and `ESC [ 98 ; 2 u` into the provider form puts `Ab` in the base field. Covered by `shifted_letters_in_the_provider_form_type_capitals`.
- [x] 1.5 Test: `ESC [ 97 ; 2 u` in the picker filter gives `A`. Covered by `a_shifted_letter_in_the_picker_filter_types_its_capital`.

## 2. Implementation

- [x] 2.1 Implement: `disambiguated` in `src/tui.rs` returns `Key::Char` for a printable codepoint with no Ctrl or Alt bit, uppercased when Shift is set, and keeps `Key::Unknown` for other codepoints.

## 3. Validation

- [x] 3.1 Run `cargo test` and confirm every test passes.
- [x] 3.2 Run `openspec validate key-shift-letters --strict` and `openspec validate --all --strict`, and confirm no warnings.

## 4. Install

- [x] 4.1 Run `cargo build --release && install -m 755 target/release/imp ~/.local/bin/imp`, then confirm `cmp target/release/imp ~/.local/bin/imp` reports no difference.
- [x] 4.2 In tmux, open `/provider`, press Ctrl+E, send `ESC [ 97 ; 2 u`, and confirm the base field shows `A`.
