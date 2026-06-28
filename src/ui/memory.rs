use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Sparkline},
    Frame,
};

use crate::app::App;
use crate::data::memory::format_bytes;

pub fn draw_memory(f: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let mem = &app.data.mem;

    let block = Block::default()
        .title(Line::from(vec![
            Span::styled(" Memory ", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
        ]))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.border))
        .style(Style::default().bg(t.bg));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height < 2 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(inner);

    let ram_label = format!(
        " RAM  {}/{} ({:.0}%) ",
        format_bytes(mem.used),
        format_bytes(mem.total),
        mem.ram_pct()
    );
    let ram_gauge = Gauge::default()
        .gauge_style(Style::default().fg(t.mem_color).bg(t.bg))
        .label(ram_label)
        .ratio((mem.ram_pct() as f64 / 100.0).clamp(0.0, 1.0));
    if chunks[0].height > 0 {
        f.render_widget(ram_gauge, chunks[0]);
    }

    let ram_history: Vec<u64> = mem.ram_history.iter().cloned().collect();
    let ram_spark = Sparkline::default()
        .data(&ram_history)
        .max(100)
        .style(Style::default().fg(t.mem_color).bg(t.bg));
    if chunks[1].height > 0 {
        f.render_widget(ram_spark, chunks[1]);
    }

    if inner.height > 2 && chunks[2].height > 0 {
        let swap_label = format!(
            " Swap {}/{} ({:.0}%) ",
            format_bytes(mem.used_swap),
            format_bytes(mem.total_swap),
            mem.swap_pct()
        );
        let swap_gauge = Gauge::default()
            .gauge_style(Style::default().fg(t.swap_color).bg(t.bg))
            .label(swap_label)
            .ratio((mem.swap_pct() as f64 / 100.0).clamp(0.0, 1.0));
        f.render_widget(swap_gauge, chunks[2]);

        let swap_history: Vec<u64> = mem.swap_history.iter().cloned().collect();
        let swap_spark = Sparkline::default()
            .data(&swap_history)
            .max(100)
            .style(Style::default().fg(t.swap_color).bg(t.bg));
        if chunks[3].height > 0 {
            f.render_widget(swap_spark, chunks[3]);
        }
    }

    if inner.height > 5 && chunks[5].height > 0 {
        let info = Line::from(vec![
            Span::styled(" Free: ", Style::default().fg(t.muted)),
            Span::styled(format_bytes(mem.free), Style::default().fg(t.fg)),
            Span::styled("  Cached: ", Style::default().fg(t.muted)),
            Span::styled(format_bytes(mem.cached), Style::default().fg(t.fg)),
        ]);
        use ratatui::widgets::Paragraph;
        f.render_widget(Paragraph::new(info), chunks[5]);
    }
}
