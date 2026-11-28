## ADDED Requirements

### Requirement: The input sits directly under the top edge of the prompt box

The system SHALL draw the prompt box's input rows directly below its top edge, with no blank row between them. The system SHALL leave exactly one blank row between the last input row and the footer. This requirement supersedes the blank row above the input in the composer block.

#### Scenario: Input directly under the top edge

- **WHEN** the prompt box is drawn at 80 columns with a one-line input
- **THEN** the row directly after the top edge is the input row, and that row is not blank

#### Scenario: One blank row above the footer

- **WHEN** the prompt box is drawn with any input
- **THEN** exactly one blank row sits between the last input row and the footer, and the footer row is directly above the bottom edge

#### Scenario: Footer and bottom edge unchanged

- **WHEN** the prompt box is drawn at 80 columns
- **THEN** the footer starts in the input's column, the row directly below the footer is 80 cells of `🮄` as before, and the status row follows the bottom edge directly

#### Scenario: Multi-line input

- **WHEN** the input wraps to several rows inside the box budget
- **THEN** the first input row sits directly under the top edge, the rows follow in order, and one blank row sits between the last of them and the footer
