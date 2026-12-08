## MODIFIED Requirements

### Requirement: Ctrl+O goes to the next waiting session

The system SHALL bring into view, on Ctrl+O, the session that has waited longest for the user, where a session waits from when an approval or question opens or a reply finishes out of view, SHALL count a reply as read once it has been in view, SHALL move an unanswered approval or question in view to the back of the queue without answering it, and SHALL say `nothing waiting` when the queue is empty.

#### Scenario: Oldest first
- **WHEN** session 2 replied, then session 3 asked for approval, and the user presses Ctrl+O in session 1
- **THEN** session 2 comes into view

#### Scenario: Dismiss by moving on
- **WHEN** the user presses Ctrl+O on a reply and then Ctrl+O again without typing
- **THEN** the reply counts as read and the next waiting session comes into view

#### Scenario: Approval kept
- **WHEN** the user presses Ctrl+O on an unanswered approval
- **THEN** the approval stays open, goes to the back of the queue, and the next waiting session comes into view

#### Scenario: Empty queue
- **WHEN** nothing waits and the user presses Ctrl+O
- **THEN** the view stays and the transcript says `nothing waiting`; `/next` is an unknown command
