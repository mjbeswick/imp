## ADDED Requirements

### Requirement: The autocomplete has a half-cell top edge

The system SHALL draw a half-cell top edge above the autocomplete, using the same top edge as the prompt box: a full-width row of `▄` in the panel colour on the terminal's own background, so the autocomplete reads as a box. The edge is not a vertical line, so the autocomplete still has no left or right line.

#### Scenario: Top edge

- **WHEN** the autocomplete is open
- **THEN** a half-cell top edge is drawn above its first row, in the same style as the prompt box's top edge

#### Scenario: No side lines

- **WHEN** the autocomplete is open
- **THEN** no vertical line is drawn at its left or right edge
