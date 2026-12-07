## ADDED Requirements

### Requirement: A Background modal lists running agents and jobs

The system SHALL open a Background modal, from `/background` and from the running count in the status row, listing every running child agent and background job, each with its name, its current step, its elapsed time, and its last output line, and SHALL show an empty state when nothing is running.

#### Scenario: Open from the status row

- **WHEN** a child agent and a background job are running and the user clicks the running count in the status row
- **THEN** the Background modal lists both, each with its name, current step, elapsed time, and last output line

#### Scenario: Nothing running

- **WHEN** nothing is running and the user runs `/background`
- **THEN** the modal says that nothing is running

### Requirement: Enter opens an agent's transcript or a job's log

The system SHALL open the child agent's transcript when Enter is pressed on an agent row, and the job's log when Enter is pressed on a job row, and SHALL return to the Background modal on Escape.

#### Scenario: Open an agent

- **WHEN** the user presses Enter on a child agent row
- **THEN** that agent's transcript opens, and Escape returns to the Background modal

#### Scenario: Open a job

- **WHEN** the user presses Enter on a job row
- **THEN** that job's log opens, and Escape returns to the Background modal

### Requirement: The Background list updates as work runs

The system SHALL update the Background modal while it is open, so each row's step, elapsed time, and last output line stay current, and SHALL drop a row when its agent or job ends.

#### Scenario: Row ends

- **WHEN** a job finishes while the modal is open
- **THEN** its row is removed and the count in the status row drops by one
