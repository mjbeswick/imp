## ADDED Requirements

### Requirement: The selected row is marked only by its highlight

The system SHALL mark the selected row of a picker or dialog with the select background across its width, and SHALL NOT draw a `▶` marker in front of it. This amends the bordered modal frame, which drew `▶` on the highlighted row.

#### Scenario: Selected row

- **WHEN** a picker is open and a row is selected
- **THEN** the row carries the select background across its width and no `▶` is drawn before it

#### Scenario: Other rows

- **WHEN** a row is not selected
- **THEN** it has no marker and no select background
