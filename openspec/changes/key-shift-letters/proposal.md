## Why

A shifted letter is dropped in the provider form and in the picker filter when the terminal sends it in the kitty keyboard form. In tmux, `ESC [ 97 ; 2 u` (Shift+a) and `ESC [ 98 ; 2 u` (Shift+b) type nothing, while the same letters typed as plain text work. The key decoder maps every codepoint it does not name to an unknown key, so the letter never reaches the text field.

## What Changes

- The disambiguated key decoder returns the letter for a printable codepoint with no Ctrl or Alt modifier. It uppercases the letter when the Shift bit is set.
- Ctrl+letter, Enter, Tab, Esc, Backspace, and Shift+Enter (Newline) keep their current meaning.
- Codepoints that are not printable keep decoding to an unknown key.

## Scope

- In scope: the key decoder in `src/tui.rs`, its tests in `src/tui/tests.rs`, and the provider form and picker filter that receive the decoded key.
- Out of scope: the kitty protocol negotiation, the plain-text path, and any other key binding.

## Impact

- Affected code: `disambiguated` in `src/tui.rs`, and tests.
- No config, storage, or API change.
