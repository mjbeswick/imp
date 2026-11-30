## REMOVED Requirements

### Requirement: Twenty-five slash commands, no more

## ADDED Requirements

### Requirement: One command table lists every slash command

The system SHALL define every slash command once, with its name, its one-line description, and the surfaces it works on, chat or line mode or both. The `/` picker, `/help`, the unknown-command hint, and both dispatchers SHALL read that table. A command that is not in the table SHALL NOT run.

#### Scenario: Help matches the table
- **WHEN** the user runs `/help` in the chat
- **THEN** every command in the table appears once with its description

#### Scenario: Line mode runs its commands
- **WHEN** the user runs in line mode a command the table marks for line mode
- **THEN** it runs as it does in the chat

#### Scenario: Chat-only command in line mode
- **WHEN** the user runs in line mode a command the table marks for the chat only, such as `/settings`
- **THEN** a line says the command works in the chat, and nothing else happens

#### Scenario: Unknown command
- **WHEN** the user types `/nope` in either surface
- **THEN** nothing is sent to the model and the hint names only a command that works on that surface

#### Scenario: Copy in line mode
- **WHEN** the user runs `/copy` in line mode
- **THEN** it is not reported as unknown

### Requirement: /goal edit is a word, not a prefix

The system SHALL treat `/goal edit` as the edit command only when `edit` is the whole first word after `goal`, and SHALL otherwise set the text as a new goal.

#### Scenario: Text starting with edit
- **WHEN** the user runs `/goal editor settings are slow` with no goal set
- **THEN** a goal with the text `editor settings are slow` starts

#### Scenario: Edit command
- **WHEN** a goal is set and the user runs `/goal edit fix the lexer`
- **THEN** the text changes as the goal-edit requirement says

### Requirement: Mode names come from the parser

The system SHALL list the permission modes in `/help`, in the `/mode` error message, and in line mode from the names the mode parser accepts, including `auto`.

#### Scenario: Help lists auto
- **WHEN** the user runs `/help`
- **THEN** the `/mode` description names normal, strict, auto and yolo

#### Scenario: Bad mode
- **WHEN** the user runs `/mode nope`
- **THEN** the error lists normal, strict, auto and yolo
