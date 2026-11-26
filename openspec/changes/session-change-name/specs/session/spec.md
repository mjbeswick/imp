## ADDED Requirements

### Requirement: A session records the change it works on

The system SHALL record a change name on a session when the user sets it with `/change <name>`, and SHALL clear it when the user runs `/change` with no name. It SHALL refuse a `/change` name that is not a folder under the project's `openspec/changes/`, listing the valid names. It SHALL keep the name in the session's sidecar so it survives a restart and a resume.

#### Scenario: Set explicitly

- **WHEN** the user runs `/change sessions-modal` and that folder exists
- **THEN** the session records `sessions-modal` and the picker shows it on the session's row

#### Scenario: Unknown name refused

- **WHEN** the user runs `/change nope` and no such folder exists
- **THEN** nothing is recorded and the reply lists the valid change names

#### Scenario: Cleared

- **WHEN** the user runs `/change` with no name
- **THEN** the session's change name is removed

### Requirement: An openspec command sets the change name

The system SHALL set a session's change name when a bash command that starts with `openspec` names a folder under the project's `openspec/changes/`, and SHALL NOT set it from a word that is not such a folder.

#### Scenario: Validate names a change

- **WHEN** the agent runs `openspec validate sessions-modal --strict`
- **THEN** the session records `sessions-modal`

#### Scenario: Word is not a change

- **WHEN** the agent runs `openspec list` and no change is named
- **THEN** the session's change name is unchanged

### Requirement: No change name is guessed

The system SHALL leave a session's change name empty when neither the user nor an `openspec` command set it, and SHALL NOT derive a name from the session title or message text.

#### Scenario: Plain session

- **WHEN** a session has only chat messages and no change is set
- **THEN** its change name is empty and its row shows none
