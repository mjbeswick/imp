## REMOVED Requirements

### Requirement: The autocomplete has a half-cell top edge

This requirement is removed. The autocomplete draws no top edge row.

## MODIFIED Requirements

### Requirement: Autocomplete rows show a description

The system SHALL render every command row as two columns, SHALL put the command name in the left column and its one-line description in the right column, SHALL align the right column across rows, SHALL never truncate the command name, SHALL clip a description that does not fit, SHALL mark the selected row with its `>` marker and the user text colour without a background, and SHALL match the filter against the command name only.

#### Scenario: Two columns
- **WHEN** the user types `/`
- **THEN** `/compact` sits on the left and `compact the conversation now` on the right

#### Scenario: Alignment
- **WHEN** rows of different name lengths are listed
- **THEN** every description starts at the same column

#### Scenario: Narrow terminal
- **WHEN** the box is too narrow for a description
- **THEN** the description is cut and the command name stays whole

#### Scenario: Filter
- **WHEN** the user types `/co`
- **THEN** matching uses the command name, not words in its description

## ADDED Requirements

### Requirement: The autocomplete has no row background

The system SHALL draw the autocomplete rows with no background colour, SHALL draw no top edge above its first row, and SHALL mark the highlighted row with its `>` marker alone.

#### Scenario: No background
- **WHEN** the autocomplete is open with a highlighted row
- **THEN** no row sets a background colour, and the highlighted row begins with `>`

#### Scenario: No top edge
- **WHEN** the autocomplete is open
- **THEN** the row above its first item is the query line, and no half-cell edge row is drawn

### Requirement: The autocomplete query row is a thin line

The system SHALL draw the autocomplete query row as a thin horizontal line in the border colour from the left edge to the match count, which stays at the right in the muted colour, and SHALL NOT draw the `>` prompt or the filter text in that row.

#### Scenario: Thin line to the count
- **WHEN** the autocomplete is open at 80 columns with 37 of 37 matches
- **THEN** the query row is `─` from column 0 up to the count `37/37` at the right edge

#### Scenario: Filter stays in the composer
- **WHEN** the user has typed `/he` in the composer
- **THEN** the query row shows no `he` and no `>`
