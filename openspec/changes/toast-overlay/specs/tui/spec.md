## ADDED Requirements

### Requirement: Toasts draw as a top-right overlay with a variant colour

The system SHALL draw each toast as an overlay at the top right of the screen, SHALL colour its left border by its variant (`info`, `success`, `warning`, or `error`), and SHALL limit its width to 60 columns or the screen width less six, whichever is smaller.

#### Scenario: Success toast

- **WHEN** a success toast is shown
- **THEN** it appears at the top right with a left border in the success colour

#### Scenario: Narrow screen

- **WHEN** the screen is narrower than 66 columns
- **THEN** the toast is no wider than the screen width less six

### Requirement: One toast shows at a time and the rest queue

The system SHALL show one toast at a time, SHALL hold each later toast in a queue, and SHALL show the queued toasts in the order they were raised.

#### Scenario: Second toast waits

- **WHEN** two toasts are raised while one is showing
- **THEN** the second waits in the queue and shows after the first leaves

### Requirement: A toast stays for five seconds and dismisses on click

The system SHALL keep each toast for five seconds unless it is raised with another time, and SHALL dismiss it at once on a click. The system SHALL NOT pause the timer for the pointer, because the terminal modes in use do not report hover.

#### Scenario: Timer ends

- **WHEN** a toast has been showing for five seconds
- **THEN** it leaves and the next queued toast shows

#### Scenario: Click dismisses

- **WHEN** the user clicks a showing toast
- **THEN** it leaves at once and the next queued toast shows

### Requirement: A failed action raises an error toast

The system SHALL show a failed action as an `error` toast whose message is the error's text.

#### Scenario: Failed action

- **WHEN** an action fails with an error text
- **THEN** an error toast shows that text
