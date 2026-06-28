use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

use crate::app::App;

pub fn draw_temps(f: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let temps = &app.data.temps;

    let block = Block::default()
        .title(Line::from(Span::styled(
            " Temperatures ",
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        )))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.border))
        .style(Style::default().bg(t.bg));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if temps.sensors.is_empty() {
        f.render_widget(
            Paragraph::new(Span::styled(" No sensors", Style::default().fg(t.muted))),
            inner,
        );
        return;
    }

    let count = temps.sensors.len().min(inner.height as usize);
    let constraints: Vec<Constraint> = (0..count).map(|_| Constraint::Length(1)).collect();
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    for (i, sensor) in temps.sensors.iter().take(count).enumerate() {
        if i >= rows.len() { break; }
        let area = rows[i];

        let crit = sensor.critical.unwrap_or(sensor.high.max(100.0));
        let ratio = (sensor.current / crit.max(1.0)).clamp(0.0, 1.0) as f64;
        let color = if sensor.current < 60.0 {
            t.cpu_low
        } else if sensor.current < 80.0 {
            t.cpu_mid
        } else {
            t.cpu_high
        };

        let label = format!(
            " {:20} {:5.1}°C ",
            &sensor.label[..sensor.label.len().min(20)],
            sensor.current
        );

        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(color).bg(t.bg))
            .label(label)
            .ratio(ratio);

        f.render_widget(gauge, area);
    }
}
