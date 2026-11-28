## ADDED Requirements

### Requirement: Each slash command uses one of three interaction styles

The system SHALL give each slash command one of three styles: a modal for commands that browse, edit several fields, or show long content; an argument autocomplete for commands that take one value from a short or known list; or an immediate action that confirms with a toast for commands that take no argument.

#### Scenario: Modal command

- **WHEN** the user runs `/cd` or `/image` with no argument
- **THEN** a modal browser opens

#### Scenario: Argument autocomplete

- **WHEN** the user types `/effort ` or `/mode `
- **THEN** the valid values are offered inline, and the user picks one without a modal

#### Scenario: Immediate command

- **WHEN** the user runs `/new` or `/retry`
- **THEN** the action runs at once and a toast confirms it

### Requirement: Argument autocomplete covers the known-value commands

The system SHALL autocomplete the argument of `/effort`, `/verbosity`, `/mode`, `/change`, and `/skill`, and of `/agent`, `/theme`, and `/provider use|edit|delete` from their known names.

#### Scenario: Effort values

- **WHEN** the user types `/effort ` and a letter
- **THEN** the matching effort levels (`default`, `low`, `medium`, `high`) are offered

#### Scenario: Change names

- **WHEN** the user types `/change ` and a letter
- **THEN** the OpenSpec change folders whose names match are offered

### Requirement: Help and diff use a modal viewer

The system SHALL show `/help` and `/diff` output in a scrollable modal, and SHALL keep a short `/diff` result in the transcript.

#### Scenario: Help

- **WHEN** the user runs `/help`
- **THEN** the command reference opens in a scrollable modal

#### Scenario: Short diff

- **WHEN** the user runs `/diff` and the diff is short
- **THEN** the diff is shown in the transcript
