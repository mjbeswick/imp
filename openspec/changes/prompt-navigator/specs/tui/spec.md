## ADDED Requirements

### Requirement: Ctrl+Up and Ctrl+Down step through sent messages

The system SHALL decode Ctrl+Up and Ctrl+Down (`CSI 1;5 A` and `CSI 1;5 B`) as prompt navigation keys, not as plain arrows.
Ctrl+Up SHALL move to the previous sent user message, or to the newest one when no navigation is active. Ctrl+Down SHALL move
to the next newer one. The system SHALL scroll the transcript so the highlighted message is at its top, and SHALL show `prompt n/m`
in the status line while navigation is active.

#### Scenario: First press goes to the newest message

- **WHEN** the transcript holds three user messages and the user presses Ctrl+Up with nothing navigated
- **THEN** the newest user message is at the top of the view and the status line shows `prompt 3/3`

#### Scenario: Step back and forward

- **WHEN** the user is on the newest message and presses Ctrl+Up twice, then Ctrl+Down once
- **THEN** the view shows the middle message and the status line shows `prompt 2/3`

#### Scenario: Past the newest message

- **WHEN** Ctrl+Up is pressed with no user messages in the transcript
- **THEN** nothing changes and no navigation starts

#### Scenario: Leave navigation past the newest

- **WHEN** navigation is on the newest message and the user presses Ctrl+Down
- **THEN** navigation ends and the view follows the end of the transcript

#### Scenario: No messages

- **WHEN** the transcript holds no user messages and the user presses Ctrl+Up
- **THEN** nothing changes

### Requirement: Enter opens the actions for the navigated message

The system SHALL open the message actions (Jump, Revert, Copy, Fork) for the navigated message when the user presses Enter
while navigation is active and the draft is empty. It SHALL NOT send an empty draft.

#### Scenario: Enter opens actions

- **WHEN** navigation is on a user message, the draft is empty, and the user presses Enter
- **THEN** the message actions modal opens for that message with Jump highlighted

#### Scenario: Enter with text in the draft

- **WHEN** navigation is on a message and the draft holds text
- **THEN** Enter sends the draft as usual and navigation ends

### Requirement: Esc and typing leave navigation

The system SHALL end navigation on Esc without cancelling a running turn. Any other key but Ctrl+Up, Ctrl+Down and
Enter on an empty draft SHALL end navigation and then do what it always does, so typing, pasting, scrolling and opening a
queued message all leave it. Enter SHALL NOT open the message actions while a queued message is open in the composer.

#### Scenario: Esc ends navigation

- **WHEN** navigation is active, a turn is running, and the user presses Esc
- **THEN** navigation ends and the turn keeps running

#### Scenario: Typing ends navigation

- **WHEN** navigation is active and the user types a character
- **THEN** navigation ends and the character is added to the draft

#### Scenario: Scrolling ends navigation

- **WHEN** navigation is active and the user presses PageDown or turns the mouse wheel
- **THEN** navigation ends, the status line no longer shows `prompt n/m`, and the transcript scrolls

#### Scenario: Enter in the queued-message editor

- **WHEN** navigation was active, the user opens a queued message, empties it and presses Enter
- **THEN** the emptied queued message is removed and no message actions open

### Requirement: Navigation belongs to one session

The system SHALL keep each session's navigation with that session when the view switches panes, and SHALL end
navigation when the transcript is cleared, replayed, reverted or cut by a retry, so Enter never opens the actions of a
message in another session or one that took the navigated message's place.

#### Scenario: Switching panes

- **WHEN** navigation is on a message in one session and the user switches to another session
- **THEN** the other session shows no `prompt n/m` and Enter on an empty draft there opens no message actions

#### Scenario: Revert ends navigation

- **WHEN** navigation is active and a revert removes messages from the transcript
- **THEN** navigation ends

### Requirement: Ctrl+Up and Ctrl+Down move a picker's selection

The system SHALL treat Ctrl+Up and Ctrl+Down as Up and Down while a picker or prompt is open.

#### Scenario: Ctrl+Down in a picker

- **WHEN** a picker is open and the user presses Ctrl+Down
- **THEN** the selection moves down one row, as Down does

### Requirement: The navigated message is marked

The system SHALL draw an accent bar `▌` in the left padding column of every text row of the navigated message's box while navigation is on it, and SHALL draw no bar on any other message or once navigation ends.

#### Scenario: Mark follows the navigation
- **WHEN** the transcript holds two user messages that both fit on screen and the user presses Ctrl+Up twice
- **THEN** the older message's text row starts with `▌` and the newer one's does not

#### Scenario: Mark leaves with the navigation
- **WHEN** navigation is on a message and the user presses Esc
- **THEN** no message row starts with `▌`
