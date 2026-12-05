## MODIFIED Requirements

### Requirement: The default follows the terminal background

The system SHALL, when no theme is saved, choose `default-light` for a light terminal background and `default` otherwise, SHALL read `COLORFGBG` first, SHALL then ask the chat's terminal with OSC 11 and wait at most 100 ms, and SHALL treat no answer as dark.
The system SHALL keep every key typed while it waits for the answer and handle it as typed after start.

#### Scenario: Light terminal
- **WHEN** no theme is saved and the terminal reports a white background
- **THEN** the session starts in `default-light`

#### Scenario: Silent terminal
- **WHEN** no theme is saved and the terminal does not answer within 100 ms
- **THEN** the session starts in `default` without delay beyond that limit

#### Scenario: Saved choice wins
- **WHEN** a theme is saved
- **THEN** no query is sent and the saved theme is used

#### Scenario: A key typed during the wait
- **WHEN** no theme is saved and the user presses Ctrl+D before the terminal answers
- **THEN** the answer still sets the theme and Ctrl+D quits as it would after start
