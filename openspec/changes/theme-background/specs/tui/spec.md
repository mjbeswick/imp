## ADDED Requirements

### Requirement: The panel follows the theme

The system SHALL fill the composer box, the menus, and the status area with a panel colour taken from the active theme, SHALL make the panel a slightly lighter shade of the theme's background for dark themes and a slightly darker shade for light themes, and SHALL NOT use one fixed colour in every theme.

#### Scenario: Light theme panel

- **WHEN** the `default-light` theme is active
- **THEN** the composer box is filled with a shade darker than white, not with the dark grey

#### Scenario: Dark theme panel

- **WHEN** the `default` theme is active
- **THEN** the composer box is filled with the theme's panel colour, a shade of its own dark background

### Requirement: Text reads in every theme

The system SHALL keep every text colour of every theme at 4.5:1 contrast or better on the window background and on the highlight background, SHALL leave the border colour out of that check, and SHALL keep each theme's hue when a token changes.

#### Scenario: Failing token darkened

- **WHEN** a text colour fails 4.5:1 on the highlight background in a light theme
- **THEN** the token is darkened until it passes, and the theme keeps its hue

#### Scenario: Border excluded

- **WHEN** the contrast check runs for a theme
- **THEN** the border colour is not checked, because it is a rule colour
