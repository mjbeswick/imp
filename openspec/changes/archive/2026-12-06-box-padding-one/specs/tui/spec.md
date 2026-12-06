## ADDED Requirements

### Requirement: Prompt box pads its input and footer one column from each edge

The system SHALL draw the prompt box's body rows, the input rows and the footer row, one column in from the left edge, with one column of panel fill on the left. The input's column SHALL be column one. The system SHALL keep one column of panel fill on the right edge of the input rows, so the input's text ends one column before the right edge. The footer SHALL start in the input's column. The panel fill SHALL cover the full width of every body row.

#### Scenario: Input column

- **WHEN** the prompt box is drawn at 80 columns with the input `hello` and the caret at its end
- **THEN** the first character `h` is in column one, and column zero of that row is panel fill

#### Scenario: Footer column

- **WHEN** the prompt box is drawn at 80 columns
- **THEN** the footer's first character is in column one, the same column as the input

#### Scenario: Right padding

- **WHEN** the prompt box is drawn at 80 columns with a line of input long enough to wrap
- **THEN** no input row has text in its last column, and the last column of each body row is panel fill

#### Scenario: Full-width fill

- **WHEN** the prompt box is drawn at 80 columns with colour on
- **THEN** every body row is 80 cells wide and is filled with the panel colour from its first cell to its last
