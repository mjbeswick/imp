## ADDED Requirements

### Requirement: A user message is drawn in a half-cell box

The system SHALL draw each message the user types, shown in the transcript with its `>` prefix, inside a box with the same half-cell top and bottom edges as the prompt box, in the panel colour, with the text in the text colour, and SHALL keep the `>` prefix.

#### Scenario: Message box

- **WHEN** the user sends a message
- **THEN** its transcript row is inside a box with a half-cell top edge and a half-cell bottom edge

#### Scenario: Prefix kept

- **WHEN** the message is shown in the transcript
- **THEN** it still begins with the `>` prefix inside the box
