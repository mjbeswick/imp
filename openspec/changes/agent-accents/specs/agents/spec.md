## ADDED Requirements

### Requirement: Each agent has its own colour

The system SHALL give each agent a colour for its composer bar, its footer name, and its agent picker row, SHALL read the colour from the agent's `color` setting when it is set, naming one of `accent`, `user`, `success`, `tool`, or `info`, SHALL otherwise give the agent the slot at its position in the agent list modulo five, and SHALL keep an agent's colour for the whole session.

#### Scenario: Setting a colour
- **WHEN** an agent's frontmatter sets `color: tool`
- **THEN** its composer bar and footer name use the theme's tool colour

#### Scenario: Default colours by position
- **WHEN** three agents have no `color` setting
- **THEN** they take the accent, user, and success colours in list order

#### Scenario: Unknown colour name
- **WHEN** an agent's `color` is not one of the five names
- **THEN** the agent takes its positional colour and the load reports the unknown name

#### Scenario: Switching keeps colours
- **WHEN** the user switches agents with Tab
- **THEN** each agent keeps its colour, and the bar and footer name change to the new agent's colour
