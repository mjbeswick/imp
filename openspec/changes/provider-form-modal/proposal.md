# The provider form is drawn in the modal component

## Why

Editing a provider opens the provider form with its own frame, `provider_form_overlay`, which is separate from the
modal component the other pickers and dialogs use. The form therefore looks and behaves like a different modal:
its border, title, and footer do not match the rest of the app.

## What Changes

- The provider form is drawn inside the shared modal component, with the same frame, title row, and footer as the
  other modals.
- Its fields, caret, and save and cancel keys stay as they are; only the frame and layout move into the shared
  component.
- Editing a provider and adding one both use the same modal.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: a new requirement that the provider form is drawn in the modal component.

## Out of Scope

- The fields of the provider form, its validation, and the provider list.
- Any other modal's appearance.

## Impact

- Code: `provider_form_overlay` in `src/tui.rs` (around line 8027), and the shared modal drawing used by the picker
  overlay (around line 8126).
- Tests: the provider form tests in `src/tui/tests.rs`.
