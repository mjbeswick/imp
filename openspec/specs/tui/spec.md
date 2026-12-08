# tui Specification

## Purpose
Defines the terminal interface: what the user sees while a turn runs, which keys exist, what the status line reports, and how the terminal is left after any exit.

## Requirements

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

### Requirement: Every rendered line fits the terminal

The system SHALL clamp every drawn row to the terminal width, SHALL disable the terminal's automatic wrapping while drawing and restore it after, SHALL erase each row before writing it, SHALL clear everything below the status line, and SHALL begin each row at column one.

#### Scenario: Narrow terminal
- **WHEN** the terminal is 40 columns and the status line is longer
- **THEN** the status is truncated with an ellipsis and no row wraps onto the next

#### Scenario: Shrinking window
- **WHEN** the window shrinks between frames
- **THEN** the next frame has no leftover text from the wider one

#### Scenario: No debris
- **WHEN** a menu closes
- **THEN** the rows it used are erased and the chat pane grows back

#### Scenario: Raw terminal mode
- **WHEN** the TUI renders a frame while terminal output processing is disabled
- **THEN** each row boundary emits carriage return and line feed before the next row

#### Scenario: Empty rows before the input
- **WHEN** a short conversation leaves blank rows above the input
- **THEN** the input prompt begins at column one

### Requirement: Line mode frames each turn

The system SHALL print a prompt only when stdin is a terminal, SHALL start model output on a fresh line, and SHALL NOT emit a prompt or escape sequences when piped.

#### Scenario: Interactive line mode
- **WHEN** the user types a message and presses Enter
- **THEN** the answer begins on the next line, never appended to the typed line

#### Scenario: Piped
- **WHEN** input is a pipe
- **THEN** output contains no `> ` prompt and no escape bytes

#### Scenario: Enter arrives as a bare carriage return
- **WHEN** the terminal sends `\r` without translating it to `\n`
- **THEN** the entry is submitted and no `^M` appears in the input

### Requirement: Output streams as it arrives

The system SHALL render each token within 100 ms of receiving it, keep the newest line visible while following the tail, scroll a page per PgUp or PgDn, hold the viewed rows in place when new output arrives while detached, show the number of unseen rows in the status line, and resume following when PgDn reaches the newest row or the composer is next edited.

#### Scenario: Long answer
- **WHEN** an answer longer than the pane arrives over several seconds
- **THEN** text grows continuously and the pane follows the tail

#### Scenario: Scroll detaches
- **WHEN** the user presses PgUp during streaming
- **THEN** following stops, the viewed rows stay put as more output arrives, and the status line shows a count of unseen rows such as `↑ 12`

#### Scenario: Scroll to the top
- **WHEN** the user keeps pressing PgUp
- **THEN** the view stops at the first transcript row and the unseen count keeps growing

#### Scenario: Resume following
- **WHEN** the user presses PgDn until the newest row is visible, or edits the composer
- **THEN** the view follows the tail again and the unseen count disappears

#### Scenario: Scrolling without streaming
- **WHEN** the user presses PgUp at an idle prompt
- **THEN** earlier rows appear and no request is sent

#### Scenario: Half-written markup
- **WHEN** a stream stops in the middle of a link or a fence
- **THEN** the partial line renders as plain text and no broken escape sequence reaches the terminal

### Requirement: Thinking is collapsed by default

The system SHALL show reasoning content as a single dim line with its token count, expandable inline on request, and SHALL keep the collapsed state across turns.

#### Scenario: Expanded reasoning
- **WHEN** the user expands a thinking line
- **THEN** the full reasoning appears in place, dimmed, and can be collapsed again

### Requirement: Tool activity is one line each

The system SHALL render each tool call as one row with what it does, its arguments, and elapsed time, SHALL spin while it runs and then show `✓`, `!` for a non-zero exit, or `✗` for a decline or failure, SHALL put a preview on indented wrapped lines, SHALL show the last three output lines of a non-zero exit, SHALL show a decline once as `declined`, SHALL update the row in place, SHALL charge only the tool's work, and SHALL expand the latest turn's tool rows on Ctrl+E and one row on a click.

#### Scenario: Failed tool
- **WHEN** a command runs and exits with code 1
- **THEN** its row starts with `!` in the accent colour, not `✗`, and still carries the duration

#### Scenario: Bold mark
- **WHEN** a tool row is drawn
- **THEN** the leading mark is bold and the rest of the row keeps its role colour

#### Scenario: Failure detail
- **WHEN** a command exits non-zero and its first output line is `Changes: render-on-change`
- **THEN** that text starts on its own indented line and is never appended after the exit code

#### Scenario: Wrapped summary
- **WHEN** a tool summary is wider than the terminal
- **THEN** every continuation line begins at the row's content indent

#### Scenario: While it runs
- **WHEN** a tool call is running
- **THEN** one row shows the call with an animated spinner, the status line shows no spinner, and the transcript has no second row for it

#### Scenario: Spinner advances
- **WHEN** a call runs for 300 ms
- **THEN** its leading glyph has advanced through at least two frames

#### Scenario: When it finishes
- **WHEN** the call returns
- **THEN** the same row carries its mark, the result summary, and the time the tool took

#### Scenario: Confirmation is not charged
- **WHEN** a confirmation is left open for 50 seconds and the command runs for 5 ms
- **THEN** the row reports milliseconds, not the wait

#### Scenario: Refused call
- **WHEN** a write is refused because the path is outside the session
- **THEN** the row shows `✗` with the reason

#### Scenario: Expand the last call
- **WHEN** the user presses Ctrl+E after a turn with a `✗` row and then a `✓` row
- **THEN** both rows show their full arguments and output, and pressing it again collapses them

#### Scenario: Exit tail
- **WHEN** a command exits 1 after printing ten lines
- **THEN** the last three lines appear under its row, one per line, below a count of the seven before them

#### Scenario: Expanded arguments
- **WHEN** a shell call running `python3 calc.py` is expanded
- **THEN** it shows `$ python3 calc.py` and no JSON

#### Scenario: Click a row
- **WHEN** the mouse is on and the user clicks one tool row of the latest turn
- **THEN** only that row expands

#### Scenario: Declined call
- **WHEN** the user declines a command
- **THEN** its row shows a muted `✗` and `declined`, and no other row repeats the decline

### Requirement: Two front-ends share one loop

The system SHALL offer a line mode and a full-screen chat mode, SHALL pick the full-screen mode when both stdin and stdout are terminals, SHALL pick the line mode otherwise, and SHALL allow the line mode to be forced with `--cli`. It SHALL NOT provide a flag that forces the full-screen mode.

#### Scenario: Interactive launch
- **WHEN** the user runs `imp` in a terminal
- **THEN** the full-screen chat opens

#### Scenario: Scripted launch
- **WHEN** stdout is a pipe
- **THEN** the line mode runs, printing plain text with no escape sequences

#### Scenario: Forced
- **WHEN** the user passes `--cli` in a terminal
- **THEN** the line mode runs without taking over the screen

#### Scenario: No forced chat
- **WHEN** the user passes `--chat`
- **THEN** it is rejected as an unknown option

#### Scenario: Same behaviour
- **WHEN** the same prompt is sent in either mode
- **THEN** the same tools run and the same history is recorded

### Requirement: The interface redraws only when something changes

The system SHALL render a frame only when a key was handled, an event arrived from the session, a resize was noticed, or a visible state changed, SHALL NOT repaint an idle screen on a timer, and SHALL draw the streaming spinner at no more than ten frames a second.

#### Scenario: Idle screen
- **WHEN** the interface sits at an empty prompt with no keys and no events
- **THEN** it writes nothing to the terminal until something changes

#### Scenario: Spinner
- **WHEN** a turn is streaming and the spinner advances
- **THEN** frames are at least 100 ms apart

#### Scenario: Keystroke still repaints
- **WHEN** the user types a character
- **THEN** the frame is redrawn immediately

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

### Requirement: The app prints its session id on exit

The system SHALL print the current session id to stderr whenever an exit follows a session being opened, covering the full-screen chat, line mode, and a one-shot prompt, SHALL use the form `resume with imp -r <id>`, and SHALL print it only after the alternate screen, cursor, and cooked input are restored. It SHALL NOT print a session id for commands that open no session, such as `--help`, `--version`, `--list`, `--rename`, `--delete`, `init`, and `prompt`.

#### Scenario: Chat exit
- **WHEN** the user quits the full-screen chat with Ctrl+C
- **THEN** the primary screen shows one line naming the session id that `imp -r` accepts

#### Scenario: Line mode exit
- **WHEN** an interactive `--cli` session ends with `/quit` or end of input
- **THEN** the same resume line is printed

#### Scenario: One-shot exit
- **WHEN** `imp "why is the build failing?"` finishes its single turn
- **THEN** the resume line is printed after the answer

#### Scenario: Piped output stays clean
- **WHEN** stdout is a pipe
- **THEN** the resume line goes to stderr and the piped answer contains no session id

#### Scenario: No session created
- **WHEN** the user runs `imp --list`
- **THEN** no resume line is printed

### Requirement: Confirmation prompts appear inline

The system SHALL ask before a destructive command or a memory write on one row in the input area, naming the verb alone when the tool row names the command, SHALL show each answer as a chip, a bracketed key then its label, SHALL accept `y` or Enter, `n`, and `s` and `a` where offered, SHALL decline and stop the turn on Esc, returning the prompt, SHALL treat `y` and Enter as the default answer, and SHALL wait until answered, with no deadline and no countdown.

#### Scenario: Declined command
- **WHEN** the model asks to run `rm -rf build` and the user refuses
- **THEN** the model receives a tool result stating the user declined and the turn continues

#### Scenario: Ask once
- **WHEN** a confirmation opens for a command
- **THEN** the command appears once, in the tool row above, and the prompt reads `run it?   [y] yes  [n] no  [s] session  [a] always`

#### Scenario: Long command
- **WHEN** the command in a confirmation is longer than the row
- **THEN** the command is cut in the middle in the tool row and the prompt keeps its chips

#### Scenario: Deadline shown
- **WHEN** a confirmation opens
- **THEN** its row shows the question and chips and no seconds left

#### Scenario: Unknown verb
- **WHEN** the action does not start with run, write, save, or delete
- **THEN** the prompt reads `approve?   [y] yes  [n] no`

#### Scenario: Chip colours
- **WHEN** a confirmation opens in a colour terminal
- **THEN** each key letter is bold in the accent colour and the labels are muted

#### Scenario: Attention
- **WHEN** a confirmation opens
- **THEN** the terminal bell rings once and does not ring again for that prompt

#### Scenario: No answer
- **WHEN** a confirmation has been open for ten minutes
- **THEN** it is still open, the command has not run, and the turn is still waiting

#### Scenario: Esc stops the turn
- **WHEN** the user presses Esc on a confirmation
- **THEN** the command does not run, the turn stops, and the composer is ready for the next message

#### Scenario: Enter approves
- **WHEN** the user presses Enter on a confirmation
- **THEN** the command runs as if `y` were pressed

#### Scenario: Interrupt a prompt
- **WHEN** the user presses Ctrl+C while a confirmation is open
- **THEN** the prompt closes, the command does not run, and the turn stops

#### Scenario: Always is not offered
- **WHEN** a confirmation cannot be approved beyond once
- **THEN** the prompt shows only `[y] yes  [n] no`, and `s` and `a` do nothing

### Requirement: Questions are answerable by key or by typing

The system SHALL render an `ask` request as a picker above the input line listing the choices with number keys, SHALL start a custom answer on a typed letter, kept as its first character, or on Space, empty, SHALL edit that answer with the composer's keys, SHALL show `type to answer   Esc stop` under the choices, SHALL ignore Enter on an empty answer, and SHALL leave the question unanswered and stop the turn on Esc.

#### Scenario: Pick by number
- **WHEN** the question offers three choices
- **THEN** pressing 2 selects the second and the answer is sent immediately

#### Scenario: Type an answer
- **WHEN** the user types a sentence on an open question and presses Enter
- **THEN** that sentence, first letter included, is the answer and it appears in the transcript

#### Scenario: Two choices that are not yes and no
- **WHEN** the choices are `Python` and `Rust` and the user types `yes`
- **THEN** the answer row reads `yes` and nothing is sent

#### Scenario: Empty answer
- **WHEN** the answer row is empty and the user presses Enter
- **THEN** nothing is sent and the row stays open

#### Scenario: Dismiss
- **WHEN** the user presses Esc on a question
- **THEN** the question closes, the tool result says it was not answered, the turn stops, and the input is ready

#### Scenario: Start with a digit
- **WHEN** the user presses Space on an open question, then types `3 files`
- **THEN** the answer row reads `3 files` and no choice is picked

#### Scenario: Edit the answer
- **WHEN** the answer row reads `use the old parser` and the user presses Ctrl+W
- **THEN** it reads `use the old `

#### Scenario: Paste into the answer
- **WHEN** imp holds a copy and the user presses Ctrl+V in the answer row
- **THEN** the copy is inserted at the caret

### Requirement: Input history is kept and recalled

