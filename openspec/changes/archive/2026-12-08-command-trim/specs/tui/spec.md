## ADDED Requirements

### Requirement: /new takes a prompt

The system SHALL accept `/new <prompt>` in the chat and start a live session that sends the prompt as its first message while the current session stays in view, SHALL switch to a new empty session for bare `/new`, SHALL refuse a prompt that begins with `/`, SHALL refuse with the inbox's message when four sessions are live and none is idle, and SHALL NOT provide `/spawn`.

#### Scenario: New with a prompt
- **WHEN** the user runs `/new fix the parser` in a session
- **THEN** a live session starts with that prompt, the current session stays current, and the transcript says the session is running in the background

#### Scenario: Bare new
- **WHEN** the user runs `/new`
- **THEN** a new empty session starts and becomes the current session

#### Scenario: Prompt that is a command
- **WHEN** the user runs `/new /compact`
- **THEN** no session starts and a line says a prompt cannot begin with `/`

#### Scenario: Four sessions live
- **WHEN** four sessions are live and none is idle, and the user runs `/new fix the parser`
- **THEN** no session starts and the inbox's message is shown

#### Scenario: Line mode new with a prompt
- **WHEN** the user runs `/new fix the parser` in line mode
- **THEN** the history is cleared and the prompt is sent as the first message

#### Scenario: Spawn removed
- **WHEN** the user runs `/spawn fix the parser`
- **THEN** the reply says the command is unknown and names the nearest command

### Requirement: /edit opens the configured editor

The system SHALL provide `/edit [target]` in the terminal UI and line mode, SHALL open the target, or the session directory when omitted, in the first editor that is set from: `editor` in the config, `visual` in the config, `$EDITOR`, `$VISUAL`, then the OS opener, SHALL run a terminal editor (`editor`, `$EDITOR`) in the foreground and restore the chat when it exits, SHALL launch a GUI editor or the OS opener detached and keep the chat running, and SHALL NOT provide `/editor` or `/open`.

#### Scenario: Terminal editor
- **WHEN** `editor = vim` is in the config and the user runs `/edit notes.md`
- **THEN** vim opens `notes.md` in the foreground and the chat returns after it exits

#### Scenario: Config GUI editor before the environment
- **WHEN** `visual = code` is in the config, `$EDITOR` is `vim`, and the user runs `/edit src/main.rs`
- **THEN** code opens `src/main.rs` detached and the chat keeps running

#### Scenario: Nothing set
- **WHEN** no editor is set in the config or the environment and the user runs `/edit`
- **THEN** the OS opener opens the session directory

#### Scenario: Old name
- **WHEN** the user runs `/editor`
- **THEN** the reply says the command is unknown and names `/edit`

### Requirement: /edit offers file and directory completion

The terminal UI SHALL offer matching files and directories inside the session directory after `/edit `, SHALL allow narrowing a nested path, SHALL insert the highlighted path into the draft on Tab without opening it, and SHALL open the chosen or typed target on Enter through the editor target checks.

#### Scenario: Complete a nested file
- **WHEN** the user types `/edit src/ma` and presses Tab on `main.rs`
- **THEN** the draft reads `/edit src/main.rs` and no editor has launched

#### Scenario: Choose a directory
- **WHEN** the user highlights a directory and presses Enter
- **THEN** the editor opens that directory and the session directory stays in place

#### Scenario: No matching path
- **WHEN** the user enters a path with no completion matches
- **THEN** `/edit` applies its target checks to the typed path

### Requirement: /export writes the conversation to Markdown

The system SHALL provide `/export [path]` in both front-ends, SHALL write the conversation to `imp-<session id>.md` in the session directory when no path is given, SHALL resolve a relative path against the session directory, SHALL refuse a path that exists, and SHALL write a `# <title>` heading, one `## You` or `## imp` section per user or assistant message, and one `- tool: <name>` line per tool call, leaving out system messages, reasoning, tool results and images.

#### Scenario: Default path
- **WHEN** the user runs `/export` in a session with two exchanges
- **THEN** `imp-<session id>.md` is written in the session directory with two `## You` and two `## imp` sections, and the reply reads `exported to <path>`

#### Scenario: Tool calls
- **WHEN** an assistant message called `read`
- **THEN** its section has a `- tool: read` line, and the tool's output is not in the file

#### Scenario: Existing file
- **WHEN** the user runs `/export notes.md` and `notes.md` exists
- **THEN** nothing is written and an error line says the file exists

## MODIFIED Requirements

### Requirement: The status line reports tokens and cost

