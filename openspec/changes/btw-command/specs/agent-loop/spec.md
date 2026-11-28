## ADDED Requirements

### Requirement: /btw answers a side question without joining the conversation

The system SHALL answer a `/btw <question>` side question with one model request that carries the session's context but whose question and answer are not added to the conversation history, SHALL show the answer in a modal, and SHALL run it without stopping the main turn.

#### Scenario: Side question

- **WHEN** the user runs `/btw what does this function return?`
- **THEN** a modal shows the answer, and the question and answer are not added to the conversation

#### Scenario: Main turn keeps running

- **WHEN** a main turn is running and the user runs `/btw`
- **THEN** the main turn continues and the side answer appears when it arrives

#### Scenario: Empty question

- **WHEN** the user runs `/btw` with no question
- **THEN** a line says the command needs a question, and nothing is sent

### Requirement: /btw uses no tools

The system SHALL send `/btw` requests with no tools, so a side question cannot change files or run commands.

#### Scenario: No tools

- **WHEN** a `/btw` request is sent
- **THEN** it carries no tool definitions
