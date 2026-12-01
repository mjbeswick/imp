## ADDED Requirements

### Requirement: The command menu lists commands alphabetically

The system SHALL list the commands in the `/` menu alphabetically, ignoring case, SHALL keep prefix matches before substring matches, and SHALL keep each group alphabetical.

#### Scenario: Full list
- **WHEN** the user types `/` alone
- **THEN** the first row is `/agent` and the rows are in alphabetical order

#### Scenario: Prefix group first
- **WHEN** the user types `/re`
- **THEN** the rows that start with `re` come first, in alphabetical order, followed by the other matches in alphabetical order
