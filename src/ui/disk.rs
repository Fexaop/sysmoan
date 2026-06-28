use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

use crate::app::App;
use crate::data::memory::format_bytes;

pub fn draw_disk(f: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let disk = &app.data.disk;

    let block = Block::default()
        .title(Line::from(vec![
            Span::styled(" Disk ", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{} devices", disk.disks.len()),
                Style::default().fg(t.muted),
            ),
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

    let disk_count = disk.disks.len().min(6);
    let per_disk = ((inner.height as usize) / disk_count).max(2) as u16;

    let constraints: Vec<Constraint> =
        (0..disk_count).map(|_| Constraint::Length(per_disk)).collect();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    for (i, d) in disk.disks.iter().take(disk_count).enumerate() {
        if i >= chunks.len() {
            break;
        }
        let area = chunks[i];
        if area.height == 0 {
            continue;
        }

        let pct = d.pct();
        let color = if pct < 70 {
            t.disk_color
        } else if pct < 90 {
            t.cpu_mid
        } else {
            t.cpu_high
        };

        let name = d.name.trim_start_matches("/dev/");
        let header = Line::from(vec![
            Span::styled(
                format!(" {}", name),
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" ({})", d.mount),
                Style::default().fg(t.muted),
            ),
            Span::styled(
                format!(
                    "  {}/{}",
                    format_bytes(d.used),
                    format_bytes(d.total)
                ),
                Style::default().fg(t.fg),
            ),
        ]);

        if area.height == 1 {
            f.render_widget(Paragraph::new(header), area);
            continue;
        }

        let row_split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Min(0)])
            .split(area);

        f.render_widget(Paragraph::new(header), row_split[0]);

        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(color).bg(t.bg))
            .label(format!(" {}% used  ({}) ", pct, d.fs))
            .ratio((pct as f64 / 100.0).clamp(0.0, 1.0));
        f.render_widget(gauge, row_split[1]);
    }
}
