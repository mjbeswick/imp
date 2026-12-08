## ADDED Requirements

### Requirement: The open picker's keys end the prompt row

The system SHALL, while a picker is open, end the first prompt row with its keys, right aligned with at least two spaces before them: `enter choose` when it has rows, `esc close`, then each row action as its name and key; SHALL show them as text only; SHALL drop `enter choose` and `esc close` when all the keys do not fit, and every key when the row actions alone do not fit; and SHALL leave the status row's figures in place.

#### Scenario: Sessions keys
- **WHEN** the session picker is open at 120 columns
- **THEN** the prompt row ends with `enter choose · esc close · current directory ctrl+a · delete ctrl+x · rename ctrl+r`, and the status row still ends with the cost

#### Scenario: Short of room
- **WHEN** the provider picker is open at 80 columns, where its keys do not all fit
- **THEN** the prompt row ends with its row actions, without `enter choose · esc close`

#### Scenario: No room
- **WHEN** the prompt row's text leaves no room even for the row actions
- **THEN** no keys are drawn and the text is whole

#### Scenario: Closed
- **WHEN** the picker closes
- **THEN** the prompt row has no keys

## MODIFIED Requirements

### Requirement: Every picker is drawn above the prompt

The system SHALL draw every picker, list and form as full-width rows directly above the prompt, with no top edge, in the same layout as the slash command list, SHALL NOT draw a centred box, border, edge, title row, filter row, rule or padding row, SHALL give every picker the slash list's window height and scroll the highlight within it, and SHALL erase the rows when the picker closes.

#### Scenario: Session picker
- **WHEN** the user runs `/sessions`
- **THEN** the sessions are drawn as full-width rows directly above the prompt, with no edge, no border and no title row

#### Scenario: Long list
- **WHEN** a picker has more items than its window
- **THEN** the window scrolls to keep the highlighted row visible

#### Scenario: Close
- **WHEN** the picker closes
- **THEN** no picker row remains and the transcript fills the rows again

### Requirement: Picker columns stay aligned

The system SHALL draw every picker row as a 2-column gutter, the label, and the value in one aligned column, SHALL fit the label column to the longest non-heading label, at most two fifths of the width, SHALL cut what does not fit with `…`, except a name of a command, model, provider, agent, theme, mode or `@` skill, and SHALL list sessions with their state mark and title on the left and the highlighted session's directory on the right.

#### Scenario: Long session title
- **WHEN** a session title is wider than the picker allows
- **THEN** the title ends in `…` and the highlighted directory is whole

#### Scenario: Command names stay whole
- **WHEN** the command picker is too narrow for a description
- **THEN** the command name is whole and the description is cut

#### Scenario: Aligned counts
- **WHEN** sessions with titles of different lengths are listed
- **THEN** every right column starts in the same column

#### Scenario: Directory on the highlight
- **WHEN** the session picker highlights a session
- **THEN** its directory is shown in the right column, cut from the left, and other rows show no right column

#### Scenario: Settings values beside their labels
- **WHEN** the user opens `/settings` at 100 columns
- **THEN** every value starts in the same column, two columns after the longest setting label, and the note row does not move that column

#### Scenario: One layout
- **WHEN** the slash list and the theme picker are open in turn
- **THEN** both draw their labels from column 3 and their descriptions in an aligned column after the longest label

### Requirement: Pickers mark the current value one way

The system SHALL mark the current entry of any picker with `current` in its right column and with no gutter mark, SHALL mark the highlighted row with `>` in the gutter and the select background across the full width, SHALL show each agent profile's description in the right column, and SHALL open with the current entry highlighted.

#### Scenario: Model picker
- **WHEN** the model picker opens
- **THEN** the active model's right column reads `current`, its gutter has no mark, and its label has no `(current)` suffix

#### Scenario: Agent descriptions
- **WHEN** the agent picker opens
- **THEN** each profile shows its description in the right column

#### Scenario: Highlight moves away
- **WHEN** the highlight moves to another row
- **THEN** the current row keeps `current` and the highlighted row shows `>` and the select background

### Requirement: The picker filter takes focus and shows a cursor

The system SHALL put the keyboard focus in the picker filter while the overlay is open, SHALL draw the filter in the prompt row as the agent prompt, the picker's title, a colon and the filter text, with a visible cursor at its end, SHALL leave the composer's draft unchanged, SHALL append typed characters and remove them with Backspace, and SHALL show the draft again when the picker closes. The slash, `@` and editor lists filter on the composer text instead.

#### Scenario: Cursor
- **WHEN** the picker opens with an empty filter
- **THEN** the prompt row reads the agent prompt, the picker's title and a colon, such as `build> settings:`, with a cursor after it

#### Scenario: Typing
- **WHEN** the user types `rev`
- **THEN** the filter reads `rev` with the cursor after it and the list narrows

#### Scenario: Backspace
- **WHEN** the filter is `rev` and the user presses Backspace
- **THEN** the filter reads `re` and the cursor sits after `e`

#### Scenario: Close
- **WHEN** the picker closes
- **THEN** the prompt row shows the draft again, with the cursor where it was

## REMOVED Requirements

### Requirement: The open picker's keys show in the status line

**Reason**: The keys move to the prompt row, next to the typing, so the status row can be hidden.
**Migration**: See "The open picker's keys end the prompt row".
