## ADDED Requirements

### Requirement: Each agent has its own colour

The system SHALL give each agent a colour for its composer bar, its footer name, and its agent picker row, SHALL read the colour from the agent's `color` setting when it is set, naming one of `accent`, `user`, `success`, `tool`, or `info`, SHALL otherwise give the agent the slot chosen by a fixed FNV-1a hash of its name, modulo five, and SHALL keep an agent's colour for the whole session.

#### Scenario: Yolo and shell drafts override the colour
- **WHEN** the live mode is `yolo`, or the input is a shell draft
- **THEN** the composer bar and the footer name use the fixed colours of the tui requirement "Yolo and the shell draft use fixed colours", not the agent's colour

#### Scenario: Setting a colour
- **WHEN** an agent's frontmatter sets `color: tool`
- **THEN** its composer bar and footer name use the theme's tool colour

#### Scenario: Default colour from the name
- **WHEN** an agent other than `build` and `plan` has no `color` setting
- **THEN** it takes one of the five colour names chosen by a fixed function of its name, so the same name always gets the same colour in every run, on every machine, and whatever other agents exist

#### Scenario: Default colour does not move with the list
- **WHEN** another agent is added or the list is reordered
- **THEN** every agent that has no `color` setting keeps its colour

#### Scenario: Unknown colour name
- **WHEN** an agent's `color` is not one of the five names
- **THEN** the agent takes its positional colour and the load reports the unknown name

#### Scenario: Switching keeps colours
- **WHEN** the user switches agents with Tab
- **THEN** each agent keeps its colour, and the bar and footer name change to the new agent's colour

### Requirement: Built-in agents have pinned colours

The system SHALL pin the built-in agent `build` to the `user` colour and `plan` to the `accent` colour when neither has a `color` setting, and SHALL let a `color` setting override the pin.

#### Scenario: Built-in agents keep their pinned colours
- **WHEN** the built-in `build` or `plan` agent has no `color` setting, or a file named `build` or `plan` has none
- **THEN** `build` takes the `user` slot, blue in the default theme, and `plan` takes the `accent` slot, amber, whatever other agents exist

#### Scenario: A user colour overrides the pin
- **WHEN** the `build` agent's frontmatter sets `color: tool`
- **THEN** its composer bar and footer name use the theme's tool colour, not the pinned blue
