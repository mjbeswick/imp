## ADDED Requirements

### Requirement: The command menu draws its whole scroll window

The system SHALL draw the command menu with as many item rows as its scroll window holds for the current terminal height, SHALL make every selectable row visible when the selection moves through the window, and SHALL keep the scroll track on the rail.

#### Scenario: Selection past eight rows

- **WHEN** the terminal is 24 rows and the user moves the selection to the twelfth command
- **THEN** the menu shows that command highlighted, with the scroll track on the rail

#### Scenario: Short terminal

- **WHEN** the terminal has too few rows for the full window
- **THEN** the menu shows as many rows as fit, and the selection stays visible
