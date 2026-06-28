use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Sparkline, Paragraph},
    Frame,
};

use crate::app::App;
use crate::data::memory::{format_bytes, format_bytes_rate};

pub fn draw_network(f: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let net = &app.data.net;

    let block = Block::default()
        .title(Line::from(vec![
            Span::styled(" Network ", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
        ]))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.border))
        .style(Style::default().bg(t.bg));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height < 2 || net.interfaces.is_empty() {
        let msg = Paragraph::new(Span::styled(" No interfaces", Style::default().fg(t.muted)))
            .style(Style::default().bg(t.bg));
        f.render_widget(msg, inner);
        return;
    }

    let iface_count = net.interfaces.len().min(3);
    let per_iface = ((inner.height as usize) / iface_count).max(3) as u16;

    let constraints: Vec<Constraint> = (0..iface_count)
        .map(|_| Constraint::Length(per_iface))
        .collect();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    for (i, iface) in net.interfaces.iter().take(iface_count).enumerate() {
        if i >= chunks.len() { break; }
        let area = chunks[i];
        if area.height < 2 { continue; }

        let max_rx = iface.rx_history.iter().cloned().max().unwrap_or(1).max(1);
        let max_tx = iface.tx_history.iter().cloned().max().unwrap_or(1).max(1);

        let header = Line::from(vec![
            Span::styled(
                format!(" {} ", iface.name),
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("↓ ", Style::default().fg(t.net_down)),
            Span::styled(format_bytes_rate(iface.rx_rate), Style::default().fg(t.net_down)),
            Span::styled("  ↑ ", Style::default().fg(t.net_up)),
            Span::styled(format_bytes_rate(iface.tx_rate), Style::default().fg(t.net_up)),
            Span::styled(
                format!("  total ↓{} ↑{}", format_bytes(iface.rx_total), format_bytes(iface.tx_total)),
                Style::default().fg(t.muted),
            ),
        ]);

        if area.height == 1 {
            f.render_widget(Paragraph::new(header), area);
            continue;
        }

        let spark_area = Rect { y: area.y, height: 1, ..area };
        let graph_area = Rect { y: area.y + 1, height: area.height - 1, ..area };

        f.render_widget(Paragraph::new(header), spark_area);

        let half = graph_area.width / 2;
        let rx_area = Rect { width: half, ..graph_area };
        let tx_area = Rect { x: graph_area.x + half, width: graph_area.width - half, ..graph_area };

        let rx_data: Vec<u64> = iface.rx_history.iter().cloned().collect();
        let rx_spark = Sparkline::default()
            .data(&rx_data)
            .max(max_rx)
            .style(Style::default().fg(t.net_down).bg(t.bg));
        f.render_widget(rx_spark, rx_area);

        let tx_data: Vec<u64> = iface.tx_history.iter().cloned().collect();
        let tx_spark = Sparkline::default()
            .data(&tx_data)
            .max(max_tx)
            .style(Style::default().fg(t.net_up).bg(t.bg));
        f.render_widget(tx_spark, tx_area);
    }
}
