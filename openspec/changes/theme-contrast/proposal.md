# Readable pickers in every theme

## Why

In light themes, picker labels are unreadable. The picker panel takes its fill from the theme's text colour,
so a light theme gets a light panel. The item text, however, is drawn with no theme colour and takes the
terminal's default foreground, which is light in a dark terminal. The result is light text on a light panel.
The same mismatch can reverse in a light terminal with a dark theme. The terminal's block cursor also covers
the first letter of the placeholder title.

## What Changes

- Every picker text run is painted with the active theme: labels in the text colour, descriptions and the
  `current` word in the muted colour, the highlighted row in the select colours, and the `■` marker and the
  accent bar in the accent colour.
- The picker title placeholder is muted and stays readable when the cursor sits on it.
- A contrast check in the test suite fails when any theme's text colour falls below WCAG 4.5:1 against that
  theme's panel, or the select colours fall below 4.5:1.
- The picker's filter cursor is hidden while the filter is empty, so the placeholder's first letter stays
  visible. It returns on the first typed character. **BREAKING** for the cursor-on-open rule in the picker
  spec.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `picker`: the panel requirement gains a text-colour requirement, and the filter cursor requirement changes
  when the filter is empty.

## Out of Scope

- The colours of the theme tables themselves, unless the contrast check shows a theme fails. Those are fixed
  in the same change, one row per theme.
- Composer, transcript, status bar, and diff colours. Those already use their roles.
- The provider form and confirmation prompts.

## Impact

- Code: the picker row and title drawing in `src/tui.rs` (`picker_row`, `overlay`, `boxed`, `styled_state`),
  the cursor placement in the overlay, and `src/theme.rs` for any theme whose contrast fails.
- Tests: the picker colour tests in `src/tui/tests.rs`, and a new contrast test over `THEMES`.
- Specs: `openspec/specs/picker/spec.md`, through a delta in this change.
