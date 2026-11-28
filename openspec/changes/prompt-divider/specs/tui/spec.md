## ADDED Requirements

### Requirement: The autocomplete and the prompt are divided by a horizontal line

The system SHALL draw, while the autocomplete is open, a full-width horizontal line of `─` (U+2500) in the window background colour on the prompt box's panel background, in the row where the prompt box's top row sits, so the autocomplete and the prompt are divided by a line that matches the prompt box's background. This supersedes the centre line of the prompt gap change.

#### Scenario: Divider drawn

- **WHEN** the autocomplete is open
- **THEN** the row between the autocomplete and the prompt box is a full-width `─` line in the window background colour, on the panel background

#### Scenario: No divider when closed

- **WHEN** the autocomplete is closed
- **THEN** the prompt box's top edge is drawn as before, and no divider is drawn