The system SHALL end the status bar with the estimated context tokens, with their whole-percent share of the context window, capped at 100, when the window is known, then the model name, the served model when it differs, the permission mode, even when `normal`, the effort as bare `/effort` names it, and the cost of this process's messages. It SHALL refresh the figures after every request, SHALL NOT show the cache hit share, and SHALL omit a figure it cannot compute.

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
- **WHEN** a new session is idle in `~/src/imp` with model `deepseek-flash`, mode `normal`, thinking on and no effort set
- **THEN** the status bar reads `~/src/imp` at the left and `0 (0%) · deepseek-flash · normal · default · $0.00` at the right

#### Scenario: Thinking off
- **WHEN** the user runs `/effort off`
- **THEN** the effort figure in the status bar reads `off`

### Requirement: The interface is keyboard first

The system SHALL provide Enter to send, or mid-turn to steer or queue, Ctrl+Q to switch that, Shift+Enter, Alt+Enter, or Ctrl+J for a newline, Esc to cancel a turn, Ctrl+R to retry, Ctrl+T to toggle thinking, Ctrl+E to expand tool rows, Ctrl+L to clear the view, PgUp/PgDn to scroll, Ctrl+C to decline, close, clear, or stop before it quits, and Ctrl+D to exit from an empty draft, SHALL decode those keys from control bytes or `CSI` sequences, and SHALL NOT type escape parameters as text.

#### Scenario: Send a message
- **WHEN** the user types text and presses Enter
- **THEN** the text is sent and the input clears

#### Scenario: Clear a draft
- **WHEN** the session is idle, the composer holds text, and the user presses Ctrl+C
- **THEN** the text is deleted, nothing is sent, and the app stays open

#### Scenario: Quit guard
- **WHEN** the composer is empty, nothing runs, and the user presses Ctrl+C once
- **THEN** the app stays open and asks for a second press

#### Scenario: Draft mid-turn
- **WHEN** a turn is streaming, the composer holds text, and the user presses Ctrl+C
- **THEN** the draft is cleared and the turn keeps running

#### Scenario: Cancel then exit
- **WHEN** a turn is streaming, the composer is empty, and the user presses Ctrl+C twice
- **THEN** the first press stops the turn and the second asks before exiting

#### Scenario: Picker open
- **WHEN** a picker is open, the composer is empty, and the user presses Ctrl+C
- **THEN** the picker closes and the app stays open

#### Scenario: Picker open with text
- **WHEN** a picker is open and the composer holds text
- **THEN** Ctrl+C closes the picker, clears the text, and the app stays open

#### Scenario: Confirmation open
- **WHEN** a command confirmation or an `ask` question is open and the user presses Ctrl+C
- **THEN** it is declined and the app stays open

#### Scenario: Start a second line
- **WHEN** the user types a line and presses Shift+Enter
- **THEN** the caret moves to a new row, nothing is sent, and the first line stays in the composer

#### Scenario: Terminals without modifier reporting
- **WHEN** the terminal never reports Shift+Enter separately
- **THEN** Alt+Enter and Ctrl+J still start a new line

#### Scenario: Cancel a running turn
- **WHEN** the user presses Esc while a turn is streaming or running a tool
- **THEN** the turn stops at its next check, the partial answer stays on screen, and the input line accepts text again

#### Scenario: Disambiguated control keys
- **WHEN** the terminal reports Ctrl+C as `CSI 99;5u`
- **THEN** it follows the same rule as a raw 0x03

#### Scenario: Page keys
- **WHEN** the terminal sends `CSI 5~` or `CSI 6~`
- **THEN** the transcript pages up or down and no `5~` or `6~` text reaches the composer

#### Scenario: Expand moved
- **WHEN** the user presses Ctrl+E after a tool call
- **THEN** the latest turn's tool rows expand, and Ctrl+O goes to the next waiting session instead

#### Scenario: Newline keys
- **WHEN** the user presses Alt+Enter or Ctrl+J, or the terminal reports Shift+Enter
- **THEN** a newline is inserted and nothing is sent

#### Scenario: Ctrl+C stops a turn
- **WHEN** a turn is running, the draft is empty, and the user presses Ctrl+C
- **THEN** the turn stops and imp stays open

#### Scenario: Ctrl+C clears a draft first
- **WHEN** a turn is running and the draft holds text
- **THEN** Ctrl+C clears the draft and the turn goes on

#### Scenario: Ctrl+C on a prompt
- **WHEN** a confirmation is open and the user presses Ctrl+C
- **THEN** the command does not run, the turn stops, and imp stays open

