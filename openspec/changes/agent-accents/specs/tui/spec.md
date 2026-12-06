## ADDED Requirements

### Requirement: Yolo and the shell draft use fixed colours

The system SHALL paint the prompt label and the rule above the input in the error colour while the live mode is `yolo`, and in the success colour while the input is a shell draft, in both cases regardless of the agent. Yolo SHALL take precedence over a shell draft. Every other mode and draft SHALL keep the active agent's colour.

#### Scenario: Yolo uses the error colour
- **WHEN** the live mode is `yolo` and the active agent has its own colour
- **THEN** the prompt label and the rule are in the error colour, not the agent's colour

#### Scenario: Shell draft uses the success colour
- **WHEN** the input begins with `!` and the live mode is not `yolo`
- **THEN** the `shell>` label and the rule are in the success colour, not the agent's colour

#### Scenario: Yolo wins over a shell draft
- **WHEN** the live mode is `yolo` and the input begins with `!`
- **THEN** the label and the rule are in the error colour

#### Scenario: Normal mode keeps the agent colour
- **WHEN** the live mode is not `yolo` and the input does not begin with `!`
- **THEN** the prompt label and the rule are in the active agent's colour
