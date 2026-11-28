## ADDED Requirements

### Requirement: The prompt is a rule, an agent label, and the input

The system SHALL draw the prompt as one full-width rule line in the active agent's colour (fixed red in yolo, fixed green in shell mode), then one row with the agent name in that colour, a `>`, and the input after it, with no panel fill and no half-cell edges. The model, mode, and effort SHALL stay in the status row below. This supersedes the prompt box design of the box changes.

#### Scenario: Rule and label

- **WHEN** the prompt is drawn for the build agent
- **THEN** a full-width rule line in the agent colour is drawn, followed by `build >` in that colour and the input

#### Scenario: No box

- **WHEN** the prompt is drawn
- **THEN** no panel fill and no half-cell edge row are drawn around it

#### Scenario: Status row

- **WHEN** the prompt is drawn
- **THEN** the model, mode, and effort are shown in the status row below it
