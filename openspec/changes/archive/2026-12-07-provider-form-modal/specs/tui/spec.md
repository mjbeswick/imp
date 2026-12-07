## ADDED Requirements

### Requirement: The provider form is drawn in the modal component

The system SHALL draw the provider form, when editing or adding a provider, inside the same modal component the other pickers and dialogs use, with that component's frame, title row, and footer, and SHALL keep the form's fields, caret, and save and cancel keys unchanged.

#### Scenario: Edit opens the shared modal

- **WHEN** the user edits a provider
- **THEN** the provider form opens inside the shared modal frame, with the same border and title row as other modals

#### Scenario: Add opens the shared modal

- **WHEN** the user adds a provider
- **THEN** the provider form opens inside the same shared modal frame

#### Scenario: Keys unchanged

- **WHEN** the provider form is open inside the modal
- **THEN** the field, caret, save, and cancel keys work as before
