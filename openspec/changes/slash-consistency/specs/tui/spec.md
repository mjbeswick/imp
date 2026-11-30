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

### Requirement: /new and /background take a prompt

The system SHALL accept `/new <prompt>` and start a new live session that sends the prompt as its first message, SHALL accept `/background <prompt>` and start a live session with the prompt without switching to it, SHALL refuse `/background` with no prompt, SHALL refuse a prompt that begins with `/`, and SHALL refuse both with the inbox's message when four sessions are live and none is idle.

#### Scenario: New with a prompt
- **WHEN** the user runs `/new fix the parser`
- **THEN** a new session starts, becomes the current session, and sends `fix the parser` as its first message

#### Scenario: Background with a prompt
- **WHEN** the user runs `/background fix the parser` in a session
- **THEN** a live session starts with that prompt, the current session stays current, and the transcript says the session is running in the background

#### Scenario: Background with no prompt
- **WHEN** the user runs `/background` with no text
- **THEN** a usage line is shown and no session starts

#### Scenario: Prompt that is a command
- **WHEN** the user runs `/new /compact`
- **THEN** no session starts and a line says a prompt cannot begin with `/`

#### Scenario: Four sessions live
- **WHEN** four sessions are live and none is idle, and the user runs `/background fix the parser`
- **THEN** no session starts and the inbox's message is shown

#### Scenario: Line mode new with a prompt
- **WHEN** the user runs `/new fix the parser` in line mode
- **THEN** the history is cleared and the prompt is sent as the first message

#### Scenario: Background in line mode
- **WHEN** the user runs `/background fix the parser` in line mode
- **THEN** a line says the command works in the chat, and nothing else happens