The system SHALL persist submitted prompts to a history file, SHALL recall them with Up and Down when the caret is on the first or last composer row, SHALL move the caret between composer rows before leaving the composer, SHALL skip consecutive duplicates, and SHALL cap the file at 1,000 entries.

#### Scenario: Recall
- **WHEN** the user presses Up with the caret on the first composer row
- **THEN** the previous prompt appears in the composer and can be sent unchanged

#### Scenario: Across sessions
- **WHEN** a new session starts
- **THEN** the previous session's prompts are still recallable

#### Scenario: Duplicate suppression
- **WHEN** the same prompt is sent twice in a row
- **THEN** it appears once in history

#### Scenario: Rows before history
- **WHEN** the composer holds three rows and the caret is on the third
- **THEN** Up moves the caret to the second row and the recalled history entry does not appear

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

### Requirement: The interface uses colour with meaning

The system SHALL colour by role rather than by text, SHALL paint inline code in the text colour on a tint of the code colour and not bold, SHALL keep fenced blocks and quotes muted, SHALL detect truecolor, 256-colour, and no-colour terminals, SHALL honour `NO_COLOR` and a `color=auto|always|never` setting, and SHALL keep bold, italic, underline, and reverse under the `mono` theme while emitting no colour.

#### Scenario: Truecolor terminal
- **WHEN** `COLORTERM` advertises truecolor
- **THEN** roles render as 24-bit RGB

#### Scenario: Plain terminal
- **WHEN** the terminal supports 256 colours only
- **THEN** the same roles render from a 256-colour palette that keeps the same contrast relationships

#### Scenario: No colour
- **WHEN** `NO_COLOR` is set or the setting is `never`
- **THEN** no escape sequences are emitted and the layout is unchanged

#### Scenario: Error stands out
- **WHEN** a tool exits non-zero or a request fails
- **THEN** that line renders in the error role and remains readable without colour

#### Scenario: Inline code is not dim
- **WHEN** a reply contains `` `bash` `` inside a sentence
- **THEN** that span is in the text colour on a tint of the code colour, not bold and not the muted grey

#### Scenario: Fenced code stays dim
- **WHEN** a reply contains a fenced block
- **THEN** its lines are dim and not bold

#### Scenario: Mono keeps emphasis
- **WHEN** the theme is `mono` and a reply has bold text and inline code
- **THEN** the bold text is bold, the code is reversed, and no colour sequence is emitted

#### Scenario: Mono picker
- **WHEN** a picker is open under `mono`
- **THEN** the highlighted row is reversed

### Requirement: Shell commands run from the input line

The system SHALL run any input beginning with `!` as a local shell command instead of sending it to the model, SHALL show the command and its output in the transcript, SHALL show `$ ` as the prompt and a shell status while such a draft is open, and SHALL cap that output at 4 KB with the usual spill rule.

#### Scenario: Run a command
- **WHEN** the user types `!git status` and presses Enter
- **THEN** the command runs in the session directory, its output appears in the transcript, and no request is sent to the model

#### Scenario: Failing command
- **WHEN** the command exits non-zero
- **THEN** the exit code and stderr appear in the error role and the session continues

#### Scenario: Large output
- **WHEN** the command writes 1 MB
- **THEN** the transcript shows a short head and tail plus the spill path

#### Scenario: Shell draft
- **WHEN** the composer holds `!git status`
- **THEN** the prompt reads `$ ` and the status row says the command is local

#### Scenario: Back to the model
- **WHEN** the draft no longer starts with `!`
- **THEN** the prompt returns to `> ` and the status row reports model and cost

### Requirement: Typed commands bypass confirmation but not denial

The system SHALL treat a command typed by the user as already approved, SHALL NOT prompt for it, and SHALL still refuse anything on the deny list in every mode.

#### Scenario: No prompt
- **WHEN** the user types `!npm install`
- **THEN** it runs without a confirmation prompt

#### Scenario: Denied
- **WHEN** the user types `!sudo rm -rf /`
- **THEN** it is refused with a message naming the rule

#### Scenario: Denied in yolo
- **WHEN** the mode is `yolo` and the user types `!rm -rf /`
- **THEN** it is refused with a message naming the rule

### Requirement: Typed commands are visible to the model

The system SHALL append a compact record of each typed command, its exit code, and its capped output as a `system` message at the tail of the conversation, and SHALL NOT rewrite the prefix.

#### Scenario: Follow-up question
- **WHEN** the user runs `!git status` and then asks about the output
- **THEN** the model can answer from the recorded command and output

#### Scenario: Prefix untouched
- **WHEN** a typed command is recorded
- **THEN** the bytes before the conversation tail are unchanged

### Requirement: The terminal is always restored

The system SHALL restore cursor visibility, cooked input mode, and the primary screen on normal exit, panic, SIGINT, SIGTERM, and SIGHUP, and SHALL exit within about a second of such a signal even when the terminal has stopped reading.

#### Scenario: Forced panic
- **WHEN** the process panics while the alternate screen is active
- **THEN** the shell prompt returns usable, with no leftover alternate screen or hidden cursor

#### Scenario: Clean exit
- **WHEN** the user quits the TUI
- **THEN** the terminal input mode matches the mode from before the TUI started, and a line-mode program started afterwards submits on Enter

#### Scenario: Signal during a turn
- **WHEN** the process receives SIGINT or SIGTERM while a turn runs
- **THEN** the primary screen and cooked input mode are restored before it exits

#### Scenario: Linux terminal
- **WHEN** the interface runs on Linux
- **THEN** raw mode is applied with the platform's own `termios` layout, so typed keys reach the composer and the original mode is restored on exit

#### Scenario: Terminal not reading
- **WHEN** the terminal stops reading, as a frozen SSH session does, and the process receives SIGTERM or SIGHUP
- **THEN** it exits within about a second

### Requirement: The composer grows with its text

The system SHALL draw the composer across one row per newline in the input, SHALL wrap a line wider than the screen at word boundaries onto further rows, SHALL prefix the first row with `> ` and every other row with two spaces, SHALL keep the caret visible on its row, SHALL grow to at most eight rows or half the screen, whichever is smaller, and SHALL move Up and Down by drawn row before recalling history.

#### Scenario: Two rows
- **WHEN** the input holds `line one` and `line two` on separate rows
- **THEN** both rows are visible, the second row starts with two spaces, and the status line stays the last row

#### Scenario: Caret on its row
- **WHEN** the caret sits in the middle of the second row
- **THEN** the caret block is drawn there and no other row carries it

#### Scenario: At the cap
- **WHEN** the input holds more rows than the composer may show
- **THEN** the composer shows only the last rows and keeps the caret row visible

#### Scenario: Wide row
- **WHEN** one input line is 120 characters at 54 columns
- **THEN** it is drawn across three rows broken at spaces, each row starting `> ` or two spaces, and no row is wider than 54

#### Scenario: Long word
- **WHEN** the input holds one 80-character word at 54 columns
- **THEN** the word breaks mid-word and every row fits

#### Scenario: Up inside a wrapped line
- **WHEN** the caret is on the third drawn row of one wrapped line and the user presses Up
- **THEN** the caret moves to the second drawn row and the draft is unchanged

#### Scenario: Up on the top row
- **WHEN** the caret is on the first drawn row and history holds an entry
- **THEN** Up recalls that entry

#### Scenario: After sending
- **WHEN** a multi-row prompt is sent
- **THEN** the composer returns to one empty row and the transcript shows the prompt

### Requirement: Assistant text renders as markdown

The system SHALL render assistant text as a markdown subset: headings, bold, italic, inline code, fenced code, bullet and numbered lists, blockquotes, horizontal rules, and tables, and SHALL NOT render images.

#### Scenario: Emphasis
- **WHEN** the model writes `**done** in 2 s`
- **THEN** the row shows `done` in bold and the rest unchanged

#### Scenario: Fenced code
- **WHEN** the model writes a fenced block
- **THEN** its lines are shown dim, without fence markers, and without wrapping inside the block

#### Scenario: Lists and quotes
- **WHEN** the model writes a bullet list and a quote
- **THEN** bullets render with a marker and the quote renders dim and prefixed

#### Scenario: Table
- **WHEN** the model writes a markdown table
- **THEN** it is drawn as a boxed table rather than raw pipes

### Requirement: Links are clickable where the terminal supports it

The system SHALL draw `[text](url)` as the link text wrapped in an OSC 8 hyperlink when the terminal supports them, SHALL keep the URL on the row when it does not, SHALL link bare `https://` URLs as well, and SHALL never split the sequence across wrapped rows.

#### Scenario: Link terminal
- **WHEN** the terminal advertises hyperlink support and the model writes `[docs](https://example.com/x)`
- **THEN** the row shows `docs` inside an OSC 8 sequence for that URL

#### Scenario: Plain terminal
- **WHEN** the terminal does not advertise support
- **THEN** the row shows `docs (https://example.com/x)`

#### Scenario: Wrapped link
- **WHEN** a link's text wraps onto a second row
- **THEN** each row carries its own complete OSC 8 sequence

#### Scenario: Off
- **WHEN** `links=never`
- **THEN** no OSC 8 sequence is emitted and links render as text with the URL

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

### Requirement: Verbosity controls tool detail

The system SHALL keep a per-session verbosity of `low`, `medium`, or `high`, starting from the config's `verbosity` and defaulting to `medium`, SHALL change it with `/verbosity <level>` without writing the config, SHALL show one line per step at `low`, add a short result at `medium`, and add each call's arguments and capped output at `high` in both front-ends, and SHALL apply the level to later calls.

#### Scenario: Default
- **WHEN** a session starts and the config sets no verbosity
- **THEN** tool calls render as one summary line each, followed by a short result such as `→ 200 json · 12 KB`

#### Scenario: High
- **WHEN** the user runs `/verbosity high` and the next tool call runs
- **THEN** that call shows its arguments and capped output in the transcript

#### Scenario: Back to low
- **WHEN** the user runs `/verbosity low`
- **THEN** later calls return to one summary line without a result and earlier rows stay as they were drawn

#### Scenario: Fetch label
- **WHEN** the model fetches a URL with a long query string
- **THEN** the row names the host and path without the query

#### Scenario: Line mode
- **WHEN** the user runs `/verbosity high` in line mode
- **THEN** each following call prints its arguments and capped output as plain text

#### Scenario: No argument
- **WHEN** the user runs `/verbosity` with no level in the chat interface
- **THEN** the picker lists `low`, `medium`, and `high` with the current level highlighted and choosing one applies it

#### Scenario: Line mode no argument
- **WHEN** the user runs `/verbosity` with no level in line mode
- **THEN** the transcript reports the current level and no picker opens

#### Scenario: Unknown level
- **WHEN** the user runs `/verbosity loud`
- **THEN** the transcript refuses the value and names `low`, `medium`, and `high`

### Requirement: Line mode uses the role palette

The system SHALL paint the prompt, tool rows, errors, and information lines with the active theme when stdout is a terminal and colour is enabled, SHALL emit no escape sequences when stdout is not a terminal or colour is off, and SHALL keep the same text and layout in both cases.

#### Scenario: Colour terminal
- **WHEN** line mode runs in a colour terminal
- **THEN** tool rows, errors, and info lines use their theme colours

#### Scenario: Piped
- **WHEN** stdout is a pipe
- **THEN** the output contains no escape byte and the same words

#### Scenario: Colour off
- **WHEN** `NO_COLOR` is set or `color=never`
- **THEN** the text stays plain even in a terminal

### Requirement: Line-mode tool rows are aligned

The system SHALL print a tool start row, then a finish row carrying the same mark as the chat, `✓`, `!`, or `✗`, and the elapsed time, SHALL put a failure preview on its own indented line, SHALL cap the preview at two lines or 240 characters with a marker when cut, and SHALL separate tool blocks from surrounding text with one blank line.

#### Scenario: Success
- **WHEN** a command finishes successfully
- **THEN** the start row stays and a green `✓` row follows

#### Scenario: Failure
- **WHEN** a command exits non-zero
- **THEN** an accent `!` row follows and the preview starts on its own indented line

#### Scenario: Refusal
- **WHEN** a write is refused
- **THEN** a red `✗` row follows with the reason

#### Scenario: Large preview
- **WHEN** the result has twenty lines
- **THEN** two lines are shown with a note that more was cut

#### Scenario: Spacing
- **WHEN** a tool block follows an answer
- **THEN** exactly one blank line separates them

### Requirement: Themes are selectable

The system SHALL provide `default`, `default-light`, `solarized-dark`, `solarized-light`, `gruvbox-dark`, `gruvbox-light`, `catppuccin-mocha`, `catppuccin-latte`, `tokyo-night`, `nord`, and `mono`, SHALL apply the active theme to both front-ends, SHALL switch with `/theme <name>`, SHALL reject an unknown name and list the valid ones, and SHALL save a switch and load it at startup. `mono` SHALL force colour off.

#### Scenario: List
- **WHEN** the user runs `/theme`
- **THEN** the eleven names appear with the active one marked

