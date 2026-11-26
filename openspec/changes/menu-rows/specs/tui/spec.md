## ADDED Requirements

### Requirement: Autocomplete items start at the rail without a gutter

The system SHALL draw each item of the command menu and the `@` menu flush with the menu's left rail, with no two-space gutter in front of the item's name, and SHALL keep the highlight bar on the rail column.

#### Scenario: No gutter
- **WHEN** the `@` menu lists `@config`
- **THEN** the name starts in the column right after the rail with no extra spaces

#### Scenario: Highlight keeps the rail
- **WHEN** an item is highlighted
- **THEN** the highlight bar sits on the rail column and the name follows it

### Requirement: The menu scroll track sits on the rail

The system SHALL draw the command and `@` menu scroll track in the rail column, over the vertical line, and SHALL NOT draw it in the item text area.

#### Scenario: Track on the rail
- **WHEN** the menu has more items than fit and is scrolled
- **THEN** the track is drawn in the rail column over the vertical line, and no item text is covered by it

#### Scenario: No track when it fits
- **WHEN** every item fits the menu
- **THEN** no track is drawn
