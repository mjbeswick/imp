## ADDED Requirements

### Requirement: Boxes draw half-cell edges with one reusable function

The system SHALL draw every box with one function that takes the box's body rows and its width and returns the rows of the whole box. The box's top and bottom edges SHALL each be a full-width row of `🮄` (U+1FB84, UPPER FIVE EIGHTHS BLOCK). The panel colour SHALL fill the part of each edge cell that faces the box interior, the window background SHALL show in the rest, and the box SHALL draw no left bar.

#### Scenario: Top edge

- **WHEN** the prompt box is drawn at 80 columns
- **THEN** the first row is 80 cells of `🮄`, its foreground is the window background colour and its background is the panel colour, so the panel fills the lower part of each cell, facing the box body

#### Scenario: Bottom edge

- **WHEN** the prompt box is drawn at 80 columns
- **THEN** the row directly below the footer is 80 cells of `🮄` in the panel colour as the foreground, on the terminal's default background, so the panel fills the upper part of each cell, facing the box body, and the status row follows it directly

#### Scenario: Narrow box

- **WHEN** the box is drawn at a width of 12 columns
- **THEN** both edges are 12 cells of `🮄`, the body rows are 12 cells wide, and the edges are not shortened

#### Scenario: Window background

- **WHEN** the box edges are drawn with colour on
- **THEN** no edge cell takes the panel colour across its whole cell, and the window background shows through the part of each edge that does not face the box body

#### Scenario: No left bar

- **WHEN** the prompt box is drawn with any input
- **THEN** no box row starts with `┃`, `╹`, or `▀`, and the input keeps its column