#### Scenario: Switch
- **WHEN** the user runs `/theme gruvbox-dark`
- **THEN** the next frame and the next line-mode rows use that palette

#### Scenario: Mono
- **WHEN** the user runs `/theme mono`
- **THEN** no colour is emitted even in a colour terminal

#### Scenario: Unknown
- **WHEN** the user runs `/theme neon`
- **THEN** the transcript refuses it and lists the valid names

#### Scenario: Persistence
- **WHEN** the user switches to `solarized-light` and restarts
- **THEN** the session starts in `solarized-light`

#### Scenario: Bad saved value
- **WHEN** the state file names a theme that does not exist
- **THEN** the session starts in `default` or `default-light` by the background guess

### Requirement: File changes show a diff

After a successful `edit` or `write`, the system SHALL draw the changed lines under the tool row, SHALL mark removed lines in the delete colour and added lines in the add colour, SHALL show at most 12 lines by default with a count of the rest, SHALL show the complete diff when the row is expanded with Ctrl+E, and SHALL keep the diff out of the tool result sent to the model.

#### Scenario: Edit diff
- **WHEN** an edit replaces two lines with three
- **THEN** the row shows the two removed lines in red and the three added lines in green

#### Scenario: New file
- **WHEN** `write` creates a file with 20 lines
- **THEN** the preview shows the first 12 as additions and says 8 more follow

#### Scenario: Overwrite
- **WHEN** `write` replaces an existing file
- **THEN** the diff shows the written content as added lines

#### Scenario: Expand
- **WHEN** the user presses Ctrl+E after an edit
- **THEN** the full diff appears, not only the 12-line preview

#### Scenario: No colour
- **WHEN** colour is off
- **THEN** removed lines begin with `-` and added lines with `+`, and the layout is unchanged

#### Scenario: Model result unchanged
- **WHEN** an edit succeeds
- **THEN** the tool result the model receives is still the short `edited <path>` sentence

#### Scenario: Failure
- **WHEN** an edit is refused because a match failed
- **THEN** no diff is drawn and the existing error preview is shown

### Requirement: A shell can be opened from the prompt

The system SHALL suspend the full-screen interface, restore cooked input, and run `$SHELL` in the session directory for `/shell`, SHALL restore the interface and redraw when it exits, SHALL NOT read keys or draw frames while the shell holds the terminal, and SHALL run `$SHELL` directly in line mode.

#### Scenario: Chat shell
- **WHEN** the user runs `/shell` in chat
- **THEN** the normal shell prompt appears and returning to it redraws the chat

#### Scenario: Line mode shell
- **WHEN** the user runs `/shell` in line mode
- **THEN** the shell runs and returns to the prompt

#### Scenario: No shell variable
- **WHEN** `$SHELL` is unset
- **THEN** `/bin/sh` is used

#### Scenario: Session directory
- **WHEN** the user has run `/cd src` and then runs `/shell`
- **THEN** the shell starts in `src`, and exiting it returns to the chat with `shell closed`

#### Scenario: The user's own shell survives
- **WHEN** imp runs from an interactive shell and the user opens `/shell`, types a command, and exits
- **THEN** the command's output shows, imp redraws in full and takes keys, and quitting imp returns to the user's shell

#### Scenario: Keys go to the shell
- **WHEN** the user types twenty commands quickly in `/shell`
- **THEN** all twenty run in the shell and none reaches imp

#### Scenario: No frames over the shell
- **WHEN** `/shell` is open for several seconds
- **THEN** imp draws nothing on the shell's screen

### Requirement: The session model can be chosen

The system SHALL set the session model for `/model <name>`, SHALL open a picker for bare `/model` listing the provider's models, the current model, the provider default, and recents, SHALL fetch that list from the provider and fall back to a built-in catalog when the request fails, SHALL record a chosen model in recents, and SHALL NOT rewrite the config file.

#### Scenario: Direct
- **WHEN** the user runs `/model deepseek-v4-pro`
- **THEN** the next request uses that model

#### Scenario: Picker
- **WHEN** the user runs `/model` with no argument
- **THEN** the picker lists the provider's models, the current model, the default, and recents

#### Scenario: Live list
- **WHEN** the provider reports four models and `/model` opens
- **THEN** all four appear, not only the current model

#### Scenario: Fetch fails
- **WHEN** the models endpoint is unreachable or rejects the key
- **THEN** the picker keeps the catalog entries and the current model

#### Scenario: Filter
- **WHEN** the user types `flash` in the model picker
- **THEN** only names containing `flash` remain, from either source

#### Scenario: Recents
- **WHEN** a model is chosen
- **THEN** it appears at the front of the next picker

### Requirement: Provider profiles can be managed

The system SHALL list built-in and custom providers for bare `/provider`, SHALL support `add`, `edit`, `delete`, and `use`, SHALL store custom profiles in a managed section of the config file while preserving every other line, SHALL require a base URL, model, and dialect for a profile, and SHALL refuse a delete that leaves the active provider missing.

#### Scenario: Add
- **WHEN** the user runs `/provider add work` and supplies base URL, model, and dialect
- **THEN** the config gains a `provider.work.*` block and `work` lists next time

#### Scenario: Edit
- **WHEN** the user edits `work`
- **THEN** only its managed lines change and comments survive

#### Scenario: Delete
- **WHEN** the user deletes a profile that is not active
- **THEN** its lines are removed

#### Scenario: Delete active
- **WHEN** the user deletes the active profile
- **THEN** the command refuses and asks them to switch first

#### Scenario: Use
- **WHEN** the user runs `/provider use work`
- **THEN** the active provider becomes `work` for the session

### Requirement: The status line has no spinner

The system SHALL start the status line with the model name and SHALL NOT draw a
spinner, animation frame, or activity glyph there, whether the turn is idle,
streaming text, or running a tool.

#### Scenario: Idle
- **WHEN** no turn is running
- **THEN** the status line begins with the model name

#### Scenario: Streaming text
- **WHEN** the model is streaming an answer
- **THEN** the status line is unchanged apart from its token and cost figures

#### Scenario: Tool running
- **WHEN** a tool row is animating
- **THEN** the status line shows no matching glyph

#### Scenario: After the turn
- **WHEN** the turn ends
- **THEN** the status line keeps the same leading model name

### Requirement: Autocomplete rows show a description

The system SHALL render every command row as two columns, SHALL put the command name in the left column and its one-line description in the right column, SHALL align the right column across rows, SHALL never truncate the command name, SHALL clip a description that does not fit, SHALL apply the selection highlight across both columns, and SHALL match the filter against the command name only.

#### Scenario: Two columns
- **WHEN** the user types `/`
- **THEN** `/compact` sits on the left and `compact the conversation now` on the right

#### Scenario: Alignment
- **WHEN** rows of different name lengths are listed
- **THEN** every description starts at the same column

#### Scenario: Narrow terminal
- **WHEN** the box is too narrow for a description
- **THEN** the description is cut and the command name stays whole

#### Scenario: Filter
- **WHEN** the user types `/co`
- **THEN** matching uses the command name, not words in its description

### Requirement: Tool rows share one indent and wrap their content

The system SHALL start every tool row with its mark in column one, SHALL place the summary after one space, SHALL indent wrapped continuations, failure previews, questions, and options by two columns, SHALL keep long summaries whole and wrap them to the terminal width, and SHALL NOT truncate a summary or preview to one line for width.

#### Scenario: Success and failure align
- **WHEN** a successful row and a failed row sit next to each other
- **THEN** both marks are in column one and both summaries start in column three

#### Scenario: Long command
- **WHEN** a bash command is 300 characters wide
- **THEN** it wraps across rows at the two-column indent, and the duration stays at the end of the summary

#### Scenario: Failure preview
- **WHEN** a command times out and its reason is longer than the terminal
- **THEN** the reason wraps at the two-column indent instead of being clipped

#### Scenario: Ask question
- **WHEN** an ask row carries a question and options wider than the terminal
- **THEN** the question and each option wrap beneath the action at the two-column indent

#### Scenario: No width ellipsis
- **WHEN** a row is wider than the terminal
- **THEN** it wraps, and the only ellipsis allowed marks content the model itself shortened

### Requirement: Yolo applies when the command runs

The system SHALL apply `/mode <name>` to the shared mode before its worker command is handled, SHALL honour the new mode for the rest of the running turn, SHALL keep it for the session only without saving it, SHALL name the new mode in the transcript, SHALL report an unknown name as an error listing `normal`, `strict`, and `yolo`, and SHALL keep the deny list and sudo gate in force.

#### Scenario: Enabled mid-turn
- **WHEN** a confirmation would appear and the user has just run `/mode yolo`
- **THEN** the call runs without a prompt

#### Scenario: Disabled
- **WHEN** the user runs `/mode normal`
- **THEN** later calls ask as before

#### Scenario: No double toggle
- **WHEN** `/mode` commands are queued while a turn runs
- **THEN** each carries its target mode and the last one wins

#### Scenario: Hard stops
- **WHEN** the mode is yolo and a command is on the deny list
- **THEN** it is still refused

#### Scenario: Strict mid-session
- **WHEN** the user runs `/mode strict`
- **THEN** every later command asks, and the config file is unchanged

#### Scenario: Unknown mode
- **WHEN** the user runs `/mode wild`
- **THEN** an error lists `normal`, `strict`, and `yolo` and the mode is unchanged

### Requirement: The status line shows the session directory

The system SHALL draw the session directory at the right end of the status line, SHALL shorten the home directory to `~`, SHALL keep two spaces before it, SHALL shorten a path that does not fit in this order and use the first form that fits: the last two folders whole with earlier parents cut to one character, then the last folder whole with earlier parents as one `…`, then the last folder cut from the front, and SHALL omit it rather than cut the model name or figures.

#### Scenario: Wide terminal
- **WHEN** the terminal is 100 columns and the root is the home directory's `Projects/imp`
- **THEN** the status line ends with `~/Projects/imp` in the last column

#### Scenario: Narrow terminal
- **WHEN** the root is `~/Projects/imp/src/providers` and 6 columns are left after the figures and two spaces
- **THEN** the directory is absent and the model name is whole

#### Scenario: Abbreviated parents
- **WHEN** the root is `~/Projects/imp/src/providers` and 20 columns are left for it
- **THEN** the status line ends with `~/P/i/src/providers`, keeping two folders whole

#### Scenario: Last folder only
- **WHEN** the same root has 12 columns left
- **THEN** the status line ends with `…/providers`

#### Scenario: Dot folder
- **WHEN** the root is `~/.config/imp/agents` and the parents must be cut
- **THEN** `.config` shows as `.c`

### Requirement: Tool durations are right-aligned

The system SHALL draw a finished tool row's duration in the thinking role, right-aligned on the row's last line with at least two spaces before it, SHALL write durations under one second as whole milliseconds with `ms` and longer ones in seconds with one decimal and `s`, and SHALL move the duration to its own indented row rather than cut it when the line has no room.

#### Scenario: Fast call
- **WHEN** a call takes 5 ms
- **THEN** its row ends with `5ms` in the last column

#### Scenario: Slow call
- **WHEN** a call takes 1400 ms
- **THEN** its row ends with `1.4s`

#### Scenario: Full row
- **WHEN** the summary's last line leaves fewer than two spaces before the duration
- **THEN** the duration is drawn right-aligned on the next row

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

### Requirement: Value commands share one form

The system SHALL treat `/agent`, `/model`, `/theme`, `/verbosity`, `/provider`, and `/sessions` as value commands: bare, the chat SHALL open the picker on the current entry and line mode SHALL print aligned rows with `current` beside the active one, except `/sessions`, which lists newest first; a typed value SHALL apply directly in both front-ends, except `/provider` subcommands, which run only in the chat; and `/sessions <id>` SHALL resume that session.

#### Scenario: Line-mode values
- **WHEN** the user runs `/theme` in line mode
- **THEN** each theme prints on its own row and the active one has `current` beside it

#### Scenario: Resume by id
- **WHEN** the user runs `/sessions 51280befc`
- **THEN** that session is resumed as if picked

### Requirement: Tab completes slash commands

The system SHALL complete the highlighted command on Tab in the command picker, SHALL then open its picker when it is a value command, SHALL leave `/{name} ` in the composer when it takes free text, and SHALL leave `/{name}` unrun when it takes no argument.

#### Scenario: Tab opens values
- **WHEN** the user types `/the` and presses Tab
- **THEN** the composer holds `/theme ` and the theme picker is open with the current theme highlighted

#### Scenario: Tab on free text
- **WHEN** the user types `/ren` and presses Tab
- **THEN** the composer holds `/rename ` and no picker is open

#### Scenario: Tab on a bare command
- **WHEN** the user types `/comp` and presses Tab
- **THEN** the composer holds `/compact` and nothing runs until Enter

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

### Requirement: The chat column is spaced

The system SHALL separate the transcript from the input area with one dim horizontal rule when the terminal has at least 8 rows, SHALL leave one blank row before every user entry except the first, and SHALL show one dim welcome row naming the app and the `/` hint while the transcript is empty, leaving the directory to the status line.

