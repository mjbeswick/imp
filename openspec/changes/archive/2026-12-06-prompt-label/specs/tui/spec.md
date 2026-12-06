## ADDED Requirements

### Requirement: The prompt label has no space before its arrow

The system SHALL draw the prompt label as the agent name followed directly by `>`, with no space between the name and the arrow, in the agent's colour, followed by the input. This amends the prompt label of the simpler prompt, which drew `<agent> >` with a space.

#### Scenario: Build label

- **WHEN** the prompt is drawn for the build agent
- **THEN** the label reads `build>` in the agent colour, followed by the input
