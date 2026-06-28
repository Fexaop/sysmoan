use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::app::App;

const HELP_LINES: &[(&str, &str)] = &[
    ("q / Ctrl+C", "Quit"),
    ("h / ?", "Toggle help"),
    ("Tab / BackTab", "Cycle panels"),
    ("1-7", "Jump to panel (7=Temps)"),
    ("t", "Next color theme"),
    ("", ""),
    ("j / ↓", "Move down (processes)"),
    ("i / ↑", "Move up (processes)"),
    ("PgDn / PgUp", "Page scroll"),
    ("Home / End", "Jump top / bottom"),
    ("", ""),
    ("/", "Search processes"),
    ("Esc", "Close search/overlay"),
    ("", ""),
    ("c", "Sort by CPU"),
    ("m", "Sort by Memory"),
    ("p", "Sort by PID"),
    ("n", "Sort by Name"),
    ("s", "Reverse sort"),
    ("", ""),
    ("k", "Kill (SIGTERM)"),
    ("K", "Kill (SIGKILL)"),
    ("e", "Toggle process tree"),
];

pub fn draw_help(f: &mut Frame, app: &App) {
    let t = app.theme();
    let area = f.area();

    let w = 50u16.min(area.width.saturating_sub(4));
    let h = (HELP_LINES.len() as u16 + 4).min(area.height.saturating_sub(4));
    let x = (area.width.saturating_sub(w)) / 2;
    let y = (area.height.saturating_sub(h)) / 2;
    let popup = Rect { x, y, width: w, height: h };

    f.render_widget(Clear, popup);

    let block = Block::default()
        .title(Line::from(Span::styled(
            " Keyboard Shortcuts ",
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        )))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.accent))
        .style(Style::default().bg(t.header_bg));

    let inner = block.inner(popup);
    f.render_widget(block, popup);

    let lines: Vec<Line> = HELP_LINES
        .iter()
        .map(|(key, desc)| {
            if key.is_empty() {
                Line::from("")
            } else {
                Line::from(vec![
                    Span::styled(
                        format!("  {:18}", key),
                        Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(*desc, Style::default().fg(t.fg)),
                ])
            }
        })
        .collect();

    let para = Paragraph::new(lines).style(Style::default().bg(t.header_bg));
    f.render_widget(para, inner);
}
