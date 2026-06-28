use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Sparkline, Paragraph},
    Frame,
};

use crate::app::App;
use crate::data::memory::{format_bytes, format_bytes_rate};

pub fn draw_disk(f: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let disk = &app.data.disk;

    let block = Block::default()
        .title(Line::from(vec![
            Span::styled(" Disk I/O ", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
        ]))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.border))
        .style(Style::default().bg(t.bg));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if disk.disks.is_empty() {
        f.render_widget(
            Paragraph::new(Span::styled(" No disks", Style::default().fg(t.muted))),
            inner,
        );
        return;
    }

    let disk_count = disk.disks.len().min(4);
    let per_disk = ((inner.height as usize) / disk_count).max(2) as u16;

    let constraints: Vec<Constraint> = (0..disk_count)
        .map(|_| Constraint::Length(per_disk))
        .collect();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    for (i, d) in disk.disks.iter().take(disk_count).enumerate() {
        if i >= chunks.len() { break; }
        let area = chunks[i];
        if area.height == 0 { continue; }

        let pct = d.pct();
        let color = if pct < 70 { t.disk_color } else if pct < 90 { t.cpu_mid } else { t.cpu_high };

        let header_line = Line::from(vec![
            Span::styled(
                format!(" {} ({}) ", d.name, d.mount),
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("R ", Style::default().fg(t.net_down)),
            Span::styled(format_bytes_rate(d.read_rate), Style::default().fg(t.net_down)),
            Span::styled("  W ", Style::default().fg(t.net_up)),
            Span::styled(format_bytes_rate(d.write_rate), Style::default().fg(t.net_up)),
            Span::styled(
                format!("  {}/{}", format_bytes(d.used), format_bytes(d.total)),
                Style::default().fg(t.muted),
            ),
        ]);

        if area.height == 1 {
            f.render_widget(Paragraph::new(header_line), area);
            continue;
        }

        let header_area = Rect { height: 1, ..area };
        let gauge_area = Rect { y: area.y + 1, height: 1, ..area };

        f.render_widget(Paragraph::new(header_line), header_area);

        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(color).bg(t.bg))
            .label(format!(" {}% used ", pct))
            .ratio((pct as f64 / 100.0).clamp(0.0, 1.0));
        f.render_widget(gauge, gauge_area);
    }
}
