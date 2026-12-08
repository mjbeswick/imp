## ADDED Requirements

### Requirement: The autocomplete has a half-cell top edge

The system SHALL draw a half-cell top edge above the autocomplete, using the same top edge as the prompt box: a full-width row of `▄` in the colour of the row beneath it on the terminal's own background, so the autocomplete reads as a box. The edge is not a vertical line, so the autocomplete still has no left or right line.

#### Scenario: Top edge

- **WHEN** the autocomplete is open
- **THEN** a half-cell top edge is drawn above its first row, using the same half-block glyph as the prompt box's top edge

#### Scenario: No side lines

- **WHEN** the autocomplete is open
- **THEN** no vertical line is drawn at its left or right edge

#### Scenario: Border meets the menu surface

- **WHEN** the half-cell edge is visible with colour enabled
- **THEN** its lower half matches the background of the row immediately below it, including a selected result when the query row is hidden

#### Scenario: Border with colour disabled

- **WHEN** the half-cell edge is visible with colour disabled
- **THEN** it uses plain half-block glyphs
