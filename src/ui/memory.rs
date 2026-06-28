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

    let ram_pct = mem.ram_pct();
    let swap_pct = mem.swap_pct();

    let block = Block::default()
        .title(Line::from(vec![
            Span::styled(" Memory ", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{}/{}", format_bytes(mem.used), format_bytes(mem.total)),
                Style::default().fg(t.mem_color),
            ),
            Span::styled(
                format!(" ┃ Swap {}/{}", format_bytes(mem.used_swap), format_bytes(mem.total_swap)),
                Style::default().fg(t.muted),
            ),
        ]))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.border))
        .style(Style::default().bg(t.bg));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height < 2 {
        return;
    }

    let spark_h = (inner.height / 3).clamp(2, 5);
    let gauges_h = inner.height.saturating_sub(spark_h + 1);

    let vsplit = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(gauges_h.max(2)),
            Constraint::Length(1),
            Constraint::Length(spark_h),
        ])
        .split(inner);

    let gauge_split = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)])
        .split(vsplit[0]);

    let ram_label = format!(" RAM  {}/{} ", format_bytes(mem.used), format_bytes(mem.total));
    let ram_gauge = Gauge::default()
        .gauge_style(Style::default().fg(t.mem_color).bg(t.bg))
        .label(ram_label)
        .ratio((ram_pct as f64 / 100.0).clamp(0.0, 1.0));
    f.render_widget(ram_gauge, gauge_split[0]);

    let swap_label = format!(" Swap {}/{} ", format_bytes(mem.used_swap), format_bytes(mem.total_swap));
    let swap_gauge = Gauge::default()
        .gauge_style(Style::default().fg(t.swap_color).bg(t.bg))
        .label(swap_label)
        .ratio((swap_pct as f64 / 100.0).clamp(0.0, 1.0));
    f.render_widget(swap_gauge, gauge_split[1]);

    let info = Line::from(vec![
        Span::styled(" Free: ", Style::default().fg(t.muted)),
        Span::styled(format_bytes(mem.free), Style::default().fg(t.fg)),
        Span::styled("  Cached: ", Style::default().fg(t.muted)),
        Span::styled(format_bytes(mem.cached), Style::default().fg(t.fg)),
    ]);
    use ratatui::widgets::Paragraph;
    f.render_widget(Paragraph::new(info), vsplit[1]);

    let history: Vec<u64> = mem.ram_history.iter().cloned().collect();
    let spark = Sparkline::default()
        .data(&history)
        .max(100)
        .style(Style::default().fg(t.mem_color).bg(t.bg));
    f.render_widget(spark, vsplit[2]);
}
