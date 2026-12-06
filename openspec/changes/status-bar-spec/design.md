## Context

Read from `App::status_line` in `src/tui.rs` and a pty capture of the installed build (2026-12-06):
`~/src/imp      0 (0%) · deepseek-flash · normal · default · $0.00 · ctrl+p commands`.

## Decisions

- Describe the bar as built; change no behaviour. The left side (directory, goal, panes, turn state) is covered by
  other requirements and is only named here.
- Cost is computed only for the DeepSeek provider, where the price table applies; other providers show no cost.

## Size

No code change: 0 bytes.

## Test coverage (1.2)

Covered by existing tests in `src/tui/tests.rs`: `status_reports_tokens_and_cost`, `status_abbreviates_large_token_counts`,
`the_status_line_shows_the_context_percent_when_the_window_is_known`, `status_shows_the_served_model_when_it_differs`,
`status_sums_cost_across_turns`, `an_unknown_model_shows_tokens_but_no_cost`,
`the_status_bar_shows_tokens_with_share_and_cost_without_the_cache`. All pass. No new test needed.
