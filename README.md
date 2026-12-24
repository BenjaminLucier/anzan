# Anzan 暗算

[![CI](https://github.com/BenjaminLucier/anzan/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/anzan/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/anzan.svg)](https://crates.io/crates/anzan)
[![GitHub release](https://img.shields.io/github/v/release/BenjaminLucier/anzan)](https://github.com/BenjaminLucier/anzan/releases/latest)
[![MSRV](https://img.shields.io/crates/msrv/anzan)](https://blog.rust-lang.org/releases/)
[![License](https://img.shields.io/crates/l/anzan.svg)](#license)

A terminal trainer for mental math.

Anzan asks a stream of questions against the clock: arithmetic, powers and
roots, number theory, fractions and percentages, and finance. Every answer
is saved. The history powers a statistics dashboard, and practice modes that
find your weak spots and work on them.

![A session: answering questions as they are typed, then the statistics](https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/demo.gif)

## The name

**暗算** (*anzan*) is Japanese for mental calculation. 暗 (*an*) means "dark"
or "unseen", and 算 (*san*) means "to calculate": arithmetic done without
anything written down. The word is best known from soroban (abacus) training,
where advanced students drop the physical abacus and move its beads in their
heads, adding long columns of numbers in seconds.

The practice modes take their names from Japanese too; see [Modes](#modes).

## Install

**macOS and Linux**, with [Homebrew](https://brew.sh):

```sh
brew install BenjaminLucier/tap/anzan
```

**Windows**, in PowerShell:

```powershell
irm https://github.com/BenjaminLucier/anzan/releases/latest/download/install.ps1 | iex
```

This installs to `%LOCALAPPDATA%\Programs\anzan` and adds that folder to
your PATH. Set `ANZAN_VERSION` first for a particular version.

**With Rust**, from [crates.io](https://crates.io/crates/anzan). Rust 1.88
or later is needed to build it:

```sh
cargo install --locked anzan
```

or, with [cargo-binstall](https://github.com/cargo-bins/cargo-binstall), to
download a prebuilt binary instead of compiling:

```sh
cargo binstall anzan
```

**By hand:** every [release](https://github.com/BenjaminLucier/anzan/releases)
has archives for macOS, Linux and Windows on x86_64 and ARM64, with SHA-256
checksums and [build attestations](https://docs.github.com/en/actions/security-for-github-actions/using-artifact-attestations)
(`gh attestation verify <file> --repo BenjaminLucier/anzan`).

From a checkout of this repository: `cargo install --locked --path .`.

## Use

Run `anzan` to open the menu: a panel of practice modes, one for the
session's length and submit mode, and one for each group of problems.
Choose what to practise, then press Enter.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/light/menu.png">
  <img alt="The menu: practice modes, session settings and groups of problems" src="https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/dark/menu.png">
</picture>

| Key              | Menu                        | Practice     | Dashboard          |
|------------------|-----------------------------|--------------|--------------------|
| ← → or h l, Tab  | switch panel                |              | switch list        |
| ↑ ↓ or j k       | move; in Mode, choose mode  |              | select             |
| 1–8              | jump to a panel             |              | jump to a list     |
| Space            | toggle or change            |              |                    |
| a                | toggle the whole group      |              |                    |
| Enter            | start                       | submit       |                    |
| Tab              |                             | skip         |                    |
| PgUp PgDn, J K   |                             |              | scroll details     |
| d                | open the dashboard          |              |                    |
| r                | undo changes made here      |              |                    |
| X                |                             |              | delete all history |
| ?                | key help                    |              | key help           |
| Esc              | quit                        | back to menu | back to menu       |

Any flag starts a session straight away, skipping the menu. The flags stay
in effect afterwards, so when time is up you land in the menu with the same
settings:

```sh
anzan --duration 60 --kinds mul,div
anzan --mode oni -k add,sub,mul,div
anzan --submit enter
```

### Answering

With `submit = "auto"`, the default, a correct answer moves on as soon as it
is typed; there is no need to press Enter. A wrong answer is never final,
only slow, though Enter submits one on purpose. With `submit = "enter"`,
nothing counts until Enter, so wrong answers count as wrong. After a miss or
a skip, the question and its answer appear under the box.

Answers can be written however is natural:

- Numbers: `0.125`, `.125` and `1/8` are all the same. `$`, `%`, `≈` and a
  leading `+` are ignored, and so are thousands separators.
- Decimals, when asked for: `0.125`, not `1/8`.
- Fractions, when asked for: in lowest terms, such as `3/8`.
- Yes or no: `y` or `n`, which also submits straight away.
- Prime factors: in any order, as `2 2 2 3`, `2*2*2*3` or `2^3 3`.
- Approximations, such as square roots: to the places asked, with the last
  place rounded up or down, so `7.07` and `7.08` are both right for √50.
  Compound growth may be 0.5% off, and doubling times 5%.

## Problems

<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/light/questions.png">
  <img alt="Four questions: 7 × 47, 7/17 as a percentage, the square root of 668, and 28 squared" src="https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/dark/questions.png">
</picture>

| Group                     | Kind (`--kinds` name)                                                    |
|---------------------------|--------------------------------------------------------------------------|
| Arithmetic                | `add`, `sub`, `mul`, `div`, `long_mul`                                   |
| Powers and roots          | `square`, `cube`, `power_of_two`, `sqrt` (to two places)                 |
| Number theory             | `divisible`, `prime`, `factorize`                                        |
| Fractions and percentages | `convert` (fraction ↔ decimal ↔ percent), `percent_of`, `percent_change`, `successive` (+20% then −10%) |
| Finance                   | `bps` (basis points), `compound` (growth over years), `rule_of_72` (doubling time) |
| Probability               | `dice` (two dice totalling n), `coins` (k heads in n flips), `expected_value` (of a bet) |

The default is the four basic operations: addition and subtraction up to
100 + 100, and multiplication and division up to 12 × 100.

Questions are written in your terminal's own font, with exponents as
superscripts, fractions stacked over a bar and roots under an overline.
The question itself is drawn large, twice the height of the text around
it, in a small pixel font made of octant block characters. Ghostty and
Kitty draw those characters themselves, so there it is automatic. Few
fonts have them yet (they arrived in Unicode 16), so elsewhere the
question is the size of everything else unless you set
`question = "large"` under `[display]`; `"plain"` turns it off everywhere.

## Modes

Every mode asks the same kinds of problem; they differ in which ones. All
but Jiyū learn from your history: each attempt is scored by how much slower
it was than your usual time for that kind and size of problem, so 12 × 97
is compared with other two-digit products rather than with 2 × 3, with
extra for misses, skips and backspaces. Those scores are averaged over
skills: a single question, a times-table fact, multiplying by 7, a number
of carries, a pair of last digits to add or subtract, or a question with a shortcut to spot, such as 47 × 53
(50² − 3²) or 16 × 35 (8 × 70).

| Mode               | Meaning     | Problems                                                 |
|--------------------|-------------|----------------------------------------------------------|
| **Jiyū** 自由      | freedom     | At random.                                               |
| **Kaizen** 改善    | improvement | At random, leaning gently toward weak spots.             |
| **Keiko** 稽古     | practice    | New problems built on your weak skills.                  |
| **Fukushū** 復習   | review      | Questions that gave you trouble, asked again.            |
| **Oni** 鬼         | demon       | Relentlessly on your weakest skills.                     |
| **Rakushō** 楽勝   | easy win    | Questions you know well, to warm up.                     |
| **Custom**         |             | Off until `source` or `focus` is set under `[drill]`.    |

With no history yet, every mode asks problems at random.

## Statistics

Press `d` on the menu or after a session. Lists run down the left, and the
right shows the details of whatever is selected:

<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/light/dashboard.png">
  <img alt="The dashboard's summary: score per session, practice per day, response times and effort per week" src="https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/dark/dashboard.png">
</picture>

- **Summary**: totals and your daily streak, with the score trend over
  sessions that asked the same questions the same way: the same length,
  mode, submit mode, kinds and ranges for those kinds (scores are only
  comparable then), which the chart's title names; practice per day over
  the past year; response time by percentile, over all time and the last
  week; and your effort week by week (see below).
- **Kinds**: accuracy and median time for each kind practised. Select one
  for its speed curve and its median seconds per week, titled with where
  you started and where you are now, and beneath them what each of its
  skills costs you in
  time (carrying twice, multiplying by 7, numbers ending in 8 or 9), its
  hardest questions, and a heatmap of the single-digit steps it is built
  on, running from easier than your average for that kind to harder:
  the times tables for multiplication and for division, each from its
  own answers, and the last digits for addition (7 + 8) and subtraction
  (5 − 8, which borrows).
- **Sessions**: every session, newest first. Select one to see each
  question asked, the answer, what you gave and how long it took.
- **Weak spots**: the questions and the skills that take you more effort
  than your average, worst first. A question is listed once it has been
  asked twice, and a skill once it has come up five times. Select one to
  see how its effort has gone week by week, every attempt behind it and,
  for a question with a shortcut, what the shortcut is.

Effort is how long answers took against your usual time for questions of
their kind and size, with misses and corrections counting against them,
as a multiple of your average: 2× is twice the usual effort, and a line
falling towards 1× is a weakness going away. Weekly charts leave out weeks
with only a few answers.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/light/dashboard-multiplication.png">
  <img alt="Multiplication: its speed curve, seconds per week, what takes time, and a times-table heatmap" src="https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/dark/dashboard-multiplication.png">
</picture>

<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/light/dashboard-weak-spot.png">
  <img alt="A weak spot: its effort week by week, and every attempt that used it" src="https://raw.githubusercontent.com/BenjaminLucier/anzan/main/docs/images/dark/dashboard-weak-spot.png">
</picture>

Times are compared only between problems of the same kind and size, and
by default only within the same submit mode, since pressing Enter takes
time of its own.

## Configuration

Settings live in `$XDG_CONFIG_HOME/anzan/config.toml` (usually
`~/.config/anzan/config.toml`, on macOS too). Every setting is optional.

```sh
anzan config init   # write a commented file holding every default
anzan config show   # print the settings in effect
anzan config path   # print where the file is read from
```

The file covers the session (length, submit mode, practice mode), the
ranges each kind of problem draws from, the custom mode, how attempts
are scored, and how large the question is drawn. Scoring is recomputed from the raw history every time, so
changing it rescores the past as well. Unknown keys are errors, so a typo
never goes unnoticed.

Any setting can also come from an environment variable: `ANZAN_`, the
section, two underscores and the key. It overrides the file, and
command-line flags override both. An unknown name is an error here too.

```sh
ANZAN_SESSION__DURATION=60 anzan
ANZAN_PROBLEMS__KINDS='[add,sub]' ANZAN_PROBLEMS__ADD_SUB__LHS='[10,99]' anzan
```

Changes made in the menu last until Anzan exits and are never written back;
r in the menu undoes them all.

## Colours

Anzan has no colour themes of its own. It draws with the terminal's named
colours (red, green, yellow, blue, cyan) and dim and bold, never a
background or reverse video: the selected row is bold blue after a ▸
marker. So your terminal's colour scheme, light or dark, is its theme. Set
[`NO_COLOR`](https://no-color.org) to turn colours off.

## History

Every answer is appended to `$XDG_DATA_HOME/anzan/attempts.jsonl` (usually
`~/.local/share/anzan`), and every session to `sessions.jsonl` beside it,
unless it was left before anything was answered or skipped:
one JSON object per line, easy to read with other tools. To export as CSV:

```sh
anzan export attempts > attempts.csv
anzan export sessions -o sessions.csv
```

To start over, press `X` (capital) in the dashboard. It says what will be
deleted and asks first; only `y` goes ahead, and both files are then
removed for good, so export first if you may want them back.

`ANZAN_CONFIG` and `ANZAN_DATA_DIR` override the two locations.

`ANZAN_SEED`, set to any whole number, makes the questions repeat: the
same seed asks the same questions in the same order, given the same
settings and history. Sessions are still recorded as usual.

## Inspiration

Anzan is inspired by [Zetamac](https://arithmetic.zetamac.com), the
minimal timed arithmetic game, and uses its settings as the defaults for basic
arithmetic.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in this project by you, as defined in the
Apache-2.0 license, shall be dual licensed as above, without any additional
terms or conditions.
