## ADDED Requirements

### Requirement: Typing @ opens a menu of skills and paths

The system SHALL open a menu above the composer when `@` is typed at the start of the input or after a space, SHALL list the skills first and then the files and folders under the session root, SHALL filter the list by the text typed after the `@`, and SHALL list hidden directories with the others but no hidden files.

#### Scenario: Open the menu
- **WHEN** the user types `@` after a space in the composer
- **THEN** the menu opens above the composer listing skills, then files and folders

#### Scenario: Filter
- **WHEN** the user types `@rev` after a space
- **THEN** only skills and paths whose names contain `rev` remain


### Requirement: Skill names in the @ menu are whole

The system SHALL draw each skill row's label as `@` followed by the whole skill name, SHALL never cut a skill name with `…`, and SHALL cut the row's description instead when the row does not fit.

#### Scenario: Long skill name
- **WHEN** a skill is named `container-inspector` and the menu is narrow
- **THEN** the row reads `@container-inspector` whole and only the description is cut

#### Scenario: Prefix
- **WHEN** the skill `gh` is listed
- **THEN** its row reads `@gh`

### Requirement: A menu choice inserts a reference

The system SHALL insert `@<skill-name>` for a skill and `@<path>` for a file when the user presses Tab or Enter, SHALL open a folder in the menu on Right or Tab and go to the parent on Left, and SHALL send the message as typed without attaching any content.

#### Scenario: Insert a skill
- **WHEN** the user highlights the skill `review` and presses Enter
- **THEN** the composer holds `@review ` and the menu closes

#### Scenario: Insert a file
- **WHEN** the user highlights `src/tui.rs` and presses Tab
- **THEN** the composer holds `@src/tui.rs ` and the menu closes

#### Scenario: Open a folder
- **WHEN** the user highlights `src/` and presses Right
- **THEN** the menu lists the contents of `src/` and nothing is inserted

#### Scenario: Hidden directory
- **WHEN** the session root holds `.config/` and `.env`, and the user types `@.` after a space
- **THEN** `.config/` is listed and `.env` is not

#### Scenario: At inside a word
- **WHEN** the user types an `@` inside a word, such as in an email address
- **THEN** no menu opens

#### Scenario: Sent as typed
- **WHEN** the user sends a message with `@src/tui.rs` in it
- **THEN** the message text is sent unchanged and no file content is attached
