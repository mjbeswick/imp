## MODIFIED Requirements

### Requirement: Quitting takes two

The system SHALL show the line `Ctrl+C again to quit` when the user presses Ctrl+C with nothing running and an empty draft, and SHALL exit on a second Ctrl+C within two seconds. The system SHALL also show `Ctrl+D again to quit` when the user presses Ctrl+D on an empty composer with nothing running, and SHALL exit on a second Ctrl+D within two seconds. Any other key SHALL cancel the pending quit.

#### Scenario: Quitting takes two

- **WHEN** nothing runs, the draft is empty, and the user presses Ctrl+C
- **THEN** a line says `Ctrl+C again to quit`, and a second Ctrl+C within two seconds exits

#### Scenario: Ctrl+D asks once

- **WHEN** the composer is empty, nothing runs, and the user presses Ctrl+D
- **THEN** a line says `Ctrl+D again to quit` and the app does not exit yet

#### Scenario: Second Ctrl+D exits

- **WHEN** the user presses Ctrl+D again within two seconds of the first
- **THEN** the app exits

#### Scenario: Other key cancels

- **WHEN** the user presses Ctrl+D and then any other key before a second Ctrl+D
- **THEN** the pending quit is cancelled and the app keeps running

#### Scenario: Ctrl+D keeps a draft

- **WHEN** the composer holds text and the user presses Ctrl+D
- **THEN** nothing happens and the draft stays
