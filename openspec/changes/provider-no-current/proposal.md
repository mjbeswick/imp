# Provider list shows state, not a current provider

## Why

The provider picker marks one row `current`, as if only one provider could be in use. Several providers can be
configured and active at once, so a single current provider is the wrong model. The row should show each provider's
state instead.

## What Changes

- The provider picker has no `current` marker and no `■` gutter mark.
- Each provider row shows its state: `active`, `off`, or `no key`.
- Other pickers keep the current-value marker.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `picker`: the current-value rule excludes the provider picker.
- `providers`: a new requirement that the provider list shows state, not a current marker.

## Out of Scope

- How a provider becomes active or off. That is the provider-toggles behaviour.
- The provider form.

## Impact

- Code: `provider_items` and `mark_current` in `src/tui.rs` for the provider picker, and their tests.
- Specs: `openspec/specs/picker/spec.md` through a MODIFIED requirement, and `openspec/specs/providers/spec.md` through an ADDED requirement, both in this change.
