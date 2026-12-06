
## Every picker (2026-12-06)

Merged from picker-one-line. The wrap branch and its `more`/`wrap` parameters are gone: every picker row is one line, cut with `…`. Size 1139424 bytes (-16). `cargo test` green; `agent::tests::the_confirmation_wait_is_not_charged_to_the_tool` failed once under load and passes alone (timing, unrelated).
