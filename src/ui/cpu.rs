use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph, Sparkline},
    Frame,
};

use crate::app::App;

pub fn draw_cpu(f: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let cpu = &app.data.cpu;

    let global_color = t.cpu_color(cpu.global_usage);

    let block = Block::default()
        .title(Line::from(vec![
            Span::styled(" CPU ", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{:.1}%", cpu.global_usage),
                Style::default().fg(global_color).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" ┃ {} cores", cpu.cores.len()),
                Style::default().fg(t.muted),
            ),
            Span::styled(
                if !cpu.brand.is_empty() {
                    format!(" ┃ {}", &cpu.brand[..cpu.brand.len().min(30)])
                } else {
                    String::new()
                },
                Style::default().fg(t.muted),
            ),
        ]))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.border))
        .style(Style::default().bg(t.bg));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height < 2 || inner.width < 10 {
        return;
    }

    let spark_h = (inner.height / 3).clamp(2, 6);
    let core_h = inner.height.saturating_sub(spark_h);

    let vsplit = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(spark_h), Constraint::Min(core_h)])
        .split(inner);

    let history = cpu.global_history_u64();
    let sparkline = Sparkline::default()
        .data(&history)
        .max(100)
        .style(Style::default().fg(global_color).bg(t.bg));
    f.render_widget(sparkline, vsplit[0]);

    draw_cores(f, vsplit[1], app);
}

fn draw_cores(f: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let cpu = &app.data.cpu;

    if cpu.cores.is_empty() || area.height == 0 {
        return;
    }

    let cols: usize = if area.width >= 100 {
        4
    } else if area.width >= 60 {
        2
    } else {
        1
    };

    let rows = (cpu.cores.len() + cols - 1) / cols;
    let row_h = (area.height as usize / rows.max(1)).max(1) as u16;

    let col_constraints: Vec<Constraint> =
        (0..cols).map(|_| Constraint::Ratio(1, cols as u32)).collect();

    let col_areas = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(col_constraints)
        .split(area);

    for col in 0..cols {
        let col_area = col_areas[col];
        let row_constraints: Vec<Constraint> =
            (0..rows).map(|_| Constraint::Length(row_h)).collect();

        let row_areas = Layout::default()
            .direction(Direction::Vertical)
            .constraints(row_constraints)
            .split(col_area);

        for row in 0..rows {
            let idx = row * cols + col;
            if idx >= cpu.cores.len() || row >= row_areas.len() {
                break;
            }
            let core = &cpu.cores[idx];
            let cell = row_areas[row];
            if cell.height == 0 || cell.width < 8 {
                continue;
            }

            let color = t.cpu_color(core.usage);
            let freq_mhz = core.frequency_mhz;
            let label = if freq_mhz > 0 {
                format!(" C{:<2} {:>5.1}% {}MHz ", idx, core.usage, freq_mhz)
            } else {
                format!(" C{:<2} {:>5.1}% ", idx, core.usage)
            };

            let gauge = Gauge::default()
                .gauge_style(Style::default().fg(color).bg(t.bg))
                .label(label)
                .ratio((core.usage / 100.0).clamp(0.0, 1.0));
            f.render_widget(gauge, cell);
        }
    }
}