#### Scenario: Rule and gap
- **WHEN** a 24-row screen holds two user entries
- **THEN** a rule sits directly above the input row and one blank row sits above the second entry

#### Scenario: Welcome row
- **WHEN** the transcript is empty
- **THEN** the row above the rule reads `imp · / for commands`

### Requirement: Help shares one description column

The system SHALL align every description in one help output to one column two spaces after the longest left entry in any section, capped at 26 columns, SHALL start the description on the next row at that column when an entry is longer than the cap, SHALL wrap a long description under the same column, and SHALL keep every row inside the requested width.

#### Scenario: One column
- **WHEN** the user runs `imp --help` at 60 columns
- **THEN** every description starts in the same column and no row is wider than 60

### Requirement: Yolo shows in colour

The system SHALL paint the composer prompt glyph and the rule above the composer in the error colour while the live mode is `yolo`, SHALL paint the line-mode prompt the same way, SHALL name the mode in the status line, and SHALL emit no colour when colour is off.

#### Scenario: Yolo on
- **WHEN** the user runs `/mode yolo` in a colour terminal
- **THEN** the next frame paints `> ` and the rule in the error colour

#### Scenario: Back to normal
- **WHEN** the user runs `/mode normal`
- **THEN** the glyph and rule return to their usual colours

#### Scenario: No colour
- **WHEN** colour is off and the mode is `yolo`
- **THEN** the frame differs from the `normal` frame only by `yolo` in the status line

### Requirement: Eleven roles cover the screen

The system SHALL give every theme eleven roles, `text`, `user`, `muted`, `border`, `accent`, `tool`, `success`, `error`, `code`, `link`, and `select`, SHALL paint rules in `border`, `✓` marks and added lines in `success`, `✗` marks and removed lines in `error`, links in `link`, and the highlighted picker row on the `select` background.

#### Scenario: Picker highlight
- **WHEN** a picker is open in a colour terminal
- **THEN** the highlighted row has the `select` background across its width

#### Scenario: Marks
- **WHEN** a tool call succeeds
- **THEN** its `✓` is bold in the success colour and the summary is in the tool colour

### Requirement: The default follows the terminal background

The system SHALL, when no theme is saved, choose `default-light` for a light terminal background and `default` otherwise, SHALL read `COLORFGBG` first, SHALL then ask the chat's terminal with OSC 11 and wait at most 100 ms, and SHALL treat no answer as dark.
The system SHALL keep every key typed while it waits for the answer and handle it as typed after start.

#### Scenario: Light terminal
- **WHEN** no theme is saved and the terminal reports a white background
- **THEN** the session starts in `default-light`

#### Scenario: Silent terminal
- **WHEN** no theme is saved and the terminal does not answer within 100 ms
- **THEN** the session starts in `default` without delay beyond that limit

#### Scenario: Saved choice wins
- **WHEN** a theme is saved
- **THEN** no query is sent and the saved theme is used

#### Scenario: A key typed during the wait
- **WHEN** no theme is saved and the user presses Ctrl+D before the terminal answers
- **THEN** the answer still sets the theme and Ctrl+D quits as it would after start

### Requirement: The theme picker previews

The system SHALL repaint the screen in the highlighted theme while the theme picker is open without saving it, SHALL apply and save the highlighted theme on Enter, and SHALL restore the theme active when the picker opened on Esc, Ctrl+C, or any other close.

#### Scenario: Move
- **WHEN** the user opens `/theme` and presses Down
- **THEN** the screen repaints in the next theme and the saved theme is unchanged

#### Scenario: Cancel
- **WHEN** the user then presses Esc
- **THEN** the screen returns to the theme active before the picker opened

#### Scenario: Choose
- **WHEN** the user presses Enter on `nord`
- **THEN** `nord` stays active after the picker closes and is saved

### Requirement: A root change is reported once

The system SHALL report a successful session root change with one line that names the new root, with the home directory as `~`, and the prompt cache reset, and SHALL NOT repeat it.

#### Scenario: Choose a folder
- **WHEN** the user chooses `~/Projects/imp` in the `/cd` browser
- **THEN** the transcript gains exactly one line, `cwd: ~/Projects/imp (prompt cache reset)`

#### Scenario: Typed path
- **WHEN** the user runs `/cd ~/Projects/imp`
- **THEN** the same single line appears

### Requirement: The mouse wheel scrolls the transcript

The system SHALL, when `mouse` is on, ask the terminal for SGR mouse reports while the chat is open, SHALL scroll the transcript three rows per wheel step, SHALL resume following when scrolled to the end, SHALL move a picker's highlight one row per step, SHALL hand clicks to the click requirements, and SHALL stop mouse reports on exit, on a crash, and while a shell or attached command has the terminal.

#### Scenario: Scroll up
- **WHEN** the transcript is longer than the screen and the user scrolls the wheel up
- **THEN** the view moves up three rows within imp and the terminal's own scrollback is not shown

#### Scenario: Back to the end
- **WHEN** the user scrolls down past the newest row
- **THEN** the view follows new output again

#### Scenario: Picker
- **WHEN** a picker is open and the user scrolls down
- **THEN** the highlight moves down one row

#### Scenario: Exit
- **WHEN** the chat closes or crashes
- **THEN** mouse reporting is off and the terminal handles the mouse again

### Requirement: Mouse capture can be turned off

The system SHALL read a `mouse=on|off` setting, defaulting to `on`, and SHALL send no mouse-reporting request when it is `off`.

#### Scenario: Off
- **WHEN** the config sets `mouse=off`
- **THEN** the chat sends no mouse-reporting request and the wheel behaves as the terminal decides

### Requirement: Tables are drawn to fit

The system SHALL draw a markdown table with box lines in the border colour and bold header cells, SHALL align columns as the separator row says, SHALL render inline markdown inside cells, SHALL shrink the widest columns and wrap their cells when the table is wider than the screen, and SHALL show each row as `header: value` lines when the columns cannot fit.

#### Scenario: Fits
- **WHEN** a three-column table fits the screen
- **THEN** it has a top line, a line under the header, and a bottom line, and every row is one line

#### Scenario: Too wide
- **WHEN** a table's natural width exceeds the screen
- **THEN** its widest column wraps inside its cell and no row is wider than the screen

#### Scenario: Far too wide
- **WHEN** even three-character columns cannot fit
- **THEN** each row becomes lines of `header: value`

#### Scenario: Piped
- **WHEN** line mode prints a reply with a table
- **THEN** the table stays as markdown text

### Requirement: Shown text cannot drive the terminal

The system SHALL remove control characters and escape sequences, other than newlines and tabs, from model and tool text before showing it in either front-end, SHALL show tabs as spaces in the chat, and SHALL keep its own escape sequences for colour, links, and layout.

#### Scenario: Clipboard escape
- **WHEN** a reply contains an OSC 52 clipboard sequence
- **THEN** nothing reaches the terminal but the surrounding text

#### Scenario: Colour codes in tool output
- **WHEN** a command prints ANSI colour codes
- **THEN** its preview shows the plain text without the codes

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

### Requirement: Redraws reuse rendered rows

The system SHALL keep each transcript entry's rendered rows between frames, SHALL render an entry again only when its text, its role, the terminal width, the markdown setting, or the blank row before it changes, and SHALL draw the same screen as a full render.

#### Scenario: Streaming
- **WHEN** a reply streams at the end of a long transcript
- **THEN** only the streaming entry is rendered again on each frame

#### Scenario: Resize
- **WHEN** the terminal width changes
- **THEN** every entry is rendered again at the new width

#### Scenario: Same screen
- **WHEN** a frame is drawn from cached rows
- **THEN** it matches a frame drawn with an empty cache

### Requirement: The idle loop sleeps

The system SHALL wait at most 50 ms between loop passes while a turn streams, a spinner turns, or within two seconds of a key or event, at most one second while a prompt waits, and at most five seconds otherwise, and SHALL wake at once on a key or a terminal resize.

#### Scenario: Idle
- **WHEN** nothing streams, nothing waits, and no key has arrived for two seconds
- **THEN** the loop waits up to five seconds

#### Scenario: Streaming
- **WHEN** a turn streams in any live session
- **THEN** the loop waits at most 50 ms

#### Scenario: Prompt
- **WHEN** an approval waits in view
- **THEN** the loop waits at most one second, so the prompt still expires on time

#### Scenario: Resize
- **WHEN** the terminal is resized while idle
- **THEN** the screen redraws at once

### Requirement: Shown output keeps its colour

The system SHALL keep colour and text-style sequences in output shown to the user, SHALL drop every other escape sequence and control byte, SHALL cut each row to the screen width by its visible characters with its sequences whole and a reset at the end, SHALL show typed `!` command output this way, and SHALL show plain text when colour is off.

#### Scenario: A picture
- **WHEN** the user runs `!chafa --format symbols photo.jpg`
- **THEN** the picture appears in the transcript in colour

#### Scenario: Escapes that move
- **WHEN** output holds a cursor move, a screen clear, or a title change
- **THEN** none of them reaches the terminal

#### Scenario: Colour off
- **WHEN** the config sets `color=never`
- **THEN** the same output appears without colour

### Requirement: Fenced blocks render through a configured command

The system SHALL render a closed fenced block whose language has a `render.<lang>` command by running that command with the block's text on stdin and `COLUMNS` set to the width, SHALL show its output in place of the block, SHALL show the block as code when the command fails or runs past two seconds, SHALL run each command at most once per width and text, and SHALL keep the block's source in the conversation.

