## ADDED Requirements

### Requirement: A toast is a small bordered frame like a modal

The system SHALL draw each toast as a small bordered frame in the modal's style: the variant name (`info`, `success`, `warning`, or `error`) as the title on the top border, coloured in the variant colour, the message inside the frame, and the variant colour on the border; the frame has no filled background. This supersedes the filled variant toast of the toast-style change.

#### Scenario: Error toast

- **WHEN** an error toast is shown
- **THEN** a bordered frame appears one row down at the top right, with `error` on its top border in the error colour and the message inside

#### Scenario: No fill

- **WHEN** any toast is shown
- **THEN** the frame's inside has the window background, not a variant fill
