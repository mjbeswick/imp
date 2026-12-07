## ADDED Requirements

### Requirement: The provider form is drawn as picker rows

The system SHALL draw the provider form, when adding or editing a provider, as one row per field above the prompt, each row as the field name and its value, SHALL highlight the current field and draw its caret in its row, SHALL name the provider in the prompt row as `provider <name>`, SHALL show the form's keys in the status line, and SHALL keep the form's keys unchanged.

#### Scenario: Edit a provider
- **WHEN** the user edits the provider `work`
- **THEN** its fields are drawn as full-width rows above the prompt with no border, the first field is highlighted with the caret in its row, the prompt row reads `provider work`, and the status line shows the form's keys

#### Scenario: Keys unchanged
- **WHEN** the provider form is open
- **THEN** ↑, ↓, Enter and Esc move, save and cancel as before

## MODIFIED Requirements

### Requirement: The interface is one chat column

The system SHALL render a scrolling transcript, an input area of one or more rows, and one dim status line at the bottom, SHALL draw a rule above the input only when it carries a label or a warning tint and SHALL draw none otherwise, SHALL NOT use panes, tabs, or widgets, SHALL draw an open picker as rows above the input with no border, and SHALL tell the model the terminal width, and the height when known, before a turn whenever either has changed since the previous turn.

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
- **THEN** no rule is drawn and the transcript keeps that row

#### Scenario: Long transcript
- **WHEN** the transcript exceeds the screen height
- **THEN** it scrolls within the same column and no second pane appears

#### Scenario: Taller composer
- **WHEN** the composer holds three rows
- **THEN** the transcript gives up two rows, the rule when drawn and the status line keep their places, and the layout is otherwise unchanged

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

### Requirement: The status line reports tokens and cost

The system SHALL end the status bar with the estimated context tokens, with their whole-percent share of the context window, capped at 100, when the window is known, then the model name, the served model when it differs, the permission mode, even when `normal`, the reasoning effort or `default`, and the cost of this process's messages. It SHALL refresh the figures after every request, SHALL NOT show the cache hit share, and SHALL omit a figure it cannot compute.

#### Scenario: Abbreviated tokens
- **WHEN** the estimated context is 3,400 tokens in a 128,000-token window
- **THEN** the status bar shows `3.4K (2%)`, the share rounded down, and a context of 1,200,000 in a 1,200,000 window shows `1.2M (100%)`

#### Scenario: Small counts stay exact
- **WHEN** the estimated context is 940 tokens in a 128,000-token window
- **THEN** the status bar shows `940 (0%)`

#### Scenario: Served model differs
- **WHEN** the configured model is `deepseek-flash` and a response reports `deepseek-flash-2026-11`
- **THEN** the status bar shows `deepseek-flash (deepseek-flash-2026-11)`

#### Scenario: Served model matches
- **WHEN** the response reports the same string as the configured model, or no response has arrived
- **THEN** the status bar shows the configured name alone

#### Scenario: Small cost
- **WHEN** the messages sent in this process cost 0.0014
- **THEN** the status bar shows `$0.001`

#### Scenario: Two-decimal cost
- **WHEN** the messages sent in this process cost 0.4246
- **THEN** the status bar shows `$0.42`

#### Scenario: Cost accumulates
- **WHEN** a second response costs 0.0531
- **THEN** the status bar shows the sum, `$0.48`, not the last response alone

#### Scenario: Mid-turn tokens
- **WHEN** a request finishes and the context is 7,700 tokens
- **THEN** the status bar shows `7.7K`, with its share when the window is known, before the turn ends

#### Scenario: Removed signals
- **WHEN** any frame is drawn
- **THEN** the status bar contains no cache percentage, and shows the permission mode even while it is `normal`

#### Scenario: Unknown model
- **WHEN** the configured model has no price entry, or the provider is not DeepSeek
- **THEN** the status bar shows token counts and no cost

#### Scenario: Idle bar
- **WHEN** a new session is idle in `~/src/imp` with model `deepseek-flash`, mode `normal` and no effort set
- **THEN** the status bar reads `~/src/imp` at the left and `0 (0%) · deepseek-flash · normal · default · $0.00` at the right

### Requirement: Slash commands autocomplete

The system SHALL open the picker above the prompt when the input begins with `/`, SHALL show commands filtered by the word before the first space, SHALL rank prefix matches before substring matches, SHALL name Enter and Esc in the status line, SHALL accept the highlighted command with Tab or Enter, SHALL open the value picker after a command word and space when that command has values, SHALL seed its filter with the text after the space, and SHALL keep it closed for free-text arguments.

#### Scenario: Narrowing
- **WHEN** the user types `/co`
- **THEN** `/compact` is listed and other commands are filtered out

#### Scenario: Accept
- **WHEN** the user presses Tab
- **THEN** the highlighted command is completed in the input line and the picker closes

#### Scenario: Run immediately
- **WHEN** the user presses Enter on the highlighted command
- **THEN** the command runs and the input clears

#### Scenario: Dismiss
- **WHEN** the user presses Esc
- **THEN** the picker closes and the typed text stays

#### Scenario: Values follow the command
- **WHEN** the user types `/theme ` and then `gru`
- **THEN** the theme picker opens with `gru` in the filter and `gruvbox-dark` listed

#### Scenario: Free text
- **WHEN** the user types `/stash remember the tests`
- **THEN** no picker opens and the whole text is stashed on Enter

### Requirement: A keys card lists the chat keys

The system SHALL open a keys card listing the chat keys in the picker when the user types `?` into an empty composer or runs `/keys`, SHALL close it with Esc or `?`, and SHALL show the keys that act in every overlay and confirmation in the status line or that view's hint.

