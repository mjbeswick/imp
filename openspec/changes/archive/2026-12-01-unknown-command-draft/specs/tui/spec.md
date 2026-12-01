## ADDED Requirements

### Requirement: An unknown typed command keeps its draft selected

The system SHALL, when Enter is pressed on composer text that matches no command, report it as an unknown command in the error role, and SHALL keep that text in the composer with all of it selected, so that the next printable key replaces it.

#### Scenario: Unknown typed command
- **WHEN** the user types `/bogus` and presses Enter
- **THEN** the reply names `/bogus` as an unknown command in the error role, the composer still holds `/bogus` selected, and typing `/model` replaces it with `/model`

#### Scenario: Clear the kept draft
- **WHEN** the composer holds a selected unknown command and the user presses Backspace
- **THEN** the composer is empty and nothing is sent
