## MODIFIED Requirements

### Requirement: The modal footer shows shortcut keys

The system SHALL draw a footer bar at the bottom of a picker box when the picker declares row actions, SHALL fill the bar with the panel background, SHALL list each action as its name and its key with the key muted, SHALL place the first action at the left and the others at the right in declaration order, and SHALL draw no key-hint text elsewhere in the picker.

#### Scenario: Sessions footer
- **WHEN** the session picker is open
- **THEN** the footer bar lists `current directory ctrl+a` at the left and `delete ctrl+x` and `rename ctrl+r` at the right

#### Scenario: No actions
- **WHEN** a picker declares no row actions
- **THEN** no footer bar is drawn and the box keeps its height

## ADDED Requirements

### Requirement: The session picker title row is a search prompt

The system SHALL draw the session picker's title row as the search prompt `search sessions` with the filter cursor at its left, SHALL draw `esc` at the right of the same row, and SHALL NOT show the listed-of-total count in the title row.

#### Scenario: Empty filter
- **WHEN** the session picker opens with no filter text
- **THEN** the title row reads `search sessions` with the cursor at the left and `esc` at the right

#### Scenario: Count not shown
- **WHEN** the picker lists 20 of 101 sessions
- **THEN** the title row does not show a count

### Requirement: Session rows show their change name

The system SHALL draw a session's change name, when the session has one, muted at the right of its row or immediately before its live status label, SHALL omit the change label when no change name is set, and SHALL drop that name before cutting the session title when the row is narrow.

#### Scenario: Row with a change name
- **WHEN** a session has no live status label and belongs to the change `settings-window-usability`
- **THEN** its row shows `settings-window-usability` muted at the right edge

#### Scenario: Row without a change name
- **WHEN** a session has neither a change name nor a live status label
- **THEN** its row shows nothing at the right edge

#### Scenario: Narrow row
- **WHEN** a row is too narrow for both its title and its change name
- **THEN** the change name is dropped and the title is kept whole where it fits

### Requirement: Session rows show live status

The system SHALL show `Working` while a live session is processing a turn, `Waiting for input` while it awaits an answer to a pending question, and `Needs approval` while it awaits permission. The system SHALL render the status as right-aligned text on the same line as the session title, including with colour disabled. An idle session or a saved session without a live state SHALL omit the status label.

#### Scenario: Live status changes
- **WHEN** a live session moves from processing a turn to waiting for an answer or permission
- **THEN** the session row reflects its current state on the next render, using the approval label for a permission request

#### Scenario: Saved sessions
- **WHEN** the picker shows a saved session with no live state
- **THEN** the row has no live status label and still shows any existing saved waiting or unread marker

#### Scenario: Narrow session row
- **WHEN** the title, change name, and status do not all fit on the row
- **THEN** the system drops the change name first, drops `Working` or `Waiting for input` if needed to keep the title whole, and keeps `Needs approval` ahead of title text whenever the full approval label fits on the row
