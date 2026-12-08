# skills Specification

## Purpose
Loads reusable instructions from disk, keeps their cost near zero until they are needed, and lets a project override a global skill of the same name.

## Requirements

### Requirement: Skills are discovered from directories

The system SHALL discover each skill as a directory containing `SKILL.md` with frontmatter naming the skill and describing when to use it, SHALL read the global config directory, the project `.imp/skills`, the project `.agents/skills`, and any additional directory passed at launch, SHALL skip entries that are not directories, and SHALL apply later directories over earlier ones when names collide.

#### Scenario: Existing skill set reused
- **WHEN** the user points the extra skills directory at an existing collection of `SKILL.md` folders
- **THEN** those skills are discovered without conversion

#### Scenario: OpenSpec skills
- **WHEN** a project has `.agents/skills/openspec-propose/SKILL.md`
- **THEN** `openspec-propose` appears in the skill index with its description

#### Scenario: A stray file
- **WHEN** `.agents/skills/.openspec-target` is a file
- **THEN** it is ignored and no skill is reported for it

#### Scenario: Malformed frontmatter
- **WHEN** a `SKILL.md` lacks a name or description
- **THEN** that skill is skipped and the interface reports it once

### Requirement: Only the index is in the prompt

The system SHALL include at most 40 skills in the prompt, each as one line of name and description, and SHALL NOT include body text until the skill is loaded.

#### Scenario: Twenty skills installed
- **WHEN** a session starts with twenty skills
- **THEN** the prompt grows by twenty short lines rather than twenty documents

### Requirement: Loading a skill returns its body

The system SHALL provide a load operation returning the skill body, capped at 4 KB, as a tool result that becomes part of the conversation history.

#### Scenario: Load then use
- **WHEN** the model loads a skill and then runs a command the skill describes
- **THEN** the body is present in history at the time of the call

#### Scenario: Oversized body
- **WHEN** a skill body exceeds 4 KB
- **THEN** the result is truncated with an explicit marker

### Requirement: Project skills override global skills

The system SHALL apply skill sources from least to most specific — global config, `.imp/skills`, `.agents/skills`, then an explicit extra directory — SHALL prefer the later source when two skills share a name, and SHALL list the source path for each skill in the interface.

#### Scenario: Shadowed skill
- **WHEN** the same name exists globally and in the project
- **THEN** loading it returns the project version

#### Scenario: Project sources
- **WHEN** the same name exists in `.imp/skills` and `.agents/skills`
- **THEN** the `.agents` version wins

#### Scenario: Explicit directory
- **WHEN** `--skills-dir` holds a skill with the same name as a project skill
- **THEN** the explicit directory wins

### Requirement: Empty history left behind

The system SHALL run with no skills directory present, and SHALL treat a skill directory populated after launch as unavailable until reload.

#### Scenario: No skills
- **WHEN** neither directory exists
- **THEN** the session starts normally with no skill section in the prompt

### Requirement: Skills can be enabled or disabled

The system SHALL read an enabled flag for each skill from `skill.<name>.enabled` in the config, SHALL treat a skill as enabled when the flag is absent or true, and SHALL treat it as disabled when the flag is false.

#### Scenario: Flag absent
- **WHEN** a config has no `skill.<name>.enabled` key
- **THEN** the skill is enabled

#### Scenario: Flag false
- **WHEN** the config sets `skill.<name>.enabled = false`
- **THEN** the skill is disabled

### Requirement: Disabled skills stay out of the session

A disabled skill SHALL NOT appear in the prompt index, and `skill_load` SHALL refuse it with a message that it is disabled.

#### Scenario: Index excludes disabled skill
- **WHEN** a session starts with one skill disabled
- **THEN** the prompt index does not list that skill

#### Scenario: Load refused
- **WHEN** the model calls `skill_load` for a disabled skill
- **THEN** the result says the skill is disabled and returns no body

### Requirement: /skill queues a skill for the next message

The system SHALL let the user queue an enabled skill with `/skill <name>`, SHALL send that skill's full
instructions to the model with the next message only, SHALL keep the user's typed text as the message shown
in the transcript, SHALL refuse a name that is not an enabled skill with an error line, and SHALL show a
usage line listing enabled skills for bare `/skill`.

#### Scenario: Queue an enabled skill
- **WHEN** the user types `/skill config` and then sends `check the file`
- **THEN** the model receives the config skill's instructions with the message, and the transcript shows only `check the file`

#### Scenario: Queued once
- **WHEN** the user sends a second message after the one that carried the skill
- **THEN** the second message does not carry the skill's instructions again

#### Scenario: Unknown skill
- **WHEN** the user types `/skill nosuch`
- **THEN** an error line says there is no enabled skill called `nosuch`, and nothing is queued

#### Scenario: Switched-off skill
- **WHEN** the user types `/skill` for a skill switched off in the `/skill` picker
- **THEN** an error line says the skill is switched off, and nothing is queued

#### Scenario: Bare command
- **WHEN** the user types `/skill` with no name
- **THEN** a usage line shows `/skill <name>` and lists the enabled skills

### Requirement: The /skill picker switches skills

The system SHALL list every skill in the `/skill ` picker with `on` or `off` in its description, SHALL switch the highlighted skill on the `on/off` row action (Ctrl+T) and save `skill.<name>.enabled` to the config, SHALL keep the picker open with the row updated, SHALL say the change applies on `/reload`, and SHALL NOT provide `/skills`.

#### Scenario: Switch a skill off
- **WHEN** the user highlights an enabled skill in the `/skill ` picker and presses Ctrl+T
- **THEN** the row reads `off`, `skill.<name>.enabled = false` is written to the config, and the picker stays open

#### Scenario: Reload applies the change
- **WHEN** the user runs `/reload` after a switch
- **THEN** the running session reflects the saved state

#### Scenario: Old command
- **WHEN** the user runs `/skills`
- **THEN** the reply says the command is unknown and names `/skill`
