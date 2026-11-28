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

### Requirement: The status row shows the model, the mode, and the effort

The system SHALL show the model, the permission mode, and the reasoning effort in the status row, after the path and the token count. Each value SHALL be drawn in the status row's own text, and the row SHALL fit them to its width. This supersedes the footer's model, mode, and effort line, which is removed.

#### Scenario: Values in the status row

- **WHEN** the prompt is drawn with the model `deepseek-flash`, the mode `normal`, and the effort `default`
- **THEN** the status row shows `deepseek-flash`, `normal`, and `default` after the path and the token count

#### Scenario: Narrow status row

- **WHEN** the status row is narrower than its values
- **THEN** the row is cut to its width, and no value is drawn past the right edge
