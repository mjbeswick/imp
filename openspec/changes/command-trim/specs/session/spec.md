## ADDED Requirements

### Requirement: A session keeps its change name

The system SHALL keep a session's change name, set by an `openspec` command, in the session's sidecar so it survives a restart and a resume, and SHALL NOT provide a `/change` command.

#### Scenario: Survives a resume
- **WHEN** an `openspec` command set the change name, and the user quits and resumes the session
- **THEN** the session still records the name and the picker shows it on the session's row

#### Scenario: No command
- **WHEN** the user runs `/change demo`
- **THEN** the reply says the command is unknown and nothing is recorded

## MODIFIED Requirements

### Requirement: No change name is guessed

The system SHALL leave a session's change name empty when no `openspec` command set it, and SHALL NOT derive a name from the session title or message text.

#### Scenario: Plain session

- **WHEN** a session has only chat messages and no change is set
- **THEN** its change name is empty and its row shows none

## REMOVED Requirements

### Requirement: A session records the change it works on

**Reason**: `/change` is removed; it served the OpenSpec workflow only.
**Migration**: An `openspec` command that names a change sets the name, as before.
