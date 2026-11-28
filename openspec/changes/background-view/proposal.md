# A Background modal shows running agents and jobs

## Why

Child agents and background jobs run out of sight. The transcript shows one activity line for the current task, and
the status row shows a count. The user cannot see what each background agent or job is doing without opening it.

## What Changes

- A Background modal lists each running child agent and background job, with its name, current step, elapsed time,
  and last output line.
- It opens from `/background` and from the running count in the status row.
- Enter opens an agent's transcript or a job's log. Escape returns to the list.
- The list updates while it is open, and a finished row is removed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tui`: new requirements for the Background modal, its drill-in, and its live updates.

## Out of Scope

- Starting, stopping, or changing agents and jobs from the modal.
- The contents of an agent's transcript and a job's log, which already exist.

## Impact

- Code: a new picker kind in `src/tui.rs` for the Background list, the status row count, and the `/background` command.
- Data: the list reads the running child agents and jobs that the subagent and job code already track.
- Cost: the list refreshes only while it is open, on the existing event loop.
