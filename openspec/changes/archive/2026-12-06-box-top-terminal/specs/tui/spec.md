## ADDED Requirements

### Requirement: Top edge shows the terminal background above the panel

The system SHALL draw the top edge of every box as a full-width row of `▄` (U+2584, LOWER HALF BLOCK). Each cell SHALL have the panel colour as its foreground and the terminal default background, with no background colour escape sequence, so the upper half of each top cell shows the terminal's own background and the lower half shows the panel colour. The top edge SHALL NOT use the theme's background colour. This supersedes the top edge colour rule of the `box-exact-half` requirement.

#### Scenario: Top edge glyph and colours

- **WHEN** the prompt box is drawn at 80 columns with colour on
- **THEN** the first row is 80 cells of `▄`, each with the panel colour as its foreground and no background colour escape sequence

#### Scenario: Top edge does not use the theme background

- **WHEN** the top edge is drawn with colour on
- **THEN** the row contains no escape sequence that sets the theme background colour and no background colour escape sequence at all

#### Scenario: Bottom edge

- **WHEN** the prompt box is drawn at 80 columns with colour on
- **THEN** the row directly below the footer is 80 cells of `▀`, each with the panel colour as its foreground and the terminal default background, so the box ends at the half-cell line and the status row follows it directly

#### Scenario: Narrow box

- **WHEN** the box is drawn at a width of 12 columns
- **THEN** the top edge is 12 cells of `▄` and the bottom edge is 12 cells of `▀`, and neither edge is shortened

#### Scenario: Colour off

- **WHEN** the box is drawn with colour off
- **THEN** the top edge is a plain row of `▄` and the bottom edge is a plain row of `▀`, with no colour escape sequences
