## ADDED Requirements

### Requirement: The autocomplete menu has no left border

The system SHALL draw the slash command menu and the `@` menu without a left border line, SHALL keep the right border line, SHALL keep the scroll track in the left column with no line beside it, and SHALL keep the selected row's highlight. This supersedes the left rail requirements of the menu change.

#### Scenario: No left line

- **WHEN** the command menu is open
- **THEN** no vertical line is drawn at the left edge of its rows, and the right border line is still drawn

#### Scenario: Scroll track in the left column

- **WHEN** the menu has more items than fit and is scrolled
- **THEN** the scroll track is drawn in the left column, with no line beside it

#### Scenario: Selected row

- **WHEN** a row is selected
- **THEN** the row keeps its highlight from the left column to the right border
