# Design: per-theme warning colour

## Context

`src/theme.rs` defines the warning slot as a constant, `WARNING`, which `Theme::rgb` returns for every theme. The
colour is `#e0af68`. The contrast ratios of that colour, against each theme's window background (`Slot::Background`)
and its Select highlight (`Slot::Select`), are:

| Theme | Window | Select | Warning on window | Warning on Select |
| --- | --- | --- | --- | --- |
| default | `#1a1c22` | `#24324a` | 8.52 | 6.44 |
| default-light | `#ffffff` | `#ddf4ff` | 2.00 | 1.76 |
| solarized-dark | `#002b36` | `#073642` | 7.51 | 6.50 |
| solarized-light | `#ffffff` | `#eee8d5` | 2.00 | 1.63 |
| gruvbox-dark | `#282828` | `#3c3836` | 7.37 | 5.80 |
| gruvbox-light | `#ffffff` | `#ebdbb2` | 2.00 | 1.46 |
| catppuccin-mocha | `#1e1e2e` | `#313244` | 8.20 | 6.29 |
| catppuccin-latte | `#ffffff` | `#ccd0da` | 2.00 | 1.30 |
| tokyo-night | `#1a1b26` | `#283457` | 8.55 | 6.11 |
| nord | `#2e3440` | `#3b4252` | 6.25 | 5.03 |

The four light themes fail. The dark themes pass, so their values do not change.

## Decision

Each theme gets a `warning` colour as a thirteenth entry of its colour table. `Slot::Warning` then reads the active
theme's entry like every other slot, and the shared constant is removed. Each light theme gets a darker amber. Each
value is the lightest colour, in the amber hue, that reaches 4.5:1 on both the window and the Select highlight. The
dark themes keep `#e0af68`.

## Per-theme values

| Theme | Warning | Hue | On window | On Select | Change |
| --- | --- | --- | --- | --- | --- |
| default | `#e0af68` | 35.5 | 8.52 | 6.44 | none |
| default-light | `#995b00` | 35.7 | 5.45 | 4.79 | changed |
| solarized-dark | `#e0af68` | 35.5 | 7.51 | 6.50 | none |
| solarized-light | `#965900` | 35.6 | 5.64 | 4.60 | changed |
| gruvbox-dark | `#e0af68` | 35.5 | 7.37 | 5.80 | none |
| gruvbox-light | `#734400` | 35.5 | 8.22 | 5.99 | changed |
| catppuccin-mocha | `#e0af68` | 35.5 | 8.20 | 6.29 | none |
| catppuccin-latte | `#4f2f00` | 35.7 | 12.08 | 7.82 | changed |
| tokyo-night | `#e0af68` | 35.5 | 8.55 | 6.11 | none |
| nord | `#e0af68` | 35.5 | 6.25 | 5.03 | none |
| mono | none | — | — | — | not checked; no colour |

The light values keep the original hue, 35.5 degrees, and the original saturation is raised to full. A value with the
original saturation at 4.5:1 would be a muddy brown. The full saturation keeps it recognisably amber.

## Limits

The contrast figures above use the 24-bit colours. In a 256-colour terminal the value is quantised to the xterm cube:

| Theme | 256-colour value | Hue | On window | On Select |
| --- | --- | --- | --- | --- |
| default-light | `#875f00` | 42 | 5.73 | 5.03 |
| solarized-light | `#875f00` | 42 | 5.73 | 4.67 |
| gruvbox-light | `#5f5f00` | 60 | 6.72 | 4.90 |
| catppuccin-latte | `#5f0000` | 0 | 14.13 | 9.15 |

For `gruvbox-light` the quantised colour is olive, and for `catppuccin-latte` it is dark red. Neither is amber. No
value in the amber hue passes both the 24-bit and the 256-colour check for those two themes, because the cube is too
coarse on their Select colours. The change keeps the 24-bit gate, which is the one the requirement states, and
records this limit. A later change may pick a 256-colour-aware value for those two themes.

## Tests

- `every_warning_colour_reads_on_the_window_and_the_highlight`: every theme but `mono` reaches 4.5:1 on its window and
  on its Select highlight, at 24-bit colour. It fails before the change for the four light themes.
- `every_warning_colour_is_amber`: every theme but `mono` has a warning hue between 30 and 42 degrees. It passes before
  the change, and it guards the new values.

## Expected size

The change adds ten 3-byte colour entries and removes one 3-byte constant, so the binary grows by at most 64 bytes.
`./scripts/size.sh` reports the measured size after the build.

## Real-terminal check

Pending. The real-terminal check (task 3.4) is not yet run, and this section will record its result.
