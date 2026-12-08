## ADDED Requirements

### Requirement: The selected row is marked by `>` and its highlight

The system SHALL mark the selected row of every picker and list with `>` in its first column and the select background across its width, and SHALL draw no `▶` and no other marker.

#### Scenario: Selected row
- **WHEN** a picker is open and a row is selected
- **THEN** the row starts with `>` and carries the select background across its width

#### Scenario: Other rows
- **WHEN** a row is not selected
- **THEN** its first two columns are blank and it has no select background

#### Scenario: Colour off
- **WHEN** a picker is open with colour off
- **THEN** the selected row is still told apart by its `>`

### Requirement: The status row shows the configured fields

The system SHALL draw only the status row's fields that the `status` config key lists, from `dir`, `state`, `context`, `model`, `mode`, `effort` and `cost`, SHALL keep `dir` and `state` at the left and draw the others at the right in the order listed, SHALL default to all seven in that order, SHALL hide the row and give it to the transcript for `status = off`, and SHALL report an unknown field name like an unknown config key and ignore it.

#### Scenario: Default
- **WHEN** the config has no `status` key
- **THEN** the status row is drawn as before, with the directory, the state, and the figures from the tokens to the cost

#### Scenario: Chosen fields
- **WHEN** the config has `status = cost, model`
- **THEN** the status row shows only the cost and then the model

#### Scenario: Hidden
- **WHEN** the config has `status = off`
- **THEN** no status row is drawn and the transcript gains that row

#### Scenario: Unknown field
- **WHEN** the config has `status = model, colour`
- **THEN** the row shows the model, and a note names `colour` as unknown

### Requirement: Notices move to the prompt row when the status row is hidden

The system SHALL, while `status = off`, draw the notices that would take the status row (mouse released, retry, shell draft, queue navigation) at the right end of the first prompt row, as it draws a picker's keys, and SHALL give a picker's keys priority over a notice.

#### Scenario: Shell draft
- **WHEN** `status = off` and the draft starts with `!`
- **THEN** the prompt row ends with `shell · local · not sent to the model`

#### Scenario: Picker wins
- **WHEN** `status = off`, a retry is waiting, and a picker is open
- **THEN** the prompt row ends with the picker's keys

## MODIFIED Requirements

### Requirement: Grouped settings stay in the config file

The system SHALL NOT list `auth`, `render`, `pass_env`, `allow`, or `status` as rows of the settings modal, and SHALL show a muted first row in the settings picker, which cannot be chosen, that names the config file as the place to change them.

#### Scenario: Footer names the file
- **WHEN** the settings picker is open
- **THEN** its first row names `status` with the other grouped settings and the config file

### Requirement: Pending prompts stand out

The system SHALL paint an open confirmation, question, or input prompt in the accent role behind a `▌` prefix, SHALL draw no rule above it, SHALL draw a text prompt's caret the same way as the composer's, and SHALL keep a confirmation or text prompt to one row, while an `ask` question takes a row for the question, one per choice, and one for the keys, each wrapped at the screen width.

#### Scenario: Confirmation
- **WHEN** a confirmation opens in a colour terminal
- **THEN** its row starts with `▌` in the accent colour and no rule is drawn above it

#### Scenario: No colour
- **WHEN** colour is off and a confirmation opens
- **THEN** the row starts with `▌` and no escape sequence is emitted for colour

#### Scenario: Text prompt caret
- **WHEN** `/rename` asks for a title
- **THEN** the caret is the composer's block caret, not an underscore

#### Scenario: Long choices
- **WHEN** an ask question's choices together are wider than the terminal
- **THEN** each choice starts its own row with its number key, wraps instead of being cut, and the question stays above them

### Requirement: The provider form is drawn as picker rows

The system SHALL draw the provider form, when adding or editing a provider, as one row per field directly above the prompt with no top edge, each row as the picker gutter, the field name and its value, SHALL highlight the current field with `>` and draw its caret in its row, SHALL name the provider in the prompt row as the agent prompt and `provider <name>`, SHALL show the form's keys at the end of the prompt row, and SHALL keep the form's keys unchanged.

