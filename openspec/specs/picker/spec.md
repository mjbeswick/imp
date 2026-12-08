# picker Specification

## Purpose
Lets the user choose command values and paths in a centred overlay instead of typing them.

## Requirements

### Requirement: One picker serves command values

The system SHALL provide a single picker with a title, a filter, a scrolling list, a highlighted row, and cancel, SHALL open it in the chat for `/agent`, `/sessions`, `/verbosity`, `/model`, `/theme`, `/provider`, and `/mode` with no value, and after a command word and space when that command has values, SHALL apply a typed value directly, SHALL filter case-insensitively, SHALL move with Up/Down and page with PgUp/PgDn, SHALL choose with Enter, and SHALL cancel with Esc unchanged.

#### Scenario: Agent picker
- **WHEN** the user runs `/agent`
- **THEN** the profile list opens with the current profile highlighted

#### Scenario: Value after the word
- **WHEN** the user types `/agent ` and then `rev`
- **THEN** the agent picker opens, the filter holds `rev`, and the profiles narrow

#### Scenario: Typed value
- **WHEN** the user runs `/agent reviewer`
- **THEN** the session switches directly and no picker opens

#### Scenario: Verbosity picker
- **WHEN** the user runs `/verbosity` with no level
- **THEN** the picker lists `low`, `medium`, and `high` and choosing one applies it

#### Scenario: Theme and provider pickers
- **WHEN** the user runs `/theme` or `/provider` with no value in the chat
- **THEN** the picker opens with the current entry highlighted

#### Scenario: Mode picker
- **WHEN** the user runs `/mode` with no value in the chat
- **THEN** the picker lists `normal`, `strict`, and `yolo` with a description each, opens on the current mode, and marks it `current`

#### Scenario: Subcommand with an argument
- **WHEN** the user types `/provider add work` and presses Enter
- **THEN** the picker closes at the space after `add`, the composer holds the full line, and Enter runs it

#### Scenario: Filter
- **WHEN** the user types `rev` in the agent picker
- **THEN** only profiles whose names contain `rev` remain and the highlight moves to the first

#### Scenario: Cancel
- **WHEN** the user presses Esc
- **THEN** the picker closes and the session is unchanged

#### Scenario: Free text stays in the composer
- **WHEN** the user types `/stash ` or `/rename `
- **THEN** no picker opens and the composer keeps the text

#### Scenario: Empty result
- **WHEN** the filter matches nothing
- **THEN** the list shows a no-match row and Enter does nothing

### Requirement: Image picker attaches a file

The system SHALL open a browser for `/image` with no argument, SHALL show directories and PNG, JPEG, GIF, and WebP files under the session root, SHALL mark directories as navigable, SHALL open the highlighted directory on Enter, Tab, or Right, SHALL attach the highlighted image on Enter, and SHALL leave the browser open when a key opens a directory.

#### Scenario: Browse and attach
- **WHEN** the user runs `/image`, opens `Pictures`, highlights `shot.png`, and presses Enter
- **THEN** the picker closes and the image is attached to the next message

#### Scenario: Non-image file
- **WHEN** a `.txt` file is present
- **THEN** it is not listed

#### Scenario: Directory
- **WHEN** the highlight is on a directory and the user presses Enter
- **THEN** the browser lists that directory and nothing is attached

#### Scenario: Open with an arrow
- **WHEN** the highlight is on a directory and the user presses Right or Tab
- **THEN** the browser lists that directory and nothing is attached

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

### Requirement: Browsing pickers show their directory

The system SHALL put the directory being browsed in the title of the `/cd` and `/image` pickers, shortening the home directory to `~` and cutting from the left when it does not fit.

#### Scenario: Browse
- **WHEN** the user opens `/cd` in the home directory's `Projects/imp` and opens `src/`
- **THEN** the title reads `cd ~/Projects/imp/src`

### Requirement: A space in a value filter returns the line

The system SHALL close a value picker and return `/{word} {filter}` to the composer when its filter gains a space, so free-text subcommands can be typed through.

#### Scenario: Provider add
- **WHEN** the user types `/provider add work`
- **THEN** no picker is open and the composer holds the full line

### Requirement: The directory picker chooses with Enter

The system SHALL open a directory browser for `/cd` with no argument at the session root, SHALL make the highlighted folder the session root on Enter and close, SHALL open the highlighted folder on Tab or Right, SHALL go to the parent on Left, up to the filesystem root, and SHALL change the root only after the choice succeeds.

#### Scenario: Enter chooses
- **WHEN** the highlight is on `src/` and the user presses Enter
- **THEN** the picker closes and the session root becomes the absolute path of `src/`

#### Scenario: Tab opens
- **WHEN** the highlight is on `src/` and the user presses Tab or Right
- **THEN** the browser lists `src/` and the session root is unchanged

#### Scenario: Parent
- **WHEN** the user presses Left inside `src/`
- **THEN** the browser returns to the directory above it

#### Scenario: Filesystem root
- **WHEN** the browser is at `/` and the user presses Left
- **THEN** nothing moves

#### Scenario: Filter and choose
- **WHEN** the user types `pro` and presses Enter
- **THEN** the first matching folder becomes the session root

#### Scenario: Typed path
- **WHEN** the user runs `/cd ~/Projects/imp`
- **THEN** the root changes directly and no browser opens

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

