use ratatui::{
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::app::App;

pub fn draw_footer(f: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();

    let keys: &[(&str, &str)] = &[
        ("q", "quit"),
        ("h", "help"),
        ("t", "theme"),
        ("/", "search"),
        ("c/m/p/n", "sort"),
        ("k/K", "kill"),
        ("Tab", "panel"),
        ("1-7", "jump"),
    ];

    let mut spans = Vec::new();
    for (i, (key, label)) in keys.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled("  ", Style::default()));
        }
        spans.push(Span::styled(
            format!("[{}]", key),
            Style::default().fg(t.accent),
        ));
        spans.push(Span::styled(
            format!(" {}", label),
            Style::default().fg(t.muted),
        ));
    }

    let para = Paragraph::new(Line::from(spans)).style(Style::default().bg(t.header_bg));
    f.render_widget(para, area);
}
