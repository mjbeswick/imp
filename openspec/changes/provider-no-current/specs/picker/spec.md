## MODIFIED Requirements

### Requirement: Pickers mark the current value one way

The system SHALL mark the current entry of any picker except the provider picker with a `■` in a left gutter column and with `current` in its right column, SHALL NOT show a `current` marker in the provider picker, because several providers can be configured and active at once, SHALL mark the highlighted row with a left accent bar across the full width, SHALL show each agent profile's description in the right column, and SHALL open with the current entry highlighted.

#### Scenario: Model picker
- **WHEN** the model picker opens
- **THEN** the active model's row shows `■` in the gutter, its right column reads `current`, and its label has no `(current)` suffix

#### Scenario: Agent descriptions
- **WHEN** the agent picker opens
- **THEN** each profile shows its description in the right column

#### Scenario: Highlight moves away
- **WHEN** the highlight moves to another row
- **THEN** the current row keeps its `■` and the highlighted row shows the accent bar

