## ADDED Requirements

### Requirement: Clicking a sent message opens its actions

The system SHALL open a modal of actions when the user clicks a message they sent, offering Jump to (view the message in the session), Revert (undo the messages from it and the file changes they made), Copy (the message text to the clipboard), and Fork (create a new session from it), with the first action highlighted.

#### Scenario: Open actions

- **WHEN** the user clicks a sent message in the transcript
- **THEN** the message actions modal opens with Jump, Revert, Copy, and Fork, and Jump highlighted

#### Scenario: Copy

- **WHEN** the user chooses Copy
- **THEN** the message text is copied and a toast confirms it

#### Scenario: Fork

- **WHEN** the user chooses Fork
- **THEN** a new session starts with the transcript up to that message

### Requirement: Revert restores files edited from a message onward

The system SHALL record, for each edit and write tool call, the file's content before the call, so that Revert can restore the files changed by the turns from a chosen message onward, in reverse order, and SHALL remove those messages from the transcript. Changes made by shell commands SHALL NOT be reverted, and the modal SHALL say so before the user confirms.

#### Scenario: Revert restores files

- **WHEN** the user reverts a message after two edit calls in later turns
- **THEN** both files return to their content before those edits, and the messages from that point are removed

#### Scenario: Shell changes warned

- **WHEN** the turns to revert ran a shell command
- **THEN** the confirmation says that shell changes will not be reverted, and the user confirms before anything changes

### Requirement: Revert is confirmed before it changes anything

The system SHALL ask for confirmation before Revert changes any file or message, and SHALL change nothing when the user cancels.

#### Scenario: Cancel

- **WHEN** the user cancels the Revert confirmation
- **THEN** no file or message changes
