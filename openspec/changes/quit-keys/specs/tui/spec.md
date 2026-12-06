## ADDED Requirements

### Requirement: Quit keys

The system SHALL use Ctrl+C to decline, close, clear, or stop a turn, and never to quit. Ctrl+D SHALL be the only quit key: it SHALL exit at once from an empty draft when nothing runs, and while a turn runs it SHALL ask once and exit on a second press within two seconds.

#### Scenario: Only Ctrl+D quits
- **WHEN** nothing runs, the draft is empty, and the user presses Ctrl+C and then Ctrl+D
- **THEN** Ctrl+C leaves imp open and Ctrl+D exits

## MODIFIED Requirements

### Requirement: The interface is keyboard first

The system SHALL provide Enter to send, or mid-turn to steer or queue, Ctrl+Q to switch that, Shift+Enter, Alt+Enter, or Ctrl+J for a newline, Esc to cancel a turn, Ctrl+R to retry, Ctrl+T to toggle thinking, Ctrl+E to expand tool rows, Ctrl+L to clear the view, PgUp/PgDn to scroll, and Ctrl+C and Ctrl+D as the quit keys require, SHALL decode those keys from control bytes or `CSI` sequences, and SHALL NOT type escape parameters as text.

#### Scenario: Send a message
- **WHEN** the user types text and presses Enter
- **THEN** the text is sent and the input clears

#### Scenario: Clear a draft
- **WHEN** the session is idle, the composer holds text, and the user presses Ctrl+C
- **THEN** the text is deleted, nothing is sent, and the app stays open

#### Scenario: Quit guard
- **WHEN** the composer is empty, nothing runs, and the user presses Ctrl+C once
- **THEN** the app stays open and a line says `Ctrl+D to quit`, and no Ctrl+C press exits

#### Scenario: Draft mid-turn
- **WHEN** a turn is streaming, the composer holds text, and the user presses Ctrl+C
- **THEN** the draft is cleared and the turn keeps running

#### Scenario: Cancel then exit
- **WHEN** a turn is streaming, the composer is empty, and the user presses Ctrl+C twice
- **THEN** the first press stops the turn and the second shows the `Ctrl+D to quit` line, and imp stays open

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
- **WHEN** nothing runs, the draft is empty, and the user presses Ctrl+C twice
- **THEN** each press shows the `Ctrl+D to quit` line, no Ctrl+C press exits, and imp stays open

#### Scenario: Ctrl+D keeps a draft
- **WHEN** the composer holds text and the user presses Ctrl+D
- **THEN** nothing happens and the draft stays

#### Scenario: Ctrl+D quits
- **WHEN** nothing runs, the composer is empty, and the user presses Ctrl+D
- **THEN** the app exits on that one press

#### Scenario: Ctrl+D asks while a turn runs
- **WHEN** a turn is running, the composer is empty, and the user presses Ctrl+D
- **THEN** a line says `Ctrl+D again to quit`, the turn keeps running, and imp stays open

#### Scenario: Second Ctrl+D exits
- **WHEN** the line `Ctrl+D again to quit` is showing and the user presses Ctrl+D again within two seconds
- **THEN** the app exits

#### Scenario: Ctrl+D pending quit expires
- **WHEN** the line `Ctrl+D again to quit` is showing and more than two seconds pass before the next Ctrl+D
- **THEN** the next Ctrl+D asks again and does not exit, and imp stays open

#### Scenario: Retry key
- **WHEN** the last reply is done and the user presses Ctrl+R
- **THEN** the reply and its tool rows are replaced by a new turn for the same message

#### Scenario: Thinking key
- **WHEN** the user presses Ctrl+T
- **THEN** thinking switches for the next turn, as `/think` does


### Requirement: The app prints its session id on exit

The system SHALL print the current session id to stderr whenever an exit follows a session being opened, covering the full-screen chat, line mode, and a one-shot prompt, SHALL use the form `resume with imp -r <id>`, and SHALL print it only after the alternate screen, cursor, and cooked input are restored. It SHALL NOT print a session id for commands that open no session, such as `--help`, `--version`, `--list`, `--rename`, `--delete`, `init`, and `prompt`.

#### Scenario: Chat exit
- **WHEN** the user quits the full-screen chat with Ctrl+D from an empty composer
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

