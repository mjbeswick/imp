## ADDED Requirements

### Requirement: Toasts sit one row down with a filled variant background

The system SHALL draw each toast one row below the top of the screen, at the top right, SHALL draw no left border line, and SHALL fill the toast's background with the colour of its variant (`info`, `success`, `warning`, or `error`), with its text in a colour that reads on that fill. This supersedes the top-row position and the variant-coloured left border of the toast overlay change.

#### Scenario: Position

- **WHEN** a toast is shown
- **THEN** its top row is the second row of the screen, at the top right

#### Scenario: No border

- **WHEN** a toast is shown
- **THEN** no left border line is drawn beside it

#### Scenario: Variant fill

- **WHEN** a success toast is shown
- **THEN** its background is the success colour, and its text reads on that colour
