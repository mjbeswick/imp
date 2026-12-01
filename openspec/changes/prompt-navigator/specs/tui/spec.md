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

The system SHALL end navigation on Esc without cancelling a running turn, and SHALL end it when the user types or pastes text.

#### Scenario: Esc ends navigation

- **WHEN** navigation is active, a turn is running, and the user presses Esc
- **THEN** navigation ends and the turn keeps running

#### Scenario: Typing ends navigation

- **WHEN** navigation is active and the user types a character
- **THEN** navigation ends and the character is added to the draft
