## ADDED Requirements

### Requirement: The model picker's selected row has no left border

The system SHALL draw the selected row of the model picker with its highlight across the full width and without the left accent bar, and SHALL keep the current-model marker and the other rows unchanged.

#### Scenario: Selected model

- **WHEN** the model picker is open and a model is selected
- **THEN** the selected row is highlighted across its full width with no left accent bar

#### Scenario: Other pickers unchanged

- **WHEN** a picker other than the model picker is open
- **THEN** its selected row keeps its left accent bar
