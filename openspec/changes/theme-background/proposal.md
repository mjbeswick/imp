# Theme-aware panel and readable text in every theme

## Why

The composer box and menus fill with a fixed dark grey, so the light themes show a dark box. Several text colours
in the light themes also fail a 4.5:1 contrast check on the window and on the highlight background, so some text is
hard to read.

## What Changes

- Each theme gets a panel colour: a slightly lighter shade of its own background for dark themes, and a slightly
  darker shade for light themes. The composer box, the menus, and the status area use it instead of the fixed grey.
- Every text colour in every theme reaches 4.5:1 on the window background and on the highlight background. Only the
  failing tokens change, and each theme keeps its hue.
- The border colour is a rule colour, not text, so it is excluded from the check.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: new requirements for the theme panel colour and for readable text in every theme.

## Out of Scope

- Adding new themes, or copying any theme from another project.
- Changing the text roles or which slot a line uses.

## Impact

- Code: the theme table in `src/theme.rs` and the panel fill in `src/tui.rs`.
- Tests: the theme contrast tests in `src/theme.rs`, extended to the panel and the text slots.

## Narrowed (2026-12-06)

The panel fills the menus and the user-message boxes; the composer box it named is gone. Found in the open-change audit against a pty capture of the installed build.