#### Scenario: Mermaid
- **WHEN** the config holds `render.mermaid = mmd` and a reply holds a closed ```` ```mermaid ```` block
- **THEN** the diagram appears in place of the block

#### Scenario: Failure
- **WHEN** the command exits non-zero
- **THEN** the block appears as code

#### Scenario: Streaming
- **WHEN** the block's closing fence has not arrived yet
- **THEN** the block appears as code and the command has not run

#### Scenario: Redraw
- **WHEN** the screen redraws with the same width
- **THEN** the command does not run again

### Requirement: Suggestions are accepted with one key

The system SHALL draw a suggestion greyed out in an empty input with no key hint after it, SHALL show `→ accept` in the rule while one is shown, SHALL fill the input with it on Right or Enter, SHALL drop it as soon as the user types, sends, or a turn starts, and SHALL NOT send it on Enter alone.

#### Scenario: Accept
- **WHEN** the input is empty, `run the tests` is suggested, and the user presses Right then Enter
- **THEN** `run the tests` is sent

#### Scenario: Enter fills
- **WHEN** `run the tests` is suggested and the user presses Enter once
- **THEN** the input holds `run the tests` and nothing is sent

#### Scenario: Typed over
- **WHEN** a suggestion is shown and the user types `n`
- **THEN** the input holds `n` and the suggestion is gone

#### Scenario: Late arrival
- **WHEN** a suggestion arrives after the user has started typing
- **THEN** it is not shown

#### Scenario: No hint
- **WHEN** `run the tests` is suggested
- **THEN** the input row shows `run the tests` and no `Tab` after it

#### Scenario: Rule hint
- **WHEN** a suggestion is shown and no turn runs
- **THEN** the rule reads `→ accept`

### Requirement: The active step is always visible

The system SHALL, while a task runs, end the transcript with one activity row: the running tool with its elapsed seconds, or `thinking` with elapsed seconds when no tool runs and nothing has streamed since the last step, and SHALL show a step waiting on the user with the accent bar, `waiting for you`, and no spinner.

#### Scenario: Thinking
- **WHEN** a message was sent two seconds ago and no token has arrived
- **THEN** the last transcript row reads `thinking · 2s`

#### Scenario: Waiting
- **WHEN** a command confirmation is open
- **THEN** its tool row starts with `▌`, ends with `waiting for you`, and shows no spinner frame

### Requirement: Approvals show the whole command

The system SHALL, while a labelled command waits for approval, draw the full command above the approval row, wrapped at the screen width and capped at a third of the screen.

#### Scenario: Narrow screen
- **WHEN** a 300-character command labelled `Run test suite` asks at 65 columns
- **THEN** every part of the command up to the cap is on screen and no row is wider than 65 columns

### Requirement: A task reports its time, steps, tokens, and cost

The system SHALL count usage from every request, SHALL show the elapsed time, steps, and output tokens on the right of the status line while a task runs, and SHALL, at verbosity medium or high, follow each finished task with one dim line giving time, steps, input tokens with their cached share, output tokens, and cost when known, which is never sent to the model.

#### Scenario: Multi-step cost
- **WHEN** a turn makes three requests
- **THEN** the cost counts all three

#### Scenario: Finish line
- **WHEN** a task of five steps ends at verbosity medium
- **THEN** a dim line such as `42s · 5 steps · 18K in (92% cached) · 1.4K out · $0.004` follows the reply

#### Scenario: Low
- **WHEN** verbosity is low
- **THEN** no finish line is drawn

#### Scenario: Line mode
- **WHEN** a task ends in line mode
- **THEN** the same line is printed to stderr

### Requirement: Goals are set with /goal

The system SHALL set a goal and start its first round on `/goal <text>`, SHALL show the goal and its round on `/goal`, SHALL clear it on `/goal off` or Esc or a sent message, and SHALL show `goal n/N` in the status line while one runs.

#### Scenario: Start
- **WHEN** the user types `/goal all tests pass`
- **THEN** a turn starts on it and the status line shows `goal 1/5`

#### Scenario: Esc
- **WHEN** the user presses Esc during a goal round
- **THEN** the round is cancelled and no further round starts

### Requirement: Tool rows name paths from the session directory

The system SHALL show a path under the session directory in a tool row relative to that directory, and a path under the scratch folder as `$IMP_TMP`, both live and when a session is replayed.

#### Scenario: A read inside the project

- **WHEN** the agent reads `/home/m/shop/src/cart.py` in a session rooted at `/home/m/shop`
- **THEN** the tool row reads `read src/cart.py`

#### Scenario: A download into scratch

- **WHEN** a labelled call writes into the scratch folder
- **THEN** the tool row names it under `$IMP_TMP`

### Requirement: Help fits narrow screens

The system SHALL put `(default: X)` on its own row, SHALL indent long-only flags past the short-flag column, SHALL put each example's description above its command, SHALL move descriptions under their cells when fewer than 24 columns remain, and SHALL colour `--help` only on a terminal without `NO_COLOR`.

#### Scenario: Long-only flag indent
- **WHEN** `imp --help` lists `-c, --continue` and `--rename`
- **THEN** `--rename` starts in the same column as `--continue`

#### Scenario: Descriptions under cells
- **WHEN** the width is 40 columns
- **THEN** `-l, --list` is on its own row and `list sessions and exit` is on the next, indented six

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

### Requirement: Always takes two clicks

The system SHALL treat a first click on `[a] always` as a request to confirm, marking that chip, and SHALL apply `always` only on a second click on the same chip; any other click or key clears the mark.

#### Scenario: One click
- **WHEN** the user clicks `[a] always` once
- **THEN** the chip is marked and the command has not run

#### Scenario: Two clicks
- **WHEN** the user clicks `[a] always` twice
- **THEN** the command runs and is allowed from then on

#### Scenario: Key still works
- **WHEN** the user presses `a`
- **THEN** `always` applies at once, as before

### Requirement: Replies and code blocks carry a copy label

The system SHALL, when `mouse` is on, draw a dim `⧉` at the right edge of the first row of each assistant reply and each fenced code block, and SHALL copy that reply's markdown source or that block's code when it is clicked.

#### Scenario: Copy a code block
- **WHEN** the user clicks the `⧉` beside a fenced block
- **THEN** the block's code, without its fences, is copied

#### Scenario: Copy a reply
- **WHEN** the user clicks the `⧉` on a reply's first row
- **THEN** the reply's markdown source is copied

#### Scenario: Fits the screen
- **WHEN** a label is drawn at 40 columns
- **THEN** no row is wider than 40 columns

#### Scenario: Mouse off
- **WHEN** `mouse=off`
- **THEN** no label is drawn

### Requirement: Text can be copied with /copy

The system SHALL copy the last assistant reply for `/copy` and the last fenced code block for `/copy code`, SHALL report what was copied, and SHALL report when there is nothing to copy.

#### Scenario: Last reply
- **WHEN** the user runs `/copy` after a 120-character reply
- **THEN** that reply is copied and a toast reads `copied 120 characters`

#### Scenario: Last code block
- **WHEN** the user runs `/copy code`
- **THEN** the code of the newest fenced block is copied

#### Scenario: Nothing yet
- **WHEN** the user runs `/copy` before any reply
- **THEN** an info row reads `nothing to copy` and nothing is sent to the model

### Requirement: A copy reaches imp and the terminal clipboard

The system SHALL keep the latest copied text in a buffer for the chat, SHALL paste it into the composer on Ctrl+V, and SHALL also send it to the terminal clipboard as an OSC 52 sequence.

#### Scenario: Paste
- **WHEN** the user copies a block and presses Ctrl+V
- **THEN** the block's text is inserted at the caret, newlines kept

#### Scenario: Terminal clipboard
- **WHEN** a copy is made over SSH from a terminal that accepts OSC 52
- **THEN** the text is on that machine's clipboard

#### Scenario: Empty buffer
- **WHEN** nothing has been copied and the user presses Ctrl+V
- **THEN** the composer is unchanged

### Requirement: The mouse can be released for terminal selection

The system SHALL, on Ctrl+G with `mouse` on, stop mouse reports and show `mouse released · any key to take it back` in the status line, and SHALL resume mouse reports on the next key, which is then handled as usual.

#### Scenario: Release
- **WHEN** the user presses Ctrl+G
- **THEN** mouse reporting is off and the status line says so

#### Scenario: Take it back
- **WHEN** the mouse is released and the user types `h`
- **THEN** mouse reporting resumes and `h` reaches the composer

#### Scenario: Mouse off
- **WHEN** `mouse=off` and the user presses Ctrl+G
- **THEN** nothing changes

### Requirement: The draft edits by word and by row

The system SHALL move the caret by word on Option+←/→ and Alt+B/F, SHALL delete the word before the caret on Option+Backspace and Ctrl+W and the word after it on Option+Delete and Alt+D, SHALL extend the selection by word on Shift+Option+←/→, SHALL go to the start of the caret's row on Ctrl+A, SHALL delete to the start of the row on Ctrl+U and to its end on Ctrl+K, and SHALL list these keys on the keys card.

#### Scenario: Delete a word
- **WHEN** the draft is `run the tests` with the caret at the end and the user presses Option+Backspace
- **THEN** the draft is `run the `

#### Scenario: Replace a word
- **WHEN** the caret is after `npm` and the user presses Shift+Option+← and types `pnpm`
- **THEN** `npm` is replaced by `pnpm`

#### Scenario: Line keys
- **WHEN** the draft's second row is `second` with the caret after `sec` and the user presses Ctrl+K
- **THEN** that row is `sec` and the first row is unchanged

#### Scenario: Esc alone
- **WHEN** the user presses Esc and nothing follows
- **THEN** it acts as Esc, not as Alt

### Requirement: The session's changes can be shown

The system SHALL show, for `/diff`, each file imp's `edit` and `write` tools changed in the session with its added and removed line counts, followed by its net diff against the version before imp first touched it, SHALL style each diff with the syntax rules of `diff-style` by its file's extension, SHALL note that shell commands' changes are not tracked, SHALL run `git diff` with the given arguments in the session directory for `/diff git [args]`, and SHALL send neither to the model.

#### Scenario: Two edits, one change
- **WHEN** imp edited `calc.py` twice in the session and the user runs `/diff`
- **THEN** one summary row names `calc.py` with its counts, and one diff shows the combined change

#### Scenario: New file
- **WHEN** imp wrote `notes.md`, which did not exist before
- **THEN** its diff shows every line as added

#### Scenario: Nothing changed
- **WHEN** imp has changed no file this session
- **THEN** `/diff` says so and suggests `/diff git`

#### Scenario: Git
- **WHEN** the user runs `/diff git --staged` in a repository
- **THEN** the staged changes show as diff rows and the model receives nothing

#### Scenario: Syntax
- **WHEN** `/diff` or `/diff git` shows a change to `main.rs`
- **THEN** its rows carry Rust syntax styling, and a change to `notes.txt` in the same output carries none

### Requirement: Diff bands reach the screen edge

The system SHALL, with colour on, tint each added and removed diff row from its sign to the last column, leaving the indent before the sign on the terminal background.

#### Scenario: Full band
- **WHEN** a 10-character added line is drawn at 54 columns
- **THEN** the tint covers every column from the `+` to column 54

#### Scenario: No colour
- **WHEN** colour is off
- **THEN** the row is not padded and keeps its `+` or `-`

### Requirement: Changed words stand out

The system SHALL pair each run of removed lines with the run of added lines that follows it, line by line, SHALL draw the words that differ within a pair with a tint twice as strong and bold, SHALL keep text on that stronger tint at a contrast of at least 4.5:1, and SHALL leave unpaired lines with the plain tint.

#### Scenario: One word
- **WHEN** an edit changes `let count = 3;` to `let count = 4;`
- **THEN** only `3` and `4` carry the stronger tint and bold

#### Scenario: Unpaired
- **WHEN** an edit adds two lines and removes none
- **THEN** both added lines have the plain tint with no word emphasis

### Requirement: Diff code is syntax-styled

The system SHALL style diff rows by the file's extension for Rust, shell, Python, JavaScript, TypeScript, TOML, and YAML, drawing keywords bold, strings in the success colour, numbers in the accent colour, and comments in the muted colour and italic, SHALL leave other extensions unstyled, and SHALL keep changed-word emphasis over these styles.

#### Scenario: Rust
- **WHEN** an edit to `main.rs` adds `let x = "hi"; // note`
- **THEN** `let` is bold, `"hi"` is in the success colour, and `// note` is italic, in the muted colour where that reaches 4.5:1 on the tint

#### Scenario: Unknown extension
- **WHEN** an edit to `notes.txt` adds a line
- **THEN** it has the tint and no syntax styling

#### Scenario: Multi-line string
- **WHEN** a Python docstring spans three added lines
- **THEN** only its first line is styled as a string

### Requirement: Syntax colours keep their contrast

The system SHALL use a syntax colour on a diff row only where it reaches a contrast of 4.5:1 on that row's tint in the active theme and colour depth, and SHALL otherwise draw the token in the text colour with its bold or italic kept.

#### Scenario: Faint colour falls back
- **WHEN** the theme is `solarized-light` and an added Rust line holds a string
- **THEN** the string is in the text colour, because the success colour is under 4.5:1 on the added tint

#### Scenario: Strong colour kept
- **WHEN** the theme is `default` and an added Rust line holds a string
- **THEN** the string is in the success colour

### Requirement: Tab cycles the agent and Shift+Tab the mode

The system SHALL cycle the permission mode through `normal`, `strict`, and `yolo` on Shift+Tab, applying it at once, SHALL cycle agent profiles on Tab when the draft is empty and no picker is open, applying a change made during a turn when that turn ends, SHALL write one transcript line for each mode change, and SHALL show the mode in the status line when it is not `normal`.

#### Scenario: Mode
- **WHEN** the mode is `strict` and the user presses Shift+Tab
- **THEN** the mode is `yolo`, the prompt and rule turn to the error colour, and one line says so

#### Scenario: Agent
- **WHEN** two agents exist, the draft is empty, and the user presses Tab
- **THEN** the other agent is active for the next message

#### Scenario: Mid-turn agent
- **WHEN** a turn is running and the user presses Tab
- **THEN** the prompt names the coming agent and the switch happens when the turn ends

#### Scenario: Text in the draft
- **WHEN** the draft holds `fix` and the user presses Tab
- **THEN** nothing changes

#### Scenario: Agent before the prompt
- **WHEN** more than one agent exists and `plan` is active
- **THEN** the composer's first row starts with `plan>` and no `agent:` line is written on a switch

#### Scenario: One agent
- **WHEN** only one agent exists
- **THEN** the composer starts with `>` alone

### Requirement: Messages wait in a queue

The system SHALL add the draft to a session queue on Enter while a turn runs in queue mode, SHALL draw queued messages dim above the composer, SHALL send the oldest when a turn ends unless a queued message is open or the user stopped the turn, SHALL NOT restart the running turn's meter for a queued message, and SHALL add, list, pop, delete, and clear queued messages with `/queue <text>`, `/queue`, `/queue pop n`, `/queue delete n`, and `/queue clear`.

#### Scenario: Queue during a turn
- **WHEN** a turn is running in queue mode and the user sends `also add tests`
- **THEN** it shows above the composer, not in the transcript, and is sent when the turn ends

#### Scenario: A stopped turn
- **WHEN** the user stops a turn with Esc while a message is queued
- **THEN** the message stays queued and no turn starts

#### Scenario: Pop
- **WHEN** the user runs `/queue pop 1`
- **THEN** the first queued message is in the draft and gone from the queue

### Requirement: Queued messages are edited in place

The system SHALL walk from an empty draft through queued messages, newest first, then history on ↑, and back on ↓, SHALL open one with the rule reading `editing n/m · Enter save · ^Q steer|send · ^X del`, SHALL save it in place on Enter or on leaving it, SHALL remove it when saved empty, SHALL send it on `Ctrl+Q`, SHALL delete it on `Ctrl+X` and leave the next entry open, SHALL report `queue: deleted n`, and SHALL show `↑ edit queue` while messages wait and no turn runs.

#### Scenario: Edit the next message
- **WHEN** two messages are queued and the user presses ↑ twice on an empty draft
- **THEN** the older one is open in the composer and highlighted in the queue

#### Scenario: Save
- **WHEN** the user changes the open message and presses Enter
- **THEN** it keeps its place in the queue with the new text

#### Scenario: Delete by emptying
- **WHEN** the user clears the open message and presses Enter
- **THEN** it is gone from the queue and `queue: deleted 1` is reported

