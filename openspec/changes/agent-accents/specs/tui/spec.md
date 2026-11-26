## MODIFIED Requirements

### Requirement: The composer is a filled block with an accent bar

The system SHALL draw the composer as one full-width block filled with the composer's panel background on every row, SHALL draw a heavy `┃` bar on the block's left edge on every row of the block in the active agent's colour, SHALL leave one blank row above and one below the input inside the block, SHALL place the footer row inside the block below the blank row, and SHALL draw no prompt glyph before the input.

#### Scenario: Block with blank rows
- **WHEN** the session is idle and the input is empty
- **THEN** the block shows the caret at the input's start with a blank row above and below it, and every block row is filled with the panel background

#### Scenario: Full-width fill
- **WHEN** any block row is drawn at any width
- **THEN** the panel background runs from the block's left edge to the right edge of the terminal, with no gap

#### Scenario: Bar spans the block in the agent colour
- **WHEN** the block holds the input, the blank rows, and the footer row, and neither yolo nor a shell draft is active
- **THEN** the heavy bar `┃` is drawn on every block row in the active agent's colour, one cell wide, with the input in the same column as before the change

#### Scenario: No separate row below the block
- **WHEN** the block is drawn
- **THEN** no row is drawn between the block's footer row and the status row, so the status row directly follows the block

## ADDED Requirements

### Requirement: Yolo and the shell draft use fixed colours

The system SHALL paint the composer's thin bar and the footer's agent name in the error colour while the live mode is `yolo`, and in the success colour while the input is a shell draft, in both cases regardless of the agent. Yolo SHALL take precedence over a shell draft. Every other mode and draft SHALL keep the active agent's colour.

#### Scenario: Yolo uses the error colour
- **WHEN** the live mode is `yolo` and the active agent has its own colour
- **THEN** the composer bar on every block row and the footer agent name are in the error colour, not the agent's colour

#### Scenario: Shell draft uses the success colour
- **WHEN** the input begins with `!` and the live mode is not `yolo`
- **THEN** the composer bar on every block row and the footer name `Shell` are in the success colour, not the agent's colour

#### Scenario: Yolo wins over a shell draft
- **WHEN** the live mode is `yolo` and the input begins with `!`
- **THEN** the bars and the footer name are in the error colour

#### Scenario: Normal mode keeps the agent colour
- **WHEN** the live mode is not `yolo` and the input does not begin with `!`
- **THEN** the composer bar and the footer agent name are in the active agent's colour
