## ADDED Requirements

### Requirement: The prompt box top row is a centre line while the autocomplete menu is open

The system SHALL draw the prompt box's top row as a thin centre line `│` across the full width of the box, in the window background colour, while the autocomplete menu is open. The line SHALL read as a gap between the autocomplete menu and the prompt box. When the autocomplete menu closes, the system SHALL draw the top row as the top edge again. The box SHALL keep the same number of rows in both states.

#### Scenario: Centre line while the menu is open

- **WHEN** the autocomplete menu is open above the prompt box at 80 columns
- **THEN** the prompt box's top row is 80 cells of `│` in the window background colour, and the row is not the lower half block edge

#### Scenario: Top edge after the menu closes

- **WHEN** the autocomplete menu closes
- **THEN** the prompt box's top row is the top edge again, drawn as 80 cells of `▄` in the panel colour

#### Scenario: Same height in both states

- **WHEN** the prompt box is drawn with the autocomplete menu open and again with it closed, at the same input
- **THEN** both drawings have the same number of rows, and the rows below the top row are identical

#### Scenario: Full width at narrow widths

- **WHEN** the prompt box is drawn at 20 columns while the autocomplete menu is open
- **THEN** the top row is 20 cells of `│`
