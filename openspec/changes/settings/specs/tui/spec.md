## ADDED Requirements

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
