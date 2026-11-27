## ADDED Requirements

### Requirement: Each theme has its own warning colour

The system SHALL give every theme its own warning colour, SHALL make that colour reach 4.5:1 contrast on the theme's window background and on its Select highlight background, and SHALL keep the warning colour in the amber hue of the shared warning colour.

#### Scenario: Light theme warning is readable

- **WHEN** a light theme such as `default-light` is active and the reasoning effort is shown in the warning colour
- **THEN** the warning colour reaches 4.5:1 on the white window and on the Select highlight of that theme

#### Scenario: Dark theme keeps its amber

- **WHEN** a dark theme such as `default` is active
- **THEN** the warning colour is that theme's own amber and reaches 4.5:1 on its window and its Select highlight

#### Scenario: Hue stays amber

- **WHEN** the warning colour of any theme is checked
- **THEN** its hue lies between 30 and 42 degrees, the amber range of the original warning colour

#### Scenario: Mono has no colour

- **WHEN** the `mono` theme is active
- **THEN** the warning colour is not checked, because that theme draws no colour
