## MODIFIED Requirements

### Requirement: A cut description continues on the highlighted row

The system SHALL keep every row on one line in the command and `@` menus and in every picker, the provider, model, and session pickers included, SHALL cut a description that does not fit on its row with `…` at the right edge, SHALL NOT wrap a description onto a second line for the highlighted row or any other row, and SHALL keep each item's description in the description column.

#### Scenario: Description continues
- **WHEN** the command picker highlights `/goal` at 60 columns
- **THEN** its description is cut with `…` at the right edge on the same line and does not continue on a second line

#### Scenario: Other rows stay tight
- **WHEN** a command picker row is not highlighted and its description does not fit
- **THEN** that row keeps one line and its description ends in `…`

#### Scenario: Too long for two lines
- **WHEN** the highlighted description does not fit on one line at 40 columns
- **THEN** the description ends in `…` on that one line and nothing is wrapped

#### Scenario: Short screen
- **WHEN** the fixed box has no spare row
- **THEN** every listed item keeps its row and the highlighted description is cut on its one line

#### Scenario: Provider picker
- **WHEN** the provider picker highlights a provider whose description is too long for its row
- **THEN** the description is cut with `…` at the right edge on the same line and does not continue on a second line