#### Scenario: Steer the open message
- **WHEN** a turn runs, a message is queued and open for editing, and the user presses Ctrl+Q
- **THEN** the turn receives that text before its next step, a user row says `(steered)`, and the message is gone from the queue

#### Scenario: Send the open message when idle
- **WHEN** no turn runs and the user presses Ctrl+Q on an open queued message
- **THEN** that message starts a turn and is gone from the queue

#### Scenario: Delete with a key
- **WHEN** two messages are queued, the first is open, and the user presses Ctrl+X
- **THEN** the first is gone, `queue: deleted 1` is reported, and the second is open for editing

#### Scenario: Close without saving
- **WHEN** the user presses Ctrl+C while a queued message is open
- **THEN** the editor closes, the message stays queued as it was, and imp does not quit

#### Scenario: Leaving after the turn ended
- **WHEN** a turn ends while a queued message is open and the user presses ↑ into history
- **THEN** the oldest queued message starts, with no keypress beyond that ↑

#### Scenario: Rule names the keys
- **WHEN** a queued message is open while a turn runs at 54 columns
- **THEN** the rule reads `editing 1/1 · Enter save · ^Q steer · ^X del` and is not hidden

#### Scenario: Idle queue hint
- **WHEN** no turn runs, the draft is empty, and messages wait in the queue
- **THEN** the rule reads `↑ edit queue`

### Requirement: Enter steers or queues by a visible mode

The system SHALL keep a per-session send mode, steer by default, SHALL toggle it on Ctrl+Q, SHALL show it only as the prompt glyph, `>` for steer and a muted `»` for queue, SHALL on Enter in steer mode give the draft to the running turn before the model's next step and draw it as a user row marked `(steered)`, and SHALL send on Enter when no turn runs, whatever the mode.

#### Scenario: Steer
- **WHEN** a turn is running a tool in steer mode and the user types `use pnpm, not npm` and presses Enter
- **THEN** the model's next request carries it and the turn goes on

#### Scenario: Steered too late
- **WHEN** the user steers a message while the model writes its final reply
- **THEN** the message starts the next turn as soon as this one ends, or waits at the front of the queue if the user stopped the turn

#### Scenario: Toggle
- **WHEN** a turn is running in steer mode and the user presses Ctrl+Q
- **THEN** the rule reads `queue · ^Q steer`, the prompt glyph is `»`, and the next Enter queues

#### Scenario: Idle
- **WHEN** no turn runs and the mode is queue
- **THEN** Enter sends the message, the glyph is `>`, and the rule carries no label

### Requirement: The draft can be selected

The system SHALL extend a selection in the draft with Shift+←/→ by a character, Shift+↑/↓ by a row, and Shift+Home/End to the draft's start or end, SHALL clear it on any other key, SHALL draw it reversed, SHALL remove it on Backspace or Delete, and SHALL replace it with typed text, a newline, or a Ctrl+V paste.

#### Scenario: Replace a word
- **WHEN** the draft is `make it red`, the caret is at the end, and the user presses Shift+← three times and types `blue`
- **THEN** the draft is `make it blue`

#### Scenario: Delete a selection
- **WHEN** the user selects two characters and presses Backspace
- **THEN** both are gone and the caret sits where they began

#### Scenario: Move clears
- **WHEN** a selection exists and the user presses → without Shift
- **THEN** the selection is gone and the text is unchanged

#### Scenario: Across rows
- **WHEN** the draft has two rows and the user presses Shift+↑ from the second
- **THEN** the selection covers the end of the first row and the start of the second, and history is not recalled

### Requirement: Delete removes forward

The system SHALL remove the character after the caret on Delete or Shift+Delete when nothing is selected.

#### Scenario: Forward delete
- **WHEN** the draft is `cat` with the caret after `c` and the user presses Delete
- **THEN** the draft is `ct` and the caret stays after `c`

### Requirement: Home and End work under terminal multiplexers

The system SHALL read Home and End whether the terminal sends `CSI H` and `CSI F` or `CSI 1~`, `CSI 7~`, `CSI 4~`, and `CSI 8~`, with or without Shift.

#### Scenario: Under tmux
- **WHEN** imp runs inside tmux and the user presses Home
- **THEN** the caret moves to the start of the draft

### Requirement: Markdown structure is styled

The system SHALL paint `#` headings bold, underlined, and in the accent colour, `##` bold and accent, and `###` bold, SHALL underline links, SHALL lead each fenced code line with `│ ` in the border colour, SHALL paint list markers in the accent colour, SHALL set quote text in italic as well as dim, and SHALL draw a horizontal rule across the full width in the border colour.

#### Scenario: Heading levels
- **WHEN** a reply has `# A`, `## B`, and `### C`
- **THEN** `A` is bold, underlined, and accent, `B` is bold and accent, and `C` is bold only

#### Scenario: Link
- **WHEN** a reply has `[docs](https://example.com)`
- **THEN** `docs` is underlined in the link colour

#### Scenario: Fence gutter
- **WHEN** a reply has a fenced block
- **THEN** every body row starts with `│ ` in the border colour and no row is wider than the column

#### Scenario: Rule
- **WHEN** a reply has `---` at 54 columns
- **THEN** the row is `─` across the whole reply column in the border colour

### Requirement: Interface rows carry emphasis

The system SHALL set thinking rows and other muted asides in italic, SHALL leave the activity spinner glyph upright while the rest of its row is italic, SHALL paint picker descriptions muted on rows that are not highlighted, SHALL paint the picker title bold, SHALL paint the status line's unseen and waiting counts in the accent colour, and SHALL show `/help` section titles bold and its keys and commands in the accent colour, flush left and whole.

#### Scenario: Thinking
- **WHEN** a thinking row is shown in a colour terminal
- **THEN** it is italic and muted

#### Scenario: Spinner
- **WHEN** the activity spinner is shown while the model works
- **THEN** the glyph is upright and the words after it are italic

#### Scenario: Picker description
- **WHEN** the command picker is open
- **THEN** descriptions on rows that are not highlighted are muted

#### Scenario: Unseen count
- **WHEN** rows arrive below the view
- **THEN** the `↑ n` count is in the accent colour and the rest of the status line stays muted

#### Scenario: Help headings
- **WHEN** the user runs `/help` in a colour terminal
- **THEN** each section title is bold and each key and command is accent

#### Scenario: Help at Hackberry width
- **WHEN** the user runs `/help` at 40 or 54 columns
- **THEN** every row matches the plain help text, flush left and uncut

### Requirement: Every listed key acts

The system SHALL handle every key the keys card lists, each in the state the card names, and SHALL be checked by a test that fails when a listed key has no effect or no mapping.

#### Scenario: Dead palette row
- **WHEN** the user presses Ctrl+P on an empty composer with no binding for it
- **THEN** nothing opens, because no palette exists, and the test of listed keys has no palette rows to check

#### Scenario: New keys card row
- **WHEN** a row is added to the keys card without a key mapping
- **THEN** the test fails and names the row

### Requirement: A paste arrives whole

The system SHALL turn on bracketed paste with the full-screen interface and off when it ends, SHALL insert a paste into the draft at the caret with its line breaks and without sending, SHALL insert it into an open text prompt or answer row with line breaks as spaces, and SHALL ignore a paste while a confirmation is open.

#### Scenario: Several lines
- **WHEN** the user pastes `one\ntwo` into an empty draft
- **THEN** the draft holds both lines and nothing is sent

#### Scenario: Confirmation open
- **WHEN** a confirmation is open and the user pastes `y`
- **THEN** the confirmation stays open and unanswered

### Requirement: Dragging selects and copies

The system SHALL, when `mouse` is on, highlight the text from where a left press began to the pointer while the button is held, SHALL copy that text on release to imp's buffer and the terminal clipboard and say how much was copied, and SHALL treat a press and release on the same cell as a click.

#### Scenario: Drag
- **WHEN** the user drags across `hello world` in the transcript and releases
- **THEN** the screen showed the span reversed while dragging, and Ctrl+V pastes `hello world`

#### Scenario: Click
- **WHEN** the user presses and releases on one cell of a picker row
- **THEN** the row acts as before and nothing is copied

### Requirement: Confirmations are toasts

The system SHALL show confirmations of what the user just did, namely how much was copied and the new thinking setting, theme, verbosity, or model, in the status line for three seconds instead of the transcript, SHALL then restore the status line with one repaint, SHALL keep errors and notes the user must act on in the transcript, and SHALL print confirmations as lines in line mode.

#### Scenario: Copy
- **WHEN** the user copies a 42-character reply
- **THEN** the status line reads `copied 42 characters` and the transcript gains no row

#### Scenario: Expiry
- **WHEN** three seconds pass with no key
- **THEN** the status line shows its usual content again

### Requirement: Line mode leaves no blank lines

The system SHALL start a tool, info, or error row in line mode on a new line only when the output before it stopped mid-line, and SHALL NOT print an empty line before it otherwise.

#### Scenario: Tool row first
- **WHEN** a one-shot prompt's first output is a tool call
- **THEN** the tool row is the first line printed, with no blank line above it

#### Scenario: After a partial reply
- **WHEN** the reply so far ends without a newline and a tool call follows
- **THEN** the tool row starts on the next line, with no blank line between

### Requirement: The terminal title names the session

The system SHALL set the terminal title to `imp` before the session's first message and to `<title> · imp` after it, SHALL update it on the first frame and whenever the session in view, its title, or a rename changes it, SHALL strip control characters, SHALL cap it at 80 characters, SHALL NOT reserve a screen row for a title bar, and SHALL NOT draw a clock.

#### Scenario: Before the first message
- **WHEN** imp starts with no message sent
- **THEN** the terminal title is `imp`

#### Scenario: After the first message
- **WHEN** the session is titled `fix the parser`
- **THEN** the terminal title is `fix the parser · imp`

#### Scenario: Rename
- **WHEN** the user renames the session to `fix sync`
- **THEN** the terminal title becomes `fix sync · imp`

#### Scenario: Session switch
- **WHEN** the user switches to another live session
- **THEN** the terminal title becomes that session's title

#### Scenario: Control characters
- **WHEN** the first message contains an escape sequence
- **THEN** the terminal title carries none of it

#### Scenario: No title row
- **WHEN** the screen has 24 rows
- **THEN** no row carries a title bar or a clock

### Requirement: Batch questions show progress

The TUI SHALL show each batch question's short header and its position in the batch, SHALL advance to the next after an answer, and SHALL dismiss the whole batch on Esc. Existing keyboard selection, free text, descriptions, and queued messages SHALL work on every question.

#### Scenario: Two questions
- **WHEN** a batch contains two questions
- **THEN** the first shows `1/2`, answering it shows `2/2`, and both answers are returned in order

#### Scenario: Custom answer after choices
- **WHEN** the user types a custom answer to the second question
- **THEN** that text is the second answer, not an option from the first question

#### Scenario: Dismiss in the middle
- **WHEN** the user presses Esc on the second question
- **THEN** the partial first answer is discarded and the turn stops

#### Scenario: Switch sessions during a Unicode answer
- **WHEN** the user switches between two open questions, one with a non-ASCII custom answer and a caret inside it
- **THEN** each session retains its own answer and caret, and editing or redrawing either question does not crash

### Requirement: Line mode supports the question contract

Line mode SHALL show the header and descriptions for each question, accept one or more numbered choices under `multiple`, accept custom text, and return exact selected labels without discarding punctuation.

#### Scenario: Described multiple selection
- **WHEN** the user chooses the first and third described options in line mode
- **THEN** the result contains those two labels separately, without their descriptions

#### Scenario: Line-mode custom answer
- **WHEN** the user types text that is not an option number
- **THEN** that text is returned as the answer

### Requirement: One command table lists every slash command

The system SHALL define every slash command once, with its name, its one-line description, and the surfaces it works on, chat or line mode or both. The `/` picker, `/help`, the unknown-command hint, and both dispatchers SHALL read that table. A command that is not in the table SHALL NOT run.

#### Scenario: Help matches the table
- **WHEN** the user runs `/help` in the chat
- **THEN** every command in the table appears once with its description

#### Scenario: Line mode runs its commands
- **WHEN** the user runs in line mode a command the table marks for line mode
- **THEN** it runs as it does in the chat

#### Scenario: Chat-only command in line mode
- **WHEN** the user runs in line mode a command the table marks for the chat only, such as `/settings`
- **THEN** a line says the command works in the chat, and nothing else happens

#### Scenario: Unknown command
- **WHEN** the user types `/nope` in either surface
- **THEN** nothing is sent to the model and the hint names only a command that works on that surface

#### Scenario: Copy in line mode
- **WHEN** the user runs `/copy` in line mode
- **THEN** it is not reported as unknown

### Requirement: /goal edit is a word, not a prefix

The system SHALL treat `/goal edit` as the edit command only when `edit` is the whole first word after `goal`, and SHALL otherwise set the text as a new goal.

#### Scenario: Text starting with edit
- **WHEN** the user runs `/goal editor settings are slow` with no goal set
- **THEN** a goal with the text `editor settings are slow` starts

#### Scenario: Edit command
- **WHEN** a goal is set and the user runs `/goal edit fix the lexer`
- **THEN** the text changes as the goal-edit requirement says

