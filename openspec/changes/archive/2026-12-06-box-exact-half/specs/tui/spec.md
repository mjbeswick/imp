## ADDED Requirements

### Requirement: Box edges are exact half cells

The system SHALL draw the top and bottom edge of every box as a full-width row of `▀` (U+2580, UPPER HALF BLOCK), so each edge is an exact half cell. The top edge SHALL show the window background colour in the upper half of each cell and the panel colour in the lower half. The bottom edge SHALL show the panel colour in the upper half and the window background in the lower half. This supersedes the `🮄` glyph and the inverted colours of the box half-edge requirement.

#### Scenario: Top edge

- **WHEN** the prompt box is drawn at 80 columns
- **THEN** the first row is 80 cells of `▀`, each with the window background colour as its foreground and the panel colour as its background, so the box starts at the half-cell line

#### Scenario: Bottom edge

- **WHEN** the prompt box is drawn at 80 columns
- **THEN** the row directly below the footer is 80 cells of `▀`, each with the panel colour as its foreground and the terminal's default background, so the box ends at the half-cell line and the status row follows it directly

#### Scenario: Narrow box

- **WHEN** the box is drawn at a width of 12 columns
- **THEN** both edges are 12 cells of `▀` and the edges are not shortened

#### Scenario: Glyph

- **WHEN** the box edges are drawn
- **THEN** every edge cell is U+2580 and no edge cell is U+1FB84

#### Scenario: Colour off

- **WHEN** the box is drawn with colour off
- **THEN** both edges are plain rows of `▀` with no colour escape sequences
