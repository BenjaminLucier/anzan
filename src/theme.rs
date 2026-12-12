//! The theme: named roles in the terminal's own colours.
//!
//! Code names a role, never a colour. Only the named ANSI colours and effects appear here, so the
//! user's colour scheme decides how they look: there are no palettes to choose from and no
//! background to detect. anstream strips them from line output when it isn't a terminal or
//! `NO_COLOR` is set, and [`tui`] drops the colours from the full-screen interface under
//! `NO_COLOR`.

use anstyle::{AnsiColor, Style};

/// The thing that matters on screen: the title, the current mode, keys in the help. Blue, not
/// magenta: many schemes make magenta a loud pink.
pub const ACCENT: Style = AnsiColor::Blue.on_default();
/// Passed, done: the score, a right answer, a day practised.
pub const GOOD: Style = AnsiColor::Green.on_default();
/// Needs a look: a skip, a weak spot, a new best.
pub const WARN: Style = AnsiColor::Yellow.on_default();
/// Failed, and an error's prefix: a wrong answer, the clock running out.
pub const BAD: Style = AnsiColor::Red.on_default().bold();
/// A path, a setting's value, a chart's line.
pub const INFO: Style = AnsiColor::Cyan.on_default();
/// Secondary text, borders, hints. Dim, never `BrightBlack`.
pub const MUTED: Style = Style::new().dimmed();
/// Headings, table headers and the question itself.
pub const HEADING: Style = Style::new().bold();
/// The selected row or item, after [`MARKER`]. Never reverse video or a background.
pub const SELECTED: Style = ACCENT.bold();
/// Before the selected row; other rows get as many spaces, so nothing shifts as it moves.
pub const MARKER: &str = "▸ ";

/// The digit heatmap's five steps, from easier than average, through average, to harder. The
/// legend beside it names the ends, so the colours never carry the meaning alone.
pub const HEAT: [Style; 5] = [GOOD, GOOD.dimmed(), MUTED, WARN, BAD];

/// `text` in `style`, for `format!`.
pub fn paint(style: Style, text: impl std::fmt::Display) -> String {
    format!("{style}{text}{style:#}")
}

// --- clap ---------------------------------------------------------------------------------------

/// Help and error colours: `#[command(styles = theme::clap_styles())]`.
pub const fn clap_styles() -> clap::builder::Styles {
    clap::builder::Styles::styled()
        .header(HEADING.underline())
        .usage(HEADING.underline())
        .literal(ACCENT.bold())
        .placeholder(INFO)
        .error(BAD)
        .valid(GOOD)
        .invalid(WARN)
        .context(MUTED)
        .context_value(INFO)
}

// --- ratatui (full-screen interfaces) -----------------------------------------------------------

/// A role as a ratatui style. Under `NO_COLOR` only the effects are kept: anstream never sees a
/// ratatui frame.
pub fn tui(style: Style) -> ratatui::style::Style {
    let style = if no_color() {
        style.fg_color(None).bg_color(None)
    } else {
        style
    };
    ratatui::style::Style::from(style)
}

/// <https://no-color.org>: set and not empty.
fn no_color() -> bool {
    static NO_COLOR: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty())
    });
    *NO_COLOR
}

#[cfg(test)]
mod tests {
    use ratatui::style::{Color, Modifier};

    use super::*;

    #[test]
    fn roles_are_named_colours_and_effects() {
        assert_eq!(tui(SELECTED).add_modifier, Modifier::BOLD);
        assert_eq!(tui(SELECTED).fg, Some(Color::Blue));
        assert_eq!(tui(MUTED).add_modifier, Modifier::DIM);
        for style in [ACCENT, GOOD, WARN, BAD, INFO, MUTED, HEADING, SELECTED]
            .into_iter()
            .chain(HEAT)
        {
            let style = ratatui::style::Style::from(style);
            assert_eq!(style.bg, None, "no backgrounds");
            assert!(
                (Modifier::BOLD | Modifier::DIM).contains(style.add_modifier),
                "only bold and dim, so no reverse video: {style:?}"
            );
            let named = [
                Color::Red,
                Color::Green,
                Color::Yellow,
                Color::Blue,
                Color::Magenta,
                Color::Cyan,
            ];
            assert!(
                style.fg.is_none_or(|fg| named.contains(&fg)),
                "only the named colours: {style:?}"
            );
        }
    }

    #[test]
    fn heat_steps_differ() {
        for pair in HEAT.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
    }
}