#### Scenario: Keys card
- **WHEN** the composer is empty and the user types `?`
- **THEN** the keys card opens and nothing is sent

#### Scenario: Question mark in text
- **WHEN** the composer holds `why` and the user types `?`
- **THEN** the composer reads `why?` and no card opens

#### Scenario: Keys command
- **WHEN** the user runs `/keys`
- **THEN** the keys card opens, and each key with a fallback shows it, such as `Shift+Enter, Alt+Enter, Ctrl+J`

### Requirement: Every listed key acts

The system SHALL handle every key the keys card lists, each in the state the card names, and SHALL be checked by a test that fails when a listed key has no effect or no mapping.

#### Scenario: Dead palette row
- **WHEN** the user presses Ctrl+P on an empty composer with no binding for it
- **THEN** nothing opens, because no palette exists, and the test of listed keys has no palette rows to check

#### Scenario: New keys card row
- **WHEN** a row is added to the keys card without a key mapping
- **THEN** the test fails and names the row

### Requirement: Eleven roles cover the screen

The system SHALL give every theme eleven roles, `text`, `user`, `muted`, `border`, `accent`, `tool`, `success`, `error`, `code`, `link`, and `select`, SHALL paint rules in `border`, `✓` marks and added lines in `success`, `✗` marks and removed lines in `error`, links in `link`, and the highlighted picker row on the `select` background.

#### Scenario: Picker highlight
- **WHEN** a picker is open in a colour terminal
- **THEN** the highlighted row has the `select` background across its width

#### Scenario: Marks
- **WHEN** a tool call succeeds
- **THEN** its `✓` is bold in the success colour and the summary is in the tool colour

### Requirement: Clicks act like the key they show

The system SHALL, when `mouse` is on, treat a left click on a picker row, a confirm chip, or a question option as the key that item shows, and SHALL ignore clicks anywhere else.

#### Scenario: Picker row
- **WHEN** the session picker is open and the user clicks its third row
- **THEN** that session opens, as if it were highlighted and Enter pressed

#### Scenario: Confirm chip
- **WHEN** a command confirmation is open and the user clicks `[y] yes`
- **THEN** the command runs, as if `y` were pressed

#### Scenario: Question option
- **WHEN** an `ask` question is open and the user clicks `[2]`
- **THEN** option two is the answer

#### Scenario: Footer hint
- **WHEN** a picker is open and the user clicks the keys in the status line
- **THEN** nothing changes, because the keys there are text only

#### Scenario: Elsewhere
- **WHEN** the user clicks a transcript row with no copy label
- **THEN** nothing changes

#### Scenario: Mouse off
- **WHEN** `mouse=off`
- **THEN** no click is reported and the keys still work

### Requirement: Grouped settings stay in the config file

The system SHALL NOT list `auth`, `render`, `pass_env`, or `allow` as rows of the settings modal, and SHALL show a muted first row in the settings picker, which cannot be chosen, that names the config file as the place to change them.

#### Scenario: Footer names the file
- **WHEN** the settings picker is open
- **THEN** its first row names the config file for the grouped settings

### Requirement: Enter opens the form, u switches, and the footer names both

The system SHALL open the configuration form when the user presses Enter on a row of the provider picker, SHALL switch the session to the highlighted provider when the user presses `u` on that row, or Ctrl+U in a provider picker opened by a typed `/provider`, SHALL keep Enter switching during first-run setup, and SHALL show `u use` and `e configure` in the status line while the provider picker is open when a row is highlighted.

#### Scenario: Enter opens the form
- **WHEN** the user highlights `ollama` in the provider picker and presses Enter
- **THEN** the configuration form for `ollama` opens and the session stays on its current provider

#### Scenario: u switches
- **WHEN** the user highlights `ollama` and presses `u`
- **THEN** the session switches to `ollama` and the picker closes

#### Scenario: Footer
- **WHEN** the provider picker is open with a row highlighted
- **THEN** the status line shows `u use` and `e configure`

### Requirement: Ctrl+E configures a row of a typed provider picker

The system SHALL open the configuration form for the highlighted provider when the user presses Ctrl+E in the provider picker opened by a typed `/provider`, where letters filter the list, SHALL NOT send the key to the composer, and SHALL show `^E configure` in the status line while that picker is open.

#### Scenario: Ctrl+E after typing
- **WHEN** the user types `/provider`, highlights `work`, and presses Ctrl+E
- **THEN** the form for `work` opens and the composer still reads `/provider `

#### Scenario: Footer after typing
- **WHEN** the provider picker was opened by a typed `/provider`
- **THEN** the status line shows `^E configure`, and no `e configure` hint is shown

### Requirement: Enter on a provider opens its editor

The system SHALL open the provider form when the user presses Enter on any provider row, built-in or custom, SHALL NOT change the active provider on Enter, and SHALL keep `u` for switching.

#### Scenario: Enter on custom
- **WHEN** the user selects the `custom` row in the provider picker and presses Enter
- **THEN** the provider form opens and the active provider is unchanged

#### Scenario: Switch with u
- **WHEN** the user presses `u` on a provider row
- **THEN** that provider becomes active

## REMOVED Requirements

### Requirement: Ctrl+P opens a palette

**Reason**: The slash list reaches every command; Ctrl+P is free for a user binding.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: Modals are bordered frames with their title and hints on the border

**Reason**: Pickers have no frame.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: The provider form and the message actions use the same frame

**Reason**: Pickers have no frame.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: Modals fit the terminal

**Reason**: Pickers are full width with one line per row, so they always fit.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: The provider form is drawn in the modal component

**Reason**: The provider form is drawn as picker rows.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.
