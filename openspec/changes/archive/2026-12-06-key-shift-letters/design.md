## Context

The terminal reports a key in the kitty disambiguated form as `CSI <codepoint> ; <modifier> u`. The modifier value is one more than the bit set, so Shift is bit 1 and Ctrl is bit 4. `decode` in `src/tui.rs` passes these sequences to `disambiguated`. That function handles Ctrl letters (bit 4) and the codepoints 13 (Enter, or Newline with Shift), 9 (Tab), 27 (Esc), and 127 (Backspace). Every other codepoint falls through to `Key::Unknown`. A printable letter sent with Shift therefore never reaches the text field, and the same is true for an unmodified letter sent in this form.

## Cause

`disambiguated` has no arm for printable codepoints. The plain-text path already returns `Key::Char` for printable bytes, so the bug appears only for the kitty form.

## Fix

Add a printable-character arm to `disambiguated`, placed after the existing named keys. When the codepoint is a Unicode scalar that is not a control character, and the Ctrl and Alt bits are clear, return `Key::Char(c)`. When the Shift bit is set, the character is uppercased with `to_uppercase`, taking the first character of the result. Codepoints that are control characters or that cannot be converted to a scalar keep returning `Key::Unknown`. The Ctrl arm, Enter, Tab, Esc, Backspace, and the Shift+Enter Newline are unchanged and run first.

## Alternatives

- Map the shift bit only for ASCII letters. This is simpler, but it would drop shifted non-ASCII letters such as `é`, which the plain-text path already accepts. The general printable rule keeps the two paths consistent.
- Change the picker and the provider form to accept kitty keys directly. This spreads the fix over several call sites and leaves the decoder wrong for every other field.

## Testing

Tests decode the kitty sequences and feed the result to the provider form through `handle_key`, as the existing `up_and_shift_tab_move_back_and_keep_every_fields_text` test does. The decoder tests cover shifted and unshifted letters, Ctrl, and the named control keys.
