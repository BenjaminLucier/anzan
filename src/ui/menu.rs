//! The home screen: the kanji, then the settings in bordered panels that flow into as many columns
//! as fit.

#![expect(
    clippy::cast_possible_truncation,
    reason = "terminal layout and charts: sizes and counts far below u16::MAX"
)]

use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
    text::{Line, Span, Text},
    widgets::{Block, BorderType},
};

use super::{
    bitmap::{BigText, Scale},
    clock, kanji,
};
use crate::{
    app::{Item, Menu, Panel, available},
    config::Config,
    drill::Mode,
    theme::{ACCENT, GOOD, INFO, MARKER, MUTED, SELECTED, tui},
};

/// Width of every panel, borders included: room for the selection marker and the longest row,
/// "■ Long multiplication", with three columns of them in an 80-column terminal.
const PANEL_WIDTH: u16 = 26;

/// Most columns of panels to use, however wide the terminal.
const MAX_COLUMNS: u16 = 4;

pub fn render(menu: &Menu, config: &Config, frame: &mut Frame, area: Rect) {
    const FOOTER: u16 = 3; // a gap, the mode, the hints
    // Rows between the kanji and the panels, when there is room for both.
    const GAP: u16 = 2;
    let columns = arrange(area.width);
    let grid_height = columns.iter().map(|c| column_height(c)).max().unwrap_or(0);
    let title = BigText::bitmap(Some(kanji::anzan()), "暗算").scales(&[Scale::Small]);
    let title_height = title.height(area.as_size());
    let show_title = area.height >= grid_height + FOOTER + title_height + GAP;
    let [title_area, _, grid, _, about, hints] = Layout::vertical([
        Constraint::Length(if show_title { title_height } else { 0 }),
        Constraint::Length(if show_title { GAP } else { 0 }),
        Constraint::Length(grid_height),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .flex(Flex::Center)
    .areas(area);
    if show_title {
        frame.render_widget(&title, title_area);
        frame.buffer_mut().set_style(title_area, tui(ACCENT));
    }

    let width = PANEL_WIDTH * columns.len() as u16;
    let grid = grid.centered_horizontally(Constraint::Length(width.min(area.width)));
    let focused = menu.panel();
    for (i, column) in columns.iter().enumerate() {
        let mut y = grid.y;
        for &panel in column {
            let height = panel_height(panel);
            let rect = Rect::new(grid.x + i as u16 * PANEL_WIDTH, y, PANEL_WIDTH, height)
                .intersection(grid);
            render_panel(panel, menu, config, panel == focused, frame, rect);
            y += height;
        }
    }

    let mode = config.session.mode;
    let about_text = match mode {
        Mode::Custom => mode.description().to_owned(),
        m => format!(
            "{} {}, {}: {}",
            m.kanji(),
            m.label(),
            m.meaning(),
            m.description()
        ),
    };
    frame.render_widget(Line::from(about_text).style(tui(MUTED)).centered(), about);
    let hint = match focused {
        Panel::Mode => "↑↓ mode",
        Panel::Session => "↑↓ move · Space change",
        Panel::Group(_) => "↑↓ move · Space toggle · a all",
    };
    let hint = format!("←→ panel · {hint} · r reset · Enter start · d stats");
    frame.render_widget(Line::from(hint).style(tui(MUTED)).centered(), hints);
}

/// The panels in each column for a terminal `width` cells wide: modes and session first, then the
/// groups, in order, split over the other columns so that the tallest column is as short as it can
/// be.
fn arrange(width: u16) -> Vec<Vec<Panel>> {
    let n = usize::from((width / PANEL_WIDTH).clamp(1, MAX_COLUMNS));
    let panels: Vec<Panel> = Panel::all().collect();
    if n == 1 {
        return vec![panels];
    }
    let (first, groups) = panels.split_at(2);
    let mut columns = vec![first.to_vec()];
    columns.extend(split(groups, n - 1).into_iter().map(<[Panel]>::to_vec));
    columns
}

/// `panels` cut into at most `parts` runs, minimising the tallest. There are few enough panels to
/// try every way.
fn split(panels: &[Panel], parts: usize) -> Vec<&[Panel]> {
    if parts <= 1 || panels.len() <= 1 {
        return vec![panels];
    }
    (1..panels.len())
        .map(|cut| {
            let mut rest = split(&panels[cut..], parts - 1);
            rest.insert(0, &panels[..cut]);
            rest
        })
        .chain(std::iter::once(vec![panels]))
        .min_by_key(|runs| runs.iter().map(|r| column_height(r)).max().unwrap_or(0))
        .expect("at least one way")
}

fn panel_height(panel: Panel) -> u16 {
    panel.items().len() as u16 + 2
}

fn column_height(column: &[Panel]) -> u16 {
    column.iter().map(|&p| panel_height(p)).sum()
}

fn render_panel(
    panel: Panel,
    menu: &Menu,
    config: &Config,
    focused: bool,
    frame: &mut Frame,
    area: Rect,
) {
    let number = Panel::all().position(|p| p == panel).unwrap_or(0) + 1;
    let border = super::border(focused);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(border)
        .title(Line::from(format!(" [{number}] {} ", panel.title())).style(border));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let selected = focused.then(|| menu.selected(config));
    let lines: Vec<Line> = panel
        .items()
        .into_iter()
        .map(|item| item_line(item, config, selected == Some(item), inner.width))
        .collect();
    frame.render_widget(Text::from(lines), inner);
}

/// A panel's row for `item`, `width` cells wide with the marker's room taken off.
fn item_line(item: Item, config: &Config, selected: bool, width: u16) -> Line<'static> {
    let width = width.saturating_sub(MARKER.chars().count() as u16);
    let spans: Vec<Span> = match item {
        Item::Mode(mode) => {
            let current = config.session.mode == mode;
            let mark = if current { "●" } else { "○" };
            // Kanji are two cells wide; pad to the width of two of them.
            let kanji = format!("{:<w$}", mode.kanji(), w = 4 - mode.kanji().chars().count());
            let label = Span::from(mode.label().to_owned());
            if !available(mode, config) {
                // Listed, so that it can be found, but greyed out.
                let text = format!("○ {kanji} {} · off", mode.label());
                return row(vec![Span::from(text).style(tui(MUTED))], selected);
            }
            vec![
                Span::from(format!("{mark} ")).style(if current {
                    tui(ACCENT)
                } else {
                    tui(MUTED)
                }),
                Span::from(format!("{kanji} ")).style(tui(ACCENT)),
                if current {
                    label.style(tui(ACCENT).bold())
                } else {
                    label
                },
            ]
        }
        Item::Duration => setting("Duration", &clock(config.session.duration()), width),
        Item::Submit => setting("Submit", config.session.submit.name(), width),
        Item::Kind(kind) => {
            let on = config.problems.kinds.contains(&kind);
            let (mark, style) = if on {
                ("■", tui(GOOD))
            } else {
                ("□", tui(MUTED))
            };
            vec![
                Span::from(mark).style(style),
                Span::from(format!(" {}", kind.label())),
            ]
        }
    };
    row(spans, selected)
}

/// `spans` after the selection marker, or as many spaces, so that rows don't shift as the
/// selection moves.
fn row(spans: Vec<Span<'static>>, selected: bool) -> Line<'static> {
    if selected {
        let marker = Span::from(MARKER);
        Line::from_iter(std::iter::once(marker).chain(spans)).patch_style(tui(SELECTED))
    } else {
        let blank = Span::from(" ".repeat(MARKER.chars().count()));
        Line::from_iter(std::iter::once(blank).chain(spans))
    }
}

/// `label` on the left and `value` on the right of a row `width` wide. A value too long for the row
/// is cut short with an ellipsis, rather than running under the border.
fn setting(label: &str, value: &str, width: u16) -> Vec<Span<'static>> {
    // A space between the label and the value, and after the value.
    let room = usize::from(width).saturating_sub(2 + label.len());
    let value: String = if value.chars().count() > room {
        let kept = value.chars().take(room.saturating_sub(1));
        kept.chain(['…']).collect()
    } else {
        value.to_owned()
    };
    let pad = room.saturating_sub(value.chars().count());
    vec![
        Span::from(format!("{label}{} ", " ".repeat(pad))),
        Span::from(format!("{value} ")).style(tui(INFO)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_reflow_with_width() {
        assert_eq!(arrange(20).len(), 1);
        assert_eq!(arrange(PANEL_WIDTH * 3).len(), 3);
        assert_eq!(arrange(500).len(), MAX_COLUMNS as usize);
        for width in [20, 60, 90, 120, 500] {
            let columns = arrange(width);
            let order: Vec<Panel> = columns.into_iter().flatten().collect();
            assert_eq!(order, Panel::all().collect::<Vec<_>>(), "width {width}");
        }
    }

    #[test]
    fn settings_fill_their_row_and_no_more() {
        let text = |value: &str| -> String {
            let spans = setting("Submit", value, 22);
            spans.iter().map(|s| s.content.as_ref()).collect()
        };
        assert_eq!(text("auto"), "Submit           auto ");
        assert_eq!(text("a-very-long-setting-value"), "Submit a-very-long-s… ");
        for value in ["a", "enter", "a-very-long-setting-value"] {
            assert_eq!(text(value).chars().count(), 22, "{value}");
        }
    }

    #[test]
    fn selection_is_a_marker_that_shifts_nothing() {
        let text =
            |line: &Line| -> String { line.spans.iter().map(|s| s.content.as_ref()).collect() };
        let spans = || vec![Span::from("■ Addition")];
        let (selected, other) = (row(spans(), true), row(spans(), false));
        assert_eq!(text(&selected), "▸ ■ Addition");
        assert_eq!(text(&other), "  ■ Addition");
        assert_eq!(selected.width(), other.width());
        assert_eq!(selected.style, tui(SELECTED));
        assert_eq!(other.style, ratatui::style::Style::default());
    }

    #[test]
    fn longest_row_fits_a_panel() {
        let config = Config::default();
        for item in Panel::all().flat_map(Panel::items) {
            let line = item_line(item, &config, true, PANEL_WIDTH - 2);
            assert!(
                line.width() <= usize::from(PANEL_WIDTH - 2),
                "{item:?}: {line}"
            );
        }
    }

    #[test]
    fn columns_are_balanced() {
        let heights =
            |width| -> Vec<u16> { arrange(width).iter().map(|c| column_height(c)).collect() };
        assert_eq!(heights(PANEL_WIDTH * 4), [13, 13, 11, 10]);
        assert_eq!(heights(80), [13, 18, 16]);
    }
}
