## MODIFIED Requirements

### Requirement: The list is saved with the session

The system SHALL save the list in the session file when it changes, SHALL restore it on resume, SHALL copy it on `/fork`, and SHALL read a session file that has no list as an empty list.
The system SHALL show the new session's list whenever the view's session changes by resume, new session or fork, and SHALL keep a session that has had a to-do openable after its list is cleared.

#### Scenario: Resume keeps the list
- **WHEN** a session with two items is resumed
- **THEN** both items are listed with their numbers

#### Scenario: Old session file
- **WHEN** a session saved before this change is opened
- **THEN** its list is empty and the session opens normally

#### Scenario: A session that has only to-dos
- **WHEN** a session has to-dos but no messages yet
- **THEN** `imp -l` lists it, `imp -c` resumes it when it is the newest, and `imp -r <id>` resumes it with its list

#### Scenario: Switching session in the same pane
- **WHEN** session A has three items and the user resumes session B, which has none, in the same pane
- **THEN** `/todo` lists no items and `/todo done 2` names item 2 as unknown for B

#### Scenario: Cleared before any message
- **WHEN** a new session gets one item, then `/todo clear`, and the user quits
- **THEN** `imp -r <id>` resumes it and the next item added is numbered 2

## ADDED Requirements

### Requirement: The to-do command takes any whitespace after its name

The system SHALL recognise `/todo` followed by any whitespace, a newline included, as the to-do command.

#### Scenario: Newline after the name
- **WHEN** the user types `/todo`, Alt+Enter, then `add x`, and sends it
- **THEN** item `x` is added