### Requirement: Mode names come from the parser

The system SHALL list the permission modes in `/help`, in the `/mode` error message, and in line mode from the names the mode parser accepts, including `auto`.

#### Scenario: Help lists auto
- **WHEN** the user runs `/help`
- **THEN** the `/mode` description names normal, strict, auto and yolo

#### Scenario: Bad mode
- **WHEN** the user runs `/mode nope`
- **THEN** the error lists normal, strict, auto and yolo

### Requirement: An unknown typed command keeps its draft selected

The system SHALL, when Enter is pressed on composer text that matches no command, report it as an unknown command in the error role, and SHALL keep that text in the composer with all of it selected, so that the next printable key replaces it.

#### Scenario: Unknown typed command
- **WHEN** the user types `/bogus` and presses Enter
- **THEN** the reply names `/bogus` as an unknown command in the error role, the composer still holds `/bogus` selected, and typing `/model` replaces it with `/model`

#### Scenario: Clear the kept draft
- **WHEN** the composer holds a selected unknown command and the user presses Backspace
- **THEN** the composer is empty and nothing is sent

### Requirement: Settings are a form

The system SHALL open a settings form on `/settings` listing the session settings, among them the start mode, thinking, effort, verbosity, mouse, suggestions, diffs, moving to the next waiting session, and the spinner, each with its current value, SHALL step the highlighted value with Right, Enter, or Space and back with Left, SHALL apply it at once, SHALL save it to the config file keeping other lines and comments, and SHALL close on Esc.

#### Scenario: Toggle
- **WHEN** the user opens `/settings`, highlights thinking, and presses Enter
- **THEN** thinking switches, the row shows the new value, and the config file gains `thinking = on`

#### Scenario: Comments kept
- **WHEN** the config holds comments and a `thinking=false` line and the user changes thinking
- **THEN** that line becomes `thinking = on` and every other line is unchanged

#### Scenario: Close
- **WHEN** the user presses Esc
- **THEN** the form closes and the values set stay

### Requirement: A question leaves the queue alone

The system SHALL leave queued messages untouched while a question or confirmation is open, SHALL NOT offer or use them as its answer, SHALL NOT show `↑ edit queue` while one is open, SHALL end the question's hint row with `· n queued` while messages wait, and SHALL keep them queued when Esc stops the turn.

#### Scenario: Hint
- **WHEN** two messages are queued and the model asks a question
- **THEN** the hint row reads `type to answer   Esc stop · 2 queued` and the rule does not say `↑ edit queue`

#### Scenario: Not an answer
- **WHEN** `use pnpm` is queued, a question is open, and the user presses Enter on an empty answer
- **THEN** nothing is sent and the queue is unchanged

#### Scenario: Esc
- **WHEN** the user presses Esc on the question
- **THEN** the turn stops, both messages stay queued, and no turn starts

#### Scenario: After the answer
- **WHEN** the user answers and the turn goes on and ends
- **THEN** the oldest queued message is sent, as usual

### Requirement: The provider form moves between fields

The system SHALL let the user move between the fields of the provider form opened by `/provider add`, `/provider edit`, or first-run setup, SHALL move to the previous field on ↑ or Shift+Tab and to the next field on ↓, SHALL keep each field's text when moving, SHALL stop at the first and last field, SHALL advance on Enter and save from the last field, and SHALL cancel the whole form on Esc.

#### Scenario: Fix an earlier field
- **WHEN** the user has typed `model` and is on `key_env`, and presses ↑ twice and types a new model name
- **THEN** the model field holds the new name, the other fields keep their text, and nothing is saved yet

#### Scenario: Save from the last field
- **WHEN** the user is on `key_env` and presses Enter
- **THEN** the provider is saved with every field as it now reads

#### Scenario: Cancel
- **WHEN** the user presses Esc at any field
- **THEN** the form closes, nothing is saved, and the transcript says `provider cancelled`

#### Scenario: Bounds
- **WHEN** the user presses ↑ on `base` or ↓ on `key_env`
- **THEN** the cursor stays where it is

### Requirement: Background sessions raise toasts

The system SHALL show a toast on the status line when a session out of view finishes a turn, fails, asks a question, asks to confirm a command, wakes on a scheduled check-in, or reports a finished background job, SHALL name the session by its position and title in the form `2/3 fix the parser: needs an answer`, SHALL show the newest toast in place of an older one for three seconds, SHALL ring the bell as before, and SHALL leave the current session's own events in the transcript without a toast.

#### Scenario: Background reply
- **WHEN** session 2 of 3 finishes its turn while session 1 is in view
- **THEN** the status line reads `2/3 fix the parser: replied` for three seconds

#### Scenario: Background question
- **WHEN** session 2 of 3 asks a question while session 1 is in view
- **THEN** the status line reads `2/3 fix the parser: needs an answer`

#### Scenario: Current session
- **WHEN** the session in view finishes its turn
- **THEN** no toast is shown and the transcript carries the usual row

#### Scenario: Newest wins
- **WHEN** two background sessions finish within three seconds
- **THEN** the status line shows the second toast only

#### Scenario: Background job
- **WHEN** a background job of session 2 finishes while session 1 is in view
- **THEN** the status line reads `2/3 fix the parser: Background job 4 finished with exit 0; output: …`, cut to the row

### Requirement: Line mode prints job notices

The system SHALL print each job completion as a plain line in line mode and SHALL keep the same text in the transcript of the full-screen chat.

#### Scenario: Line mode job
- **WHEN** a background job finishes during an interactive `--cli` session
- **THEN** a line reads `Background job 4 finished with exit 0; output: …`

### Requirement: The sessions modal lists every session and shows its state

The system SHALL list every saved session in the sessions modal and in search, including a session with no messages yet, shown as `(untitled)`, SHALL mark each row with `?` while that session waits for an answer or confirmation, a spinner while it runs, `!` when its last turn failed, and `•` when it finished and has not been viewed, in that order of priority, and SHALL leave the mark out for an idle session or a session not open in this window.

#### Scenario: Blank session
- **WHEN** a session was created with `/new` and never sent a message
- **THEN** the sessions modal lists it as `(untitled)` with `0 msgs`

#### Scenario: Running and waiting
- **WHEN** session 2 is running a turn and session 3 asks a question
- **THEN** session 2 shows the spinner and session 3 shows `?`

#### Scenario: Failed turn
- **WHEN** a session's last turn ends with an error
- **THEN** its row shows `!` until its next turn finishes without error

#### Scenario: Unseen reply
- **WHEN** a background session finishes a reply and the user has not viewed it
- **THEN** its row shows `•`

#### Scenario: Idle and closed
- **WHEN** a session is idle, or it is not open in this window
- **THEN** its row shows no mark

### Requirement: A provider row opens its configuration form

The system SHALL open the provider form when the user presses `e` on a row of the provider picker, and SHALL seed the form from the named profile when one exists, otherwise from the built-in profile's base URL, model, dialect, and key variable.

#### Scenario: Configure a custom provider
- **WHEN** the user highlights a named provider `work` and presses `e`
- **THEN** the form shows its saved base, model, dialect and key variable

#### Scenario: Configure a built-in provider
- **WHEN** the user highlights `deepseek` and presses `e`
- **THEN** the form shows the built-in base URL, model, dialect and key variable

### Requirement: A built-in provider is configured as a named copy

The system SHALL save a provider form for a built-in provider as a named profile, SHALL leave the built-in profile unchanged, and SHALL refuse a name that is a built-in provider name.

#### Scenario: Save a built-in change
- **WHEN** the user highlights `deepseek`, presses `e`, changes the model to `deepseek-pro`, and saves under the name `deepseek-custom`
- **THEN** the config gains that named provider with the new model, the picker still lists the built-in `deepseek`, and its model is unchanged

#### Scenario: Built-in name refused
- **WHEN** the user saves the form with the name `openai`
- **THEN** the form reports that the name is a built-in provider and nothing is saved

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

### Requirement: The provider form saves an API key to the key store

The system SHALL offer an `api_key` field in the provider form, SHALL show its value only as dots, SHALL save a typed key under the provider's variable name in the key store when the form is saved, SHALL refuse a key when no variable name is set, and SHALL NOT write the key to the config file or the transcript.

#### Scenario: Typed key is masked
- **WHEN** the user types a key into the `api_key` field
- **THEN** the field and the form's input line show only dots

#### Scenario: Key without a variable name
- **WHEN** the user saves a form with a key but an empty `key_env`
- **THEN** the form stays open with the reason, and nothing is saved

#### Scenario: Saved key
- **WHEN** the user saves a form with a key and a variable name
- **THEN** the key is stored under that variable, and the config file gains the provider without the key

### Requirement: The settings modal steps the enumerable settings it adds

The system SHALL list `allow_sudo`, `color`, `links`, and `title_summary` as rows of the settings modal, SHALL step each through its values with Right, Enter, Space, or Left, SHALL apply each change at once, and SHALL save it to the config file keeping every other line and comment.

#### Scenario: Step a value
- **WHEN** the user highlights `color`, which reads `auto`, and presses Enter
- **THEN** the row reads `always`, the session applies it, and the config file gains `color = always`

#### Scenario: Step back
- **WHEN** the user highlights `links` and presses Left
- **THEN** the row moves to the previous value and the change is saved

### Requirement: A text or number setting opens a one-field form

The system SHALL open a one-field form on Enter for a text or number row of the settings modal, SHALL save and apply a value that the config accepts, SHALL keep the form open with the reason when the value is refused, and SHALL close the form without saving on Esc.

#### Scenario: Valid number
- **WHEN** the user opens the `max_tokens` row, types `4096`, and presses Enter
- **THEN** the row reads `4096`, the session applies it, and the config file holds `max_tokens = 4096`

#### Scenario: Refused number
- **WHEN** the user types `0` for `max_steps` and presses Enter
- **THEN** the form stays open and shows that the value is refused, and nothing is saved

#### Scenario: Cancel
- **WHEN** the user types a new model name and presses Esc
- **THEN** the form closes, the row keeps its old value, and the config file is unchanged

### Requirement: The API key is entered masked and never shown

The system SHALL show the `api_key` row as `set` or `not set`, SHALL open a masked field when the user edits it, SHALL NOT display, echo, or record the key in the transcript, the status line, or the config file, and SHALL store it where provider keys are stored.

#### Scenario: Row state
- **WHEN** a key is stored for the active provider
- **THEN** the `api_key` row reads `set` and no part of the key is drawn

#### Scenario: Entry masked
- **WHEN** the user types a key into the masked field
- **THEN** the field shows only bullets, and the key is written to the key store and not to the config file

### Requirement: Grouped settings stay in the config file

The system SHALL NOT list `auth`, `render`, `pass_env`, `allow`, or `status` as rows of the settings modal, and SHALL show a muted first row in the settings picker, which cannot be chosen, that names the config file as the place to change them.

#### Scenario: Footer names the file
- **WHEN** the settings picker is open
- **THEN** its first row names `status` with the other grouped settings and the config file

### Requirement: The provider dialect is chosen from a list

The system SHALL offer the dialect field of the provider form as one of `deepseek`, `openai`, `anthropic`, `gemini`, `ollama`, and `custom`, SHALL step through them with Left, Right, or Space, SHALL ignore typed text in that field, and SHALL NOT save a dialect that is not in the list.

#### Scenario: Step the dialect
- **WHEN** the dialect field reads `openai` and the user presses Right
- **THEN** the field reads `anthropic`

#### Scenario: Typed text ignored
- **WHEN** the user types `opnai` into the dialect field
- **THEN** the field is unchanged

### Requirement: Tab on the model field opens a picker of known models

The system SHALL open a picker on Tab in the model field of the provider form, listing the default model for the chosen dialect, the recently used models, and a row `type another`, SHALL fill the field with the chosen model and return to the form, and SHALL keep the field's free text when `type another` is chosen.

#### Scenario: Choose a recent model
- **WHEN** the dialect is `deepseek`, the model field is focused, and the user presses Tab and chooses `deepseek-flash`
- **THEN** the field reads `deepseek-flash` and the form is open

#### Scenario: Type another
- **WHEN** the user presses Tab and chooses `type another`
- **THEN** the form returns with the model field focused and its text unchanged

### Requirement: The model field still accepts typed names

The system SHALL keep the model field editable as free text without opening the picker, so a model not in the list can be entered.

#### Scenario: Typed model
- **WHEN** the user types `my-model-7` into the model field
- **THEN** the field reads `my-model-7` and no picker opens

### Requirement: The provider form takes a list of models

The system SHALL offer a `models` field in the provider form, SHALL split its value on commas into trimmed model names, and SHALL save them with the provider.

#### Scenario: Typed list
- **WHEN** the user types `m1, m2` into the `models` field and saves the form
- **THEN** the provider is saved with the models `m1` and `m2`

### Requirement: /model lists every configured provider's models

The system SHALL list, in the `/model` picker, every model of every built-in and named provider, SHALL show the provider beside each model, and SHALL switch the session to that provider and model when the user chooses the row.

