## ADDED Requirements

### Requirement: Every picker is drawn above the prompt

The system SHALL draw every picker, list and form as full-width rows directly above the prompt, under the half-cell top edge, in the same layout as the slash command list, SHALL NOT draw a centred box, border, title row, filter row, rule or padding row, SHALL give every picker the slash list's window height and scroll the highlight within it, and SHALL erase the rows when the picker closes.

#### Scenario: Session picker
- **WHEN** the user runs `/sessions`
- **THEN** the sessions are drawn as full-width rows directly under the top edge above the prompt, with no border and no title row

#### Scenario: Long list
- **WHEN** a picker has more items than its window
- **THEN** the window scrolls to keep the highlighted row visible

#### Scenario: Close
- **WHEN** the picker closes
- **THEN** no picker row remains and the transcript fills the rows again

### Requirement: The open picker's keys show in the status line

The system SHALL, while a picker is open, end the status line with its keys: `enter choose` when it has rows, `esc close`, then each row action as its name and key, SHALL show them as text only, and SHALL restore the status line's figures when the picker closes.

#### Scenario: Sessions keys
- **WHEN** the session picker is open
- **THEN** the status line ends with `enter choose · esc close`, then `current directory ctrl+a`, `delete ctrl+x` and `rename ctrl+r`

#### Scenario: Closed
- **WHEN** the picker closes
- **THEN** the status line ends with the cost again

## MODIFIED Requirements

### Requirement: Picker rows can carry shortcut actions

The system SHALL allow a picker row to declare Ctrl-key actions, SHALL show each key and its action in the status line while the picker is open, SHALL run the action against the highlighted row without closing the picker, and SHALL keep every letter typing into the filter when the filter is not empty.

#### Scenario: Row shortcut
- **WHEN** the session picker highlights a row
- **THEN** Ctrl+R opens the rename prompt for that row and the picker returns afterwards

#### Scenario: Filter wins
- **WHEN** the user types `r` in the session picker
- **THEN** `r` filters the list rather than renaming

#### Scenario: Open picker takes Ctrl+D
- **WHEN** a picker is open and the user presses Ctrl+D
- **THEN** the highlighted row's delete action runs and the application does not quit

#### Scenario: Footer
- **WHEN** a picker has row actions
- **THEN** the status line lists each key and its action

### Requirement: The picker filter takes focus and shows a cursor

The system SHALL put the keyboard focus in the picker filter while the overlay is open, SHALL draw the filter in the prompt row as the picker's title, a colon and the filter text, with a visible cursor at its end, SHALL leave the composer's draft unchanged, SHALL append typed characters and remove them with Backspace, and SHALL show the draft again when the picker closes. The slash, `@` and editor lists filter on the composer text instead.

#### Scenario: Cursor
- **WHEN** the picker opens with an empty filter
- **THEN** the prompt row reads the picker's title and a colon, with a cursor after it

#### Scenario: Typing
- **WHEN** the user types `rev`
- **THEN** the filter reads `rev` with the cursor after it and the list narrows

#### Scenario: Backspace
- **WHEN** the filter is `rev` and the user presses Backspace
- **THEN** the filter reads `re` and the cursor sits after `e`

#### Scenario: Close
- **WHEN** the picker closes
- **THEN** the prompt row shows the draft again, with the cursor where it was

### Requirement: The directory list starts with this folder and its parent

The system SHALL begin every `/cd` listing with a `./` row for the folder being browsed, followed by a `../` row when a parent exists, SHALL make either the session root on Enter, SHALL open the parent when Tab or Right is pressed on `../`, and SHALL ignore Tab and Right on `./`.

#### Scenario: Row order
- **WHEN** the user opens `/cd` in a folder with subfolders
- **THEN** the rows read `./`, `../`, then the subfolders

#### Scenario: Leaf folder
- **WHEN** the user opens a folder with no subfolders and presses Enter on `./`
- **THEN** that folder becomes the session root

#### Scenario: Filesystem root
- **WHEN** the browser lists `/`
- **THEN** `./` is the only fixed row and no `../` appears

#### Scenario: Image browser
- **WHEN** the user opens `/image`
- **THEN** neither `./` nor `../` appears

## REMOVED Requirements

### Requirement: The picker is one borderless overlay

**Reason**: The picker is no longer a centred overlay.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: The picker height follows the terminal

**Reason**: Every picker uses the slash list's window.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: The picker has padding and a gap

**Reason**: The picker has no padding rows.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: The picker title row carries its labels

**Reason**: The picker has no title row; the filter is in the prompt row and the keys are in the status line.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: The picker is drawn on a panel background

**Reason**: The picker rows use the slash list's colours.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: The modal footer shows shortcut keys

**Reason**: The keys move to the status line.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: Command palette

**Reason**: Ctrl+P is removed; the slash list reaches every command.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: Picker width follows its content

**Reason**: Every picker is full width.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: The model picker's selected row has no left border

**Reason**: No picker draws a left accent bar.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: The session picker title row is a search prompt

**Reason**: The picker has no title row; the filter is in the prompt row.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.

### Requirement: A cut description continues on the highlighted row

**Reason**: Every row is one line, as in the slash list; a long description is cut.

**Migration**: Every picker draws above the prompt, as "Every picker is drawn above the prompt" requires.
