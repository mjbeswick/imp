# todos Specification

## Purpose

A short, numbered to-do list kept with each session, so the user can note work to come back to and see it again on resume.

## Requirements

### Requirement: A session keeps a to-do list

The system SHALL keep a list of to-do items for each session, SHALL number items from 1 in the order they were added, SHALL NOT reuse a number after its item is removed, and SHALL split each item's text at its first newline into a title, the first line, and a description, the rest.

#### Scenario: Add a one-line item
- **WHEN** the user runs `/todo add check the logs`
- **THEN** the list gains item 1 with the title `check the logs` and no description

#### Scenario: Add an item with a description
- **WHEN** the user adds an item whose text is `fix sync` followed by a newline and `the retry loop never stops`
- **THEN** the item's title is `fix sync` and its description is `the retry loop never stops`

#### Scenario: Numbers are not reused
- **WHEN** item 2 is removed and the user then adds an item
- **THEN** the new item is numbered 3

#### Scenario: Empty title
- **WHEN** the user adds text whose first line is blank
- **THEN** nothing is added and the reply names the problem in the error role

#### Scenario: Long title
- **WHEN** the user adds a title longer than 120 characters
- **THEN** nothing is added and the reply names the limit

### Requirement: The user can complete, remove, and clear items

The system SHALL accept `/todo done <n>` and `/todo rm <n>` for an item number, SHALL accept `/todo clear` to remove every item, and SHALL reply in the error role when the number names no item.

#### Scenario: Complete an item
- **WHEN** the user runs `/todo done 2` and item 2 exists
- **THEN** item 2 is marked done and stays listed until it is removed

#### Scenario: Unknown number
- **WHEN** the user runs `/todo rm 9` and no item 9 exists
- **THEN** nothing changes and the reply names item 9 in the error role

#### Scenario: Clear
- **WHEN** the user runs `/todo clear`
- **THEN** the list is empty, and numbering continues from the last number used

### Requirement: The list is shown as titles and opened for detail

The system SHALL show each item in the `/todo` picker by its number and title only, SHALL cut a title that does not fit with `…`, and SHALL show the full title and description when the user opens an item.

#### Scenario: Picker shows titles only
- **WHEN** an item has a description
- **THEN** its picker row shows the number and the title, and not the description

#### Scenario: Opening an item
- **WHEN** the user opens an item in the picker
- **THEN** the full title and description are shown, with its state

### Requirement: The list is saved with the session

The system SHALL save the list in the session file when it changes, SHALL restore it on resume, SHALL copy it on `/fork`, and SHALL read a session file that has no list as an empty list.
The system SHALL show the new session's list whenever the view's session changes by resume, new session or fork, and SHALL keep a session that has had a to-do openable after its list is cleared.

#### Scenario: Resume keeps the list
- **WHEN** a session with two items is resumed
- **THEN** both items are listed with their numbers

#### Scenario: Old session file
- **WHEN** a session saved before this change is opened
- **THEN** its list is empty and the session opens normally

#### Scenario: A session that has only to-dos
- **WHEN** a session has to-dos but no messages yet
- **THEN** `imp -l` lists it, `imp -c` resumes it when it is the newest, and `imp -r <id>` resumes it with its list

#### Scenario: Switching session in the same pane
- **WHEN** session A has three items and the user resumes session B, which has none, in the same pane
- **THEN** `/todo` lists no items and `/todo done 2` names item 2 as unknown for B

#### Scenario: Cleared before any message
- **WHEN** a new session gets one item, then `/todo clear`, and the user quits
- **THEN** `imp -r <id>` resumes it and the next item added is numbered 2

### Requirement: The to-do command takes any whitespace after its name

The system SHALL recognise `/todo` followed by any whitespace, a newline included, as the to-do command.

#### Scenario: Newline after the name
- **WHEN** the user types `/todo`, Alt+Enter, then `add x`, and sends it
- **THEN** item `x` is added
