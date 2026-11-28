## ADDED Requirements

### Requirement: The autocomplete menu has no left border and no scroll track

The system SHALL draw the slash command menu and the `@` menu without a left border line and without a scroll track, SHALL keep the right border line, SHALL keep the menu scrollable with the selection moving through every item, and SHALL keep the selected row's highlight. This supersedes the left rail and scroll track requirements of the menu change.

#### Scenario: No left line

- **WHEN** the command menu is open
- **THEN** no vertical line is drawn at the left edge of its rows, and the right border line is still drawn

#### Scenario: No scroll track

- **WHEN** the menu has more items than fit
- **THEN** no scroll track is drawn, and the selection can still reach every item

#### Scenario: Selected row

- **WHEN** a row is selected
- **THEN** the row keeps its highlight from the left edge to the right border
