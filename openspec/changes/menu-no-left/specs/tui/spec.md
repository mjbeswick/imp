## ADDED Requirements

### Requirement: The autocomplete menu has no side borders and no scroll track

The system SHALL draw the slash command menu and the `@` menu without a left border line, without a right border line, and without a scroll track. The system SHALL keep the menu scrollable with the selection moving through every item, and SHALL keep the selected row's highlight across the full width of the menu. This supersedes the left rail, right border, and scroll track requirements of the menu change.

#### Scenario: No left line

- **WHEN** the command menu is open
- **THEN** no vertical line is drawn at the left edge of its rows

#### Scenario: No right line

- **WHEN** the command menu is open
- **THEN** no vertical line is drawn at the right edge of its rows

#### Scenario: No scroll track

- **WHEN** the menu has more items than fit
- **THEN** no scroll track is drawn, and the selection can still reach every item

#### Scenario: Selected row

- **WHEN** a row is selected
- **THEN** the row keeps its highlight from the left edge to the right edge of the menu
