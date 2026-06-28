use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Sparkline},
    Frame,
};

use crate::app::App;

pub fn draw_cpu(f: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let cpu = &app.data.cpu;

    let block = Block::default()
        .title(Line::from(vec![
            Span::styled(" CPU ", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{:.1}% ", cpu.global_usage),
                Style::default().fg(t.cpu_color(cpu.global_usage)),
            ),
            Span::styled(
                format!("│ {} cores │ {}", cpu.cores.len(), &cpu.brand),
                Style::default().fg(t.muted),
            ),
        ]))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.border))
        .style(Style::default().bg(t.bg));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    let spark_height = (inner.height / 3).max(3).min(8);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(spark_height),
            Constraint::Min(0),
        ])
        .split(inner);

    let history = cpu.global_history_u64();
    let sparkline = Sparkline::default()
        .data(&history)
        .max(100)
        .style(Style::default().fg(t.cpu_color(cpu.global_usage)).bg(t.bg));
    f.render_widget(sparkline, chunks[0]);

    let core_area = chunks[1];
    if core_area.height == 0 || cpu.cores.is_empty() {
        return;
    }

    let cols = if core_area.width >= 80 { 4 } else if core_area.width >= 50 { 2 } else { 1 };
    let rows = (cpu.cores.len() + cols - 1) / cols;
    let row_height = (core_area.height as usize / rows.max(1)).max(1) as u16;

    let col_constraints: Vec<Constraint> = (0..cols)
        .map(|_| Constraint::Ratio(1, cols as u32))
        .collect();

    let col_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(col_constraints)
        .split(core_area);

    for col in 0..cols {
        let row_constraints: Vec<Constraint> = (0..rows)
            .map(|_| Constraint::Length(row_height))
            .collect();
        let row_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints(row_constraints)
            .split(col_chunks[col]);

        for row in 0..rows {
            let idx = row * cols + col;
            if idx >= cpu.cores.len() {
                break;
            }
            if row >= row_chunks.len() {
                break;
            }
            let core = &cpu.cores[idx];
            let area = row_chunks[row];
            if area.height == 0 || area.width < 10 {
                continue;
            }

            let color = t.cpu_color(core.usage);
            let label = format!(
                " C{:>2} {:>5.1}% {}MHz ",
                idx,
                core.usage,
                core.frequency_mhz,
            );

            let gauge = Gauge::default()
                .gauge_style(Style::default().fg(color).bg(t.bg))
                .label(label)
                .ratio((core.usage / 100.0).clamp(0.0, 1.0));
            f.render_widget(gauge, area);
        }
    }
}
