## ADDED Requirements

### Requirement: Modals fit the terminal

The system SHALL draw every modal row within the terminal width, SHALL cut a help or palette description that does not fit with `…` on the same row, SHALL NOT draw a modal's bottom border over the status line, and SHALL keep a key's description visible at narrow widths by cutting the key text first.

#### Scenario: Help row too long
- **WHEN** a help row's description is wider than the modal at 100 columns
- **THEN** the description is cut with `…` on that row and no part of it appears on the next row

#### Scenario: Mode picker above the status line
- **WHEN** the mode picker is open in a 100-column terminal
- **THEN** its bottom border is on its own row above the status line, and the status line is whole

#### Scenario: Keys modal when narrow
- **WHEN** the keys modal is open in a 48-column terminal
- **THEN** each row shows its description, with the key text cut first
