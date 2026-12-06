## MODIFIED Requirements

### Requirement: The status line reports tokens and cost

The system SHALL end the status bar with the estimated context tokens, with their whole-percent share of the context window, capped at 100, when the window is known, then the model name, the served model when it differs, the permission mode, even when `normal`, the reasoning effort or `default`, the cost of this process's messages, and `ctrl+p commands`. It SHALL refresh the figures after every request, SHALL NOT show the cache hit share, and SHALL omit a figure it cannot compute.

#### Scenario: Abbreviated tokens
- **WHEN** the estimated context is 3,400 tokens in a 128,000-token window
- **THEN** the status bar shows `3.4K (2%)`, the share rounded down, and a context of 1,200,000 in a 1,200,000 window shows `1.2M (100%)`

#### Scenario: Small counts stay exact
- **WHEN** the estimated context is 940 tokens in a 128,000-token window
- **THEN** the status bar shows `940 (0%)`

#### Scenario: Served model differs
- **WHEN** the configured model is `deepseek-flash` and a response reports `deepseek-flash-2026-11`
- **THEN** the status bar shows `deepseek-flash (deepseek-flash-2026-11)`

#### Scenario: Served model matches
- **WHEN** the response reports the same string as the configured model, or no response has arrived
- **THEN** the status bar shows the configured name alone

#### Scenario: Small cost
- **WHEN** the messages sent in this process cost 0.0014
- **THEN** the status bar shows `$0.001`

#### Scenario: Two-decimal cost
- **WHEN** the messages sent in this process cost 0.4246
- **THEN** the status bar shows `$0.42`

#### Scenario: Cost accumulates
- **WHEN** a second response costs 0.0531
- **THEN** the status bar shows the sum, `$0.48`, not the last response alone

#### Scenario: Mid-turn tokens
- **WHEN** a request finishes and the context is 7,700 tokens
- **THEN** the status bar shows `7.7K`, with its share when the window is known, before the turn ends

#### Scenario: Removed signals
- **WHEN** any frame is drawn
- **THEN** the status bar contains no cache percentage, and shows the permission mode even while it is `normal`

#### Scenario: Unknown model
- **WHEN** the configured model has no price entry, or the provider is not DeepSeek
- **THEN** the status bar shows token counts and no cost

#### Scenario: Idle bar
- **WHEN** a new session is idle in `~/src/imp` with model `deepseek-flash`, mode `normal` and no effort set
- **THEN** the status bar reads `~/src/imp` at the left and `0 (0%) · deepseek-flash · normal · default · $0.00 · ctrl+p commands` at the right