#### Scenario: Quitting takes two
- **WHEN** nothing runs, the draft is empty, and the user presses Ctrl+C
- **THEN** a line says `Ctrl+C again to quit`, and a second Ctrl+C within two seconds exits

#### Scenario: Ctrl+D keeps a draft
- **WHEN** the composer holds text and the user presses Ctrl+D
- **THEN** nothing happens and the draft stays

#### Scenario: Ctrl+D quits
- **WHEN** the composer is empty and the user presses Ctrl+D
- **THEN** the app exits

#### Scenario: Retry key
- **WHEN** the last reply is done and the user presses Ctrl+R
- **THEN** the reply and its tool rows are replaced by a new turn for the same message

#### Scenario: Thinking key
- **WHEN** the user presses Ctrl+T
- **THEN** thinking switches for the next turn, and the reply reads `thinking: on` or `thinking: off`

### Requirement: Help is grouped, aligned, and shared

The system SHALL print help in named sections, SHALL show defaults as `(default: X)`, SHALL describe every subcommand listed under usage, SHALL show only keys that work in the current front-end, SHALL keep chat-only input such as `!cmd` out of the shell examples, and SHALL use the same command table for `--help`, `/help`, and line mode.

#### Scenario: Aligned sections
- **WHEN** the user runs `imp --help`
- **THEN** every flag starts in one column and every description in every section starts in one shared column

#### Scenario: Long entry
- **WHEN** an example command is longer than the column cap
- **THEN** it keeps its own row and its description starts on the next row at the shared column

#### Scenario: Wrapped description
- **WHEN** a flag description is wider than the terminal
- **THEN** it wraps under the description column and the flag row stays whole

#### Scenario: Command sections
- **WHEN** the user runs `/help`
- **THEN** the commands appear in sections with aligned rows, no keys section, and a last line pointing to `?` for the keys

#### Scenario: Narrow terminal
- **WHEN** the width is 60 columns
- **THEN** no help row is wider than 60 and no flag name is cut

#### Scenario: Hackberry width
- **WHEN** the width is 54 or 40 columns
- **THEN** no help row is wider than the screen, and at 40 each description sits under its cell

#### Scenario: Default row
- **WHEN** a flag has a default
- **THEN** `(default: X)` is on its own row at the description column and is never split

#### Scenario: Example note
- **WHEN** `imp --help` lists `imp "why is the build failing?"`
- **THEN** the row above it reads `# one request, then exit`

#### Scenario: Colour
- **WHEN** `imp --help` prints to a pipe or with `NO_COLOR` set
- **THEN** it contains no escape sequences

#### Scenario: Flag help
- **WHEN** the user runs `imp --help` in an 80-column terminal
- **THEN** no line exceeds 80 columns, every flag appears once, and defaults are shown

#### Scenario: Same commands everywhere
- **WHEN** help is printed in the chat, line mode, or with `--help`
- **THEN** the same twenty-three commands and the same flags are named in each

#### Scenario: Keys per front-end
- **WHEN** the user runs `/help` in line mode
- **THEN** no picker, scroll, or Tab key is listed

#### Scenario: Subcommands
- **WHEN** the user runs `imp --help`
- **THEN** `init` and `prompt` each carry a one-line description

#### Scenario: Shell examples
- **WHEN** the user runs `imp --help`
- **THEN** every example line is a command the shell accepts, and `!cmd` is described as chat input

#### Scenario: Unknown option
- **WHEN** the user runs `imp --bogus`
- **THEN** stderr names the option and points to `imp --help`

#### Scenario: Unknown command
- **WHEN** the user types `/compac`
- **THEN** the reply suggests `/compact`

### Requirement: The session root can be inspected and changed

The system SHALL show the session root for a bare `/cd`, SHALL change it for `/cd <path>`, SHALL open a directory browser rooted at the session directory for `/cd` with no path in the chat interface, SHALL expand a leading `~`, SHALL resolve a relative path against the current root, SHALL refuse a missing path or a file without changing anything, SHALL keep the conversation, SHALL reload instructions, skills, memory, and the system prompt, and SHALL report the new root and the cache reset.

#### Scenario: Show the root
- **WHEN** the user runs `/cd` with no path in the chat interface
- **THEN** the prompt row shows the session root, and `/cwd` is an unknown command

#### Scenario: Change the root
- **WHEN** the user runs `/cd /Users/michael/Projects/imp`
- **THEN** the transcript names the new root and says the prompt cache was reset

#### Scenario: Tilde
- **WHEN** the user runs `/cd ~/Projects`
- **THEN** the root becomes the home directory joined with `Projects`