### Requirement: The session picker searches session text

The system SHALL, when the `/sessions` filter matches no title and the user presses Enter, search the message text of every stored session case-insensitively, SHALL list up to twenty matching sessions newest first with a snippet around the first hit, SHALL title the picker `search "<text>"`, and SHALL resume a session chosen from the results.

#### Scenario: Hit
- **WHEN** a session mentions `wttr.in`, no title contains it, and the user types `wttr` and presses Enter
- **THEN** the picker lists that session with a snippet containing `wttr.in`

#### Scenario: Case
- **WHEN** the user searches `WTTR`
- **THEN** the same session is listed

#### Scenario: No hit
- **WHEN** no session mentions the text
- **THEN** the picker shows the no-match row and the session is unchanged

#### Scenario: Resume from a hit
- **WHEN** the user presses Enter on a result
- **THEN** that session opens as it does from the session list

### Requirement: Working sessions spin in the session picker

The system SHALL mark each live session whose agent is working with a spinner before its message count in `/sessions`, SHALL animate it while the picker is open, and SHALL show no spinner on idle or stored sessions.

#### Scenario: Working
- **WHEN** a live session is streaming a reply and the user opens `/sessions`
- **THEN** its row's right column starts with a spinner frame and the frame advances

#### Scenario: Idle
- **WHEN** a live session is idle
- **THEN** its row shows only the message count

### Requirement: The session picker groups sessions by day

The system SHALL group the session picker's rows under a heading for the local calendar day of each session's last activity, SHALL title the first group `Today` and every other group its full date, SHALL draw each heading as a row that is not selectable, SHALL count headings within the fixed window, and SHALL skip headings when the highlight moves.

#### Scenario: Today group
- **WHEN** a session was active today
- **THEN** it appears under `Today`

#### Scenario: Earlier day
- **WHEN** a session was last active on Wednesday 25 November 2026 and it is not today
- **THEN** it appears under the heading `Wed Nov 25 2026`

#### Scenario: Highlight skips a heading
- **WHEN** the highlight moves down from the last session under `Today`
- **THEN** the highlight lands on the first session under the next heading, not on the heading

#### Scenario: Heading in the window
- **WHEN** the window holds a heading and its sessions
- **THEN** the heading takes one row of the window and the box height does not change

### Requirement: Ctrl+A filters sessions to the current directory

The system SHALL filter the session picker to sessions whose directory is the current session root when the user presses Ctrl+A, SHALL clear that filter when the user presses Ctrl+A again, and SHALL leave the typed filter unchanged.

#### Scenario: Filter on
- **WHEN** the user presses Ctrl+A in the session picker
- **THEN** only sessions in the current directory remain listed

#### Scenario: Filter off
- **WHEN** the directory filter is on and the user presses Ctrl+A again
- **THEN** all sessions are listed again

### Requirement: Model favourites

The system SHALL let the user mark model rows in the `/model` picker as favourites with Ctrl+F, SHALL store favourites in a file next to the recent-models file, one `provider::model` value per line, SHALL list favourites first in the model picker, each marked with a star, and SHALL keep the highlight on the same row when a favourite is toggled.

#### Scenario: Mark a model as favourite
- **WHEN** the user opens `/model`, highlights a model row, and presses Ctrl+F
- **THEN** the row is marked with a star, the favourite is written to the favourites file, and a toast reads `favourite: <model>`

#### Scenario: Unmark a favourite
- **WHEN** the user presses Ctrl+F on a row that is already a favourite
- **THEN** the star is removed, the row is removed from the favourites file, and a toast reads `unfavourite: <model>`

#### Scenario: Favourites stay at the top
- **WHEN** the user opens `/model` with favourites saved from an earlier session
- **THEN** the favourite rows appear first, in the order the catalog lists them, and the other rows follow in their usual order

#### Scenario: Favourite survives a restart
- **WHEN** the user marks a model as favourite, quits, and opens `/model` in a new session
- **THEN** the model is still marked and listed first

#### Scenario: Highlight stays on the toggled row
- **WHEN** the user presses Ctrl+F on a row that moves to the top of the list
- **THEN** the highlight stays on that same row

#### Scenario: The f letter types into a filter
- **WHEN** the filter already holds text and the user types `f`
- **THEN** the `f` is added to the filter and no favourite changes

#### Scenario: A favourite whose provider is not usable
- **WHEN** a saved favourite names a provider that is not in the model list
- **THEN** the row is not shown, and the favourite stays in the file for when the provider is usable again

#### Scenario: Write failure
- **WHEN** the favourites file cannot be written
- **THEN** an error row is shown and the picker keeps its previous favourite state

### Requirement: Session rows show their change name

The system SHALL draw a session's change name, when the session has one, muted at the right of its row, SHALL omit the change label when no change name is set, and SHALL drop that name before cutting the session title when the row is narrow.

#### Scenario: Row with a change name
- **WHEN** a session belongs to the change `settings-window-usability`
- **THEN** its row shows `settings-window-usability` muted at the right edge

#### Scenario: Row without a change name
- **WHEN** a session has no change name
- **THEN** its row shows nothing at the right edge

#### Scenario: Narrow row
- **WHEN** a row is too narrow for both its title and its change name
- **THEN** the change name is dropped and the title is kept whole where it fits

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
