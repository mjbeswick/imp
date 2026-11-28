## ADDED Requirements

### Requirement: The autocomplete is laid out like fzf

The system SHALL draw the slash command and `@` autocomplete as a query line followed by the matching rows: the query line shows the typed text after a `>` and the match count `n/m` at its right; each matching row shows a `>` marker when selected, with the selected row carrying the select background across its width; and the letters of each row that match the query SHALL be drawn in the accent colour.

#### Scenario: Query line and count

- **WHEN** the user types `/he` and four commands match out of twenty-seven
- **THEN** the top line reads `> he` with `4/27` at its right

#### Scenario: Matched letters

- **WHEN** the query is `he` and a row is `/help`
- **THEN** the `h` and `e` of the row are drawn in the accent colour

#### Scenario: Selected row

- **WHEN** a row is selected
- **THEN** it shows `>` in its left column and carries the select background across its width

### Requirement: The autocomplete has no side lines

The system SHALL draw the autocomplete with no vertical line at its left or right edge, and SHALL keep its half-cell top edge only where the autocomplete change requires it.

#### Scenario: No side lines

- **WHEN** the autocomplete is open
- **THEN** no vertical line is drawn at its left or right edge
