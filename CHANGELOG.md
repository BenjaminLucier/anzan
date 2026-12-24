# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
## [0.4.0](https://github.com/BenjaminLucier/anzan/compare/v0.3.1...v0.4.0) - 2026-12-24

### Added

- Take settings from environment variables ([#35](https://github.com/BenjaminLucier/anzan/pull/35))

### Fixed

- Keep the answer saved after a line was cut short ([#21](https://github.com/BenjaminLucier/anzan/pull/21))
- Skip a damaged history line that is not UTF-8 ([#22](https://github.com/BenjaminLucier/anzan/pull/22))
- Date answers correctly after the computer sleeps ([#23](https://github.com/BenjaminLucier/anzan/pull/23))
- Never let an export empty the history or an earlier export ([#24](https://github.com/BenjaminLucier/anzan/pull/24))
- Say so when there is no terminal to practise in ([#25](https://github.com/BenjaminLucier/anzan/pull/25))
- Accept a leading plus sign in answers ([#26](https://github.com/BenjaminLucier/anzan/pull/26))
- Accept any history window without a panic ([#27](https://github.com/BenjaminLucier/anzan/pull/27))
- Record a session of any length without a panic ([#28](https://github.com/BenjaminLucier/anzan/pull/28))
- Refuse a fraction where the question asks for a decimal ([#36](https://github.com/BenjaminLucier/anzan/pull/36))

### Documentation

- Say exactly which approximate answers count ([#33](https://github.com/BenjaminLucier/anzan/pull/33))

## [0.3.1](https://github.com/BenjaminLucier/anzan/compare/v0.3.0...v0.3.1) - 2026-12-12

### Added

- Blue accent and a marker for the selection ([#16](https://github.com/BenjaminLucier/anzan/pull/16))

## [0.3.0](https://github.com/BenjaminLucier/anzan/compare/v0.2.0...v0.3.0) - 2026-12-12

### Added

- **Breaking:** Colours come from the terminal's own scheme ([#14](https://github.com/BenjaminLucier/anzan/pull/14))


### Changed

- Anzan draws in the terminal's own colours, so the terminal's colour scheme
  is its theme. `NO_COLOR` turns colours off.
- The `question` setting moved from `[theme]` to a new `[display]` section.
  A `question` left under `[theme]` still applies.
- Help and error messages are coloured from the same roles; errors print as
  `error: ...` on stderr.

### Removed

- Colour themes: the bundled palettes (Catppuccin, Dracula, Rosé Pine,
  Solarized), base16 schemes in a `themes` folder, the `anzan themes`
  command, `t` to cycle themes, and the background detection behind
  `name = "auto"`. An existing `[theme]` section still loads, and its
  `name`, `light` and `dark` keys are ignored.

## [0.2.0](https://github.com/BenjaminLucier/anzan/compare/v0.1.1...v0.2.0) - 2026-11-13

### Added

- Progress over time in the statistics dashboard: a weekly chart of your
  overall effort in the summary, median seconds per week for each kind, and
  effort per week for each weak spot.
- `ANZAN_SEED` makes a session ask the same questions every time.

### Documentation

- Screenshots and a demo in the README, recorded with VHS from generated
  history in Catppuccin Mocha and Latte.

## [0.1.1](https://github.com/BenjaminLucier/anzan/compare/v0.1.0...v0.1.1) - 2026-11-13

### Fixed

- Download the right checksum file in the Windows install script

## [0.1.0](https://github.com/BenjaminLucier/anzan/releases/tag/v0.1.0) - 2026-11-13

The first release.

### Added

- Timed sessions of arithmetic, powers and roots, number theory, fractions
  and percentages, finance and probability, each kind with configurable
  ranges.
- Practice modes that draw fresh, similar or past questions and focus on
  weak spots: Jiyū, Kaizen, Keiko, Fukushū, Oni, Rakushō, and a custom mode.
- Answers checked as they are typed, or on Enter, accepting fractions,
  decimals, percentages and other natural forms.
- A history of every answer and session, kept as JSON lines and exportable
  as CSV.
- A statistics dashboard: score trends, response times, times-table and
  activity heatmaps, sessions, and weak spots down to the skills behind them.
- Colour themes that follow a light or dark terminal, the bundled Catppuccin,
  Dracula, Rosé Pine and Solarized palettes, and any base16 or base24 scheme.
- A configuration file layered under command-line flags and menu changes.