#### Scenario: Relative path
- **WHEN** the user runs `/cd ..` from `~/Projects/imp`
- **THEN** the root becomes `~/Projects`

#### Scenario: Missing path
- **WHEN** the user runs `/cd /nope`
- **THEN** the transcript reports that the directory does not exist and the root is unchanged

#### Scenario: A file
- **WHEN** the user runs `/cd Cargo.toml`
- **THEN** the transcript reports that the path is not a directory and the root is unchanged

#### Scenario: Bare command
- **WHEN** the user runs `/cd` with no path in the chat interface
- **THEN** a directory browser opens at the session root

#### Scenario: Line mode bare command
- **WHEN** the user runs `/cd` with no path in line mode
- **THEN** the absolute root prints, then the usage `cd <path>`, and nothing changes

#### Scenario: History kept
- **WHEN** the root changes after several turns
- **THEN** the conversation is still present and the next request carries the new instructions

#### Scenario: No model request
- **WHEN** either command runs
- **THEN** nothing is sent to the model

### Requirement: Command replies are consistent

The system SHALL report an unknown command or value in the error role with the nearest command or the valid values, SHALL confirm a setting change as `{setting}: {value}` in both front-ends, and SHALL confirm a rename once, after the session has been renamed, and report a failed rename in the error role instead.
The title bar SHALL show a new title only once the rename is saved. A `/rename` or `/todo` change sent while a turn runs SHALL get a line at once saying it is saved when the turn ends.

#### Scenario: Unknown value
- **WHEN** the user runs `/verbosity loud` or `/nope`
- **THEN** the reply is in the error role and names the valid values or the nearest command

#### Scenario: Toggle feedback
- **WHEN** the user runs `/effort off`
- **THEN** both front-ends reply `effort: off`, and `/think` is an unknown command

#### Scenario: Rename confirmed once
- **WHEN** the user runs `/rename walk two` and the rename is saved
- **THEN** exactly one line reads `renamed to "walk two"`

#### Scenario: Rename that fails
- **WHEN** the user runs `/rename walk two` and the save fails
- **THEN** the transcript shows an error line and no `renamed to` line, and the title bar keeps the old title

#### Scenario: Rename during a turn
- **WHEN** a turn is running and the user runs `/rename walk two` or `/todo add x`
- **THEN** a line reads `saved when the turn ends` at once, and the confirmation follows when the turn ends

### Requirement: A keys card lists the chat keys

The system SHALL open a keys card listing the chat keys in the picker when the user types `?` into an empty composer, SHALL NOT provide a `/keys` command, SHALL close it with Esc or `?`, and SHALL show the keys that act in every overlay and confirmation in the status line or that view's hint.

#### Scenario: Keys card
- **WHEN** the composer is empty and the user types `?`
- **THEN** the keys card opens and nothing is sent

#### Scenario: Question mark in text
- **WHEN** the composer holds `why` and the user types `?`
- **THEN** the composer reads `why?` and no card opens

#### Scenario: Keys command
- **WHEN** the user opens the keys card with `?`
- **THEN** each key with a fallback shows it, such as `Shift+Enter, Alt+Enter, Ctrl+J`, and `/keys` is an unknown command

### Requirement: Argument autocomplete covers the known-value commands

The system SHALL autocomplete the argument of `/effort`, `/verbosity`, `/mode`, `/skill`, and `/edit`, and of `/agent`, `/theme`, and `/provider use|edit|delete` from their known names.

#### Scenario: Effort values

- **WHEN** the user types `/effort ` and a letter
- **THEN** the matching effort levels (`off`, `default`, `low`, `medium`, `high`) are offered

#### Scenario: Change names

- **WHEN** the user types `/change ` and a letter
- **THEN** no change list opens, because `/change` is not a command

## REMOVED Requirements

### Requirement: /new and /spawn take a prompt

**Reason**: `/spawn` is removed; `/new <prompt>` now starts the session in the background.
**Migration**: Use `/new <prompt>`.

### Requirement: /edit opens a terminal editor in the foreground

**Reason**: `/edit` now picks a terminal or GUI editor from the config and the environment.
**Migration**: Use `/edit`; see "/edit opens the configured editor".

### Requirement: /editor launches a GUI editor without blocking

**Reason**: `/editor` is merged into `/edit`.
**Migration**: Set `visual` in the config and use `/edit`.

### Requirement: /editor offers file and directory completion

**Reason**: The completion moves to `/edit`.
**Migration**: Type `/edit ` for the same completion.
