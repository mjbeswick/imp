## ADDED Requirements

### Requirement: Modals are bordered frames with their title and hints on the border

The system SHALL draw every picker and dialog as a bordered frame: the title and the position counter (such as `1/27`) on the top border, a `>` filter prompt with the caret on the first inner row, a rule separating the filter from the rows, the rows below it, and the key hints (such as `Enter choose · Esc close`) on the bottom border. The highlighted row SHALL carry a `▶` marker and the select background across its width. This supersedes the panel-filled picker design.

#### Scenario: Top border

- **WHEN** the command picker is open with 27 commands and `/help` is highlighted
- **THEN** the top border reads `commands` at the left and `1/27` at the right, and `/help` shows `▶` with the select background

#### Scenario: Filter and rule

- **WHEN** a picker is open
- **THEN** its first inner row is the `>` prompt with the caret, and a rule separates it from the rows

#### Scenario: Bottom border hints

- **WHEN** a picker is open
- **THEN** its bottom border reads the key hints, such as `Enter choose · Esc close`

### Requirement: The provider form and the message actions use the same frame

The system SHALL draw the provider form and the message actions modal in the same bordered frame, with their title and hints on the border.

#### Scenario: Provider form frame

- **WHEN** the provider form opens
- **THEN** it is drawn in the bordered frame, with its title on the top border
