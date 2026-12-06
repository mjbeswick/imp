# State the app's aim in AGENTS.md

## Why

The project's goal, a lightweight, efficient clone of OpenCode for low-power devices, is not written down in the
agent instructions. Agents work without it, and they cannot weigh changes against cost.

## What Changes

- `AGENTS.md` gets an Aim section after its introduction. It states the goal, that OpenCode is for inspiration only
  (no copied code or text), and that every change is judged by binary size, idle CPU, and memory.

## Out of Scope

- Any change to the code, the specs, or the tooling.

## Impact

- Docs only: `AGENTS.md`. Marked `skip_specs: true`, so no spec delta is written.
