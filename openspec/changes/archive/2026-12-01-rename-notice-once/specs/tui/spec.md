## MODIFIED Requirements

### Requirement: Command replies are consistent

The system SHALL report an unknown command or value in the error role with the nearest command or the valid values, SHALL confirm a setting change as `{setting}: {value}` in both front-ends, and SHALL confirm a rename once, after the session has been renamed, and report a failed rename in the error role instead.

#### Scenario: Unknown value
- **WHEN** the user runs `/verbosity loud` or `/nope`
- **THEN** the reply is in the error role and names the valid values or the nearest command

#### Scenario: Toggle feedback
- **WHEN** the user runs `/think`
- **THEN** both front-ends reply `thinking: on` or `thinking: off`

#### Scenario: Rename confirmed once
- **WHEN** the user runs `/rename walk two` and the rename is saved
- **THEN** exactly one line reads `renamed to "walk two"`

#### Scenario: Rename that fails
- **WHEN** the user runs `/rename walk two` and the save fails
- **THEN** the transcript shows an error line and no `renamed to` line