#### Scenario: Model from another provider
- **WHEN** the session uses `deepseek` and the user chooses `m1` under the provider `work`
- **THEN** the session switches to `work` with the model `m1`, and the status line names `work`

#### Scenario: Same model under two providers
- **WHEN** `m1` is listed under `work` and under `ollama`
- **THEN** the picker shows two rows for `m1`, one per provider

### Requirement: /goal pauses, resumes and clears a session's goal

The system SHALL accept `/goal pause`, `/goal resume`, and `/goal clear` in addition to `/goal <text>`, `/goal`, and `/goal off`, SHALL keep a paused goal's text and round, SHALL stop rounds while paused, and SHALL remove the goal on `clear` and `off`.

#### Scenario: Pause and resume
- **WHEN** a goal is at round 3 of 5 and the user runs `/goal pause` then `/goal resume`
- **THEN** the goal is paused at round 3 and then runs from round 3

#### Scenario: Clear
- **WHEN** the user runs `/goal clear` on a paused goal
- **THEN** the goal is removed and the status line no longer shows it

### Requirement: The status line shows the goal's state

The system SHALL show `goal n/m` in the status line while a goal runs and `goal paused` while it is paused.

#### Scenario: Running and paused
- **WHEN** a goal runs at round 2 of 5, then is paused
- **THEN** the status line shows `goal 2/5` and then `goal paused`

### Requirement: /goal shows the goal and edits its text

The system SHALL show the goal's text, round, round limit and state when the user runs `/goal`, SHALL change the text on `/goal edit <new text>` without changing the round and without starting rounds, and SHALL ask before `/goal <text>` replaces an existing goal, keeping the current goal when the user declines.

#### Scenario: Show details
- **WHEN** a goal `fix the parser` is at round 2 of 5 and running, and the user runs `/goal`
- **THEN** the transcript shows the text, `round 2/5`, and `running`

#### Scenario: Edit keeps the round
- **WHEN** the user runs `/goal edit fix the lexer` on a goal at round 2 of 5
- **THEN** the text reads `fix the lexer`, the round stays 2 of 5, and no round runs

#### Scenario: Replace asks first
- **WHEN** a goal exists and the user runs `/goal write tests`, then declines
- **THEN** the original goal is unchanged and no round runs

### Requirement: Provider rows keep a stable height

The system SHALL draw every row of the provider picker with the same wrapping, whether the row is selected or not, so that moving the selection SHALL NOT change the height of the list.

#### Scenario: Moving down
- **WHEN** the user moves the selection down the provider picker
- **THEN** the rows keep their heights and the list does not jump

### Requirement: Enter on a provider opens its editor

The system SHALL open the provider form when the user presses Enter on any provider row, built-in or custom, SHALL NOT change the active provider on Enter, and SHALL keep `u` for switching.

#### Scenario: Enter on custom
- **WHEN** the user selects the `custom` row in the provider picker and presses Enter
- **THEN** the provider form opens and the active provider is unchanged

#### Scenario: Switch with u
- **WHEN** the user presses `u` on a provider row
- **THEN** that provider becomes active

### Requirement: Wide terminals show diffs side by side

The system SHALL draw a file-change diff side by side when the terminal is at least 120 columns wide, with old text on the left and new text on the right, SHALL draw it inline when the terminal is narrower, and SHALL keep the same colours for removed and added lines in both layouts.

#### Scenario: Wide terminal
- **WHEN** an `edit` changes a line and the terminal is 120 columns wide
- **THEN** the diff shows the old line on the left and the new line on the right

#### Scenario: Narrow terminal
- **WHEN** the same edit runs in a 119-column terminal
- **THEN** the diff is drawn inline, as before

#### Scenario: Long line in side-by-side view
- **WHEN** a changed line is longer than its column in the side-by-side view
- **THEN** the line is cut with an ellipsis, and Ctrl+E shows the full inline diff

#### Scenario: Model output unchanged
- **WHEN** a diff is drawn in either layout
- **THEN** the tool result sent to the model is the same as before

### Requirement: Editor resolution order

The system SHALL take the editor from the config key first, then from the environment variable, and SHALL split the command into a program and arguments without a shell.

#### Scenario: Config beats environment
- **WHEN** `editor` is set in the config and `$EDITOR` is also set
- **THEN** the config value is used

#### Scenario: Path with spaces
- **WHEN** the target path contains spaces
- **THEN** it is passed as a single argument

### Requirement: Files outside the session directory ask first

The system SHALL ask the user before opening a target outside the session directory, as the file tools do.

#### Scenario: Outside the session
- **WHEN** the target is outside the session directory
- **THEN** the user is asked, and the editor starts only on approval

### Requirement: A missing new file is created on confirmation

The system SHALL create a new file for a target that does not exist only after the user confirms.

#### Scenario: New file
- **WHEN** the user names a path that does not exist
- **THEN** the system asks before creating an empty file there

### Requirement: A shifted letter types its capital in every text field

The system SHALL type a letter as its capital when the user holds Shift, in every text field, including the provider form and the picker filter, whether the terminal sends the key as plain text or in the kitty keyboard form `CSI <codepoint> ; <modifier> u`. The system SHALL NOT drop a printable letter that arrives with the Shift modifier, and SHALL keep Ctrl+letter, Enter, Tab, Esc, Backspace, and Shift+Enter with their existing meanings.

#### Scenario: Shifted letter sent in the kitty form
- **WHEN** the terminal sends `CSI 97 ; 2 u` and `CSI 98 ; 2 u` while the provider form's base field is focused
- **THEN** the base field gains `A` and then `B`

#### Scenario: Shifted letter in the picker filter
- **WHEN** the picker is open with an empty filter and the terminal sends `CSI 97 ; 2 u`
- **THEN** the filter gains `A`

#### Scenario: Plain letter in the kitty form
- **WHEN** the terminal sends `CSI 97 u` with no modifier
- **THEN** the field gains `a`

#### Scenario: Ctrl+letter keeps its meaning
- **WHEN** the terminal sends `CSI 97 ; 5 u`
- **THEN** the key is Ctrl+a and no letter is typed

#### Scenario: Enter and Esc keep their meaning
- **WHEN** the terminal sends `CSI 13 u` or `CSI 27 u`
- **THEN** the key is Enter or Esc, and no letter is typed

### Requirement: Top edge shows the terminal background above the panel

The system SHALL draw the top edge of every box as a full-width row of `▄` (U+2584, LOWER HALF BLOCK). Each cell SHALL have the panel colour as its foreground and the terminal default background, with no background colour escape sequence, so the upper half of each top cell shows the terminal's own background and the lower half shows the panel colour. The top edge SHALL NOT use the theme's background colour. This supersedes the top edge colour rule of the `box-exact-half` requirement.

#### Scenario: Top edge glyph and colours

- **WHEN** the prompt box is drawn at 80 columns with colour on
- **THEN** the first row is 80 cells of `▄`, each with the panel colour as its foreground and no background colour escape sequence

#### Scenario: Top edge does not use the theme background

- **WHEN** the top edge is drawn with colour on
- **THEN** the row contains no escape sequence that sets the theme background colour and no background colour escape sequence at all

#### Scenario: Bottom edge

- **WHEN** the prompt box is drawn at 80 columns with colour on
- **THEN** the row directly below the footer is 80 cells of `▀`, each with the panel colour as its foreground and the terminal default background, so the box ends at the half-cell line and the status row follows it directly

#### Scenario: Narrow box

- **WHEN** the box is drawn at a width of 12 columns
- **THEN** the top edge is 12 cells of `▄` and the bottom edge is 12 cells of `▀`, and neither edge is shortened

#### Scenario: Colour off

- **WHEN** the box is drawn with colour off
- **THEN** the top edge is a plain row of `▄` and the bottom edge is a plain row of `▀`, with no colour escape sequences

### Requirement: A user message is drawn in a half-cell box without a prefix

The system SHALL draw each message the user types inside a box with the same half-cell top and bottom edges as the prompt box, in the panel colour, with the text in the text colour, and SHALL NOT draw a `>` prefix before the message text.

#### Scenario: Message box

- **WHEN** the user sends a message
- **THEN** its transcript rows are inside a box with a half-cell top edge and a half-cell bottom edge

#### Scenario: No prefix

- **WHEN** the message is shown in the transcript
- **THEN** no `>` appears before the message text

### Requirement: The prompt label has no space before its arrow

The system SHALL draw the prompt label as the agent name followed directly by `>`, with no space between the name and the arrow, in the agent's colour, followed by the input. This amends the prompt label of the simpler prompt, which drew `<agent> >` with a space.

#### Scenario: Build label

- **WHEN** the prompt is drawn for the build agent
- **THEN** the label reads `build>` in the agent colour, followed by the input

### Requirement: A Background modal lists running agents and jobs

The system SHALL open a Background modal, from `/background` and from the running count in the status row, listing every running child agent and background job, each with its name, its current step, its elapsed time, and its last output line, and SHALL show an empty state when nothing is running.

#### Scenario: Open from the status row

- **WHEN** a child agent and a background job are running and the user clicks the running count in the status row
- **THEN** the Background modal lists both, each with its name, current step, elapsed time, and last output line

#### Scenario: Nothing running

- **WHEN** nothing is running and the user runs `/background`
- **THEN** the modal says that nothing is running

### Requirement: Enter opens an agent's transcript or a job's log

The system SHALL open the child agent's transcript when Enter is pressed on an agent row, and the job's log when Enter is pressed on a job row, and SHALL return to the Background modal on Escape.

#### Scenario: Open an agent

- **WHEN** the user presses Enter on a child agent row
- **THEN** that agent's transcript opens, and Escape returns to the Background modal

#### Scenario: Open a job

- **WHEN** the user presses Enter on a job row
- **THEN** that job's log opens, and Escape returns to the Background modal

### Requirement: The Background list updates as work runs

The system SHALL update the Background modal while it is open, so each row's step, elapsed time, and last output line stay current, and SHALL drop a row when its agent or job ends.

#### Scenario: Row ends

- **WHEN** a job finishes while the modal is open
- **THEN** its row is removed and the count in the status row drops by one

### Requirement: The provider form is drawn as picker rows

The system SHALL draw the provider form, when adding or editing a provider, as one row per field directly above the prompt with no top edge, each row as the picker gutter, the field name and its value, SHALL highlight the current field with `>` and draw its caret in its row, SHALL name the provider in the prompt row as the agent prompt and `provider <name>`, SHALL show the form's keys at the end of the prompt row, and SHALL keep the form's keys unchanged.

#### Scenario: Edit a provider
- **WHEN** the user edits the provider `work`
- **THEN** its fields are drawn as full-width rows above the prompt with no border, the first field starts with `>` and has the caret in its row, the prompt row reads `build> provider work` and ends with the form's keys

#### Scenario: Keys unchanged
- **WHEN** the provider form is open
- **THEN** ↑, ↓, Enter and Esc move, save and cancel as before

### Requirement: Each slash command uses one of three interaction styles

The system SHALL give each slash command one of three styles: a modal for commands that browse, edit several fields, or show long content; an argument autocomplete for commands that take one value from a short or known list; or an immediate action that confirms with a toast for commands that take no argument.

#### Scenario: Modal command

- **WHEN** the user runs `/cd` or `/image` with no argument
- **THEN** a modal browser opens

#### Scenario: Argument autocomplete

- **WHEN** the user types `/effort ` or `/mode `
- **THEN** the valid values are offered inline, and the user picks one without a modal

#### Scenario: Immediate command

- **WHEN** the user runs `/new` or `/retry`
- **THEN** the action runs at once and a toast confirms it

### Requirement: Argument autocomplete covers the known-value commands

The system SHALL autocomplete the argument of `/effort`, `/verbosity`, `/mode`, `/skill`, and `/edit`, and of `/agent`, `/theme`, and `/provider use|edit|delete` from their known names.

#### Scenario: Effort values

- **WHEN** the user types `/effort ` and a letter
- **THEN** the matching effort levels (`off`, `default`, `low`, `medium`, `high`) are offered

#### Scenario: Change names

- **WHEN** the user types `/change ` and a letter
- **THEN** no change list opens, because `/change` is not a command

### Requirement: Help and diff use a modal viewer

The system SHALL show `/help` and `/diff` output in a scrollable modal, and SHALL keep a short `/diff` result in the transcript.

#### Scenario: Help

- **WHEN** the user runs `/help`
- **THEN** the command reference opens in a scrollable modal

#### Scenario: Short diff

- **WHEN** the user runs `/diff` and the diff is short
- **THEN** the diff is shown in the transcript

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

### Requirement: The autocomplete is laid out like fzf

The system SHALL draw the slash command and `@` autocomplete as the matching rows alone, with no query line above them, since the composer already shows the typed text; each matching row shows a `>` marker when selected, with the selected row carrying the select background across its width; and the letters of each row that match the query SHALL be drawn in the accent colour.

#### Scenario: No query line

- **WHEN** the user types `/he`
- **THEN** the first matching row has no edge above it, and no row reads `> he` or a match count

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
