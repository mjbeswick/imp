## ADDED Requirements

### Requirement: A user message is drawn in a half-cell box without a prefix

The system SHALL draw each message the user types inside a box with the same half-cell top and bottom edges as the prompt box, in the panel colour, with the text in the text colour, and SHALL NOT draw a `>` prefix before the message text.

#### Scenario: Message box

- **WHEN** the user sends a message
- **THEN** its transcript rows are inside a box with a half-cell top edge and a half-cell bottom edge

#### Scenario: No prefix

- **WHEN** the message is shown in the transcript
- **THEN** no `>` appears before the message text
