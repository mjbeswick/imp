## ADDED Requirements

### Requirement: The finish line is a summary row

The system SHALL draw the finish line of a turn as a dim summary row with no thinking marker, and SHALL keep its text, its verbosity gate, and its line-mode output.

#### Scenario: No thinking marker
- **WHEN** a task of five steps ends at verbosity medium
- **THEN** the finish line starts with `42s ·` and no `~` precedes it

#### Scenario: Thinking keeps its marker
- **WHEN** the model streams reasoning
- **THEN** the reasoning row still starts with `~ `

### Requirement: The task row names the delegated work

The system SHALL show a `task` tool row with the profile name and the start of its prompt, SHALL flatten the prompt to one line, and SHALL cut it at 60 characters with `…`.

#### Scenario: Profile and prompt
- **WHEN** the model calls `task` with `agent: "reviewer"` and prompt `check the diff for races`
- **THEN** the row reads `task reviewer: check the diff for races`

#### Scenario: Long prompt
- **WHEN** the prompt is 200 characters on several lines
- **THEN** the row is one line of at most 60 prompt characters ending in `…`

#### Scenario: Missing agent
- **WHEN** the model calls `task` without `agent`
- **THEN** the row reads `task: <prompt>`