#### Scenario: Edit a provider
- **WHEN** the user edits the provider `work`
- **THEN** its fields are drawn as full-width rows above the prompt with no border, the first field starts with `>` and has the caret in its row, the prompt row reads `build> provider work` and ends with the form's keys

#### Scenario: Keys unchanged
- **WHEN** the provider form is open
- **THEN** ↑, ↓, Enter and Esc move, save and cancel as before

### Requirement: The interface is one chat column

The system SHALL render a scrolling transcript, an input area of one or more rows, and one dim status line at the bottom, SHALL NOT draw a rule above the input, SHALL NOT use panes, tabs, or widgets, SHALL draw an open picker as rows above the input with no border, and SHALL tell the model the terminal width, and the height when known, before a turn whenever either has changed since the previous turn.

#### Scenario: Quiet layout
- **WHEN** the session is idle and the transcript is empty
- **THEN** the screen shows the welcome row, an empty input row, and one status line

#### Scenario: Welcome leaves
- **WHEN** the first message is sent
- **THEN** the welcome row is not drawn again

#### Scenario: Turn spacing
- **WHEN** the transcript holds two user entries
- **THEN** one blank row sits directly above the second and none above the first

#### Scenario: Short terminal
- **WHEN** the terminal has 7 rows
- **THEN** no rule is drawn, as at every height, and the transcript takes every row above the input

#### Scenario: Long transcript
- **WHEN** the transcript exceeds the screen height
- **THEN** it scrolls within the same column and no second pane appears

#### Scenario: Taller composer
- **WHEN** the composer holds three rows
- **THEN** the transcript gives up two rows, the status line keeps its place, and the layout is otherwise unchanged

#### Scenario: Resized window
- **WHEN** the window width changes between turns
- **THEN** the next turn carries one line naming the new width, and later turns at that width carry none

#### Scenario: Taller window
- **WHEN** only the window height changes between turns
- **THEN** the next turn carries one line naming the width and the new height

#### Scenario: Piped output
- **WHEN** input is a pipe with no terminal size
- **THEN** no width line is sent

#### Scenario: One overlay
- **WHEN** the picker is open
- **THEN** it is drawn above the input with no border, and the chat column resumes unchanged when it closes

### Requirement: The autocomplete is laid out like fzf

The system SHALL draw the slash command and `@` autocomplete as the matching rows alone, with no query line above them, since the composer already shows the typed text; each matching row shows a `>` marker when selected, with the selected row carrying the select background across its width; and the letters of each row that match the query SHALL be drawn in the accent colour.

#### Scenario: No query line

- **WHEN** the user types `/he`
- **THEN** the row directly above the prompt's first row of matches is the first matching row, with no edge above it, and no row reads `> he` or a match count

#### Scenario: Matched letters

- **WHEN** the query is `he` and a row is `/help`
- **THEN** the `h` and `e` of the row are drawn in the accent colour

#### Scenario: Selected row

- **WHEN** a row is selected
- **THEN** it shows `>` in its left column and carries the select background across its width

### Requirement: The autocomplete has no side lines

The system SHALL draw the autocomplete with no vertical line at its left or right edge, and SHALL NOT draw a top edge above it.

#### Scenario: No side lines

- **WHEN** the autocomplete is open
- **THEN** no vertical line is drawn at its left or right edge

## REMOVED Requirements

### Requirement: The autocomplete has a half-cell top edge

**Reason**: The panel colour separates the autocomplete; the edge took a row and drew solid blocks without colour.
**Migration**: None; the rows start directly above the prompt.

### Requirement: The selected row is marked only by its highlight

**Reason**: Every picker now marks the selected row with `>` as well, so it shows without colour.
**Migration**: See "The selected row is marked by `>` and its highlight".
