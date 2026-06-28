use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};
use sysinfo::System;

use crate::app::{ActivePanel, App};

pub fn draw_header(f: &mut Frame, area: Rect, app: &App) {
    let hostname = System::host_name().unwrap_or_else(|| "unknown".to_string());
    let uptime_secs = System::uptime();
    let uptime = format_uptime(uptime_secs);

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let time = format_time(now);

    let t = app.theme();

    let panel_tabs: Vec<Span> = [
        ("1:Overview", ActivePanel::Overview),
        ("2:CPU", ActivePanel::Cpu),
        ("3:Mem", ActivePanel::Memory),
        ("4:Net", ActivePanel::Network),
        ("5:Disk", ActivePanel::Disk),
        ("6:Proc", ActivePanel::Processes),
        ("7:Temp", ActivePanel::Temps),
    ]
    .iter()
    .flat_map(|(label, panel)| {
        let active = *panel == app.active_panel;
        let style = if active {
            Style::default()
                .fg(t.bg)
                .bg(t.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(t.muted)
        };
        vec![Span::raw(" "), Span::styled(label.to_string(), style), Span::raw(" ")]
    })
    .collect();

    let cpu_pct = app.data.cpu.global_usage;
    let mem_pct = app.data.mem.ram_pct();

    let mut spans = vec![
        Span::styled(
            " sysmon ",
            Style::default()
                .fg(t.bg)
                .bg(t.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
    ];
    spans.extend(panel_tabs);

    let right = format!(
        " CPU:{:.0}% MEM:{}% │ {} │ up {} │ {} ",
        cpu_pct, mem_pct, hostname, uptime, time
    );
    let right_len = right.len() as u16;
    let left_len: u16 = spans.iter().map(|s| s.content.len() as u16).sum();
    let pad = area.width.saturating_sub(left_len + right_len);

    spans.push(Span::raw(" ".repeat(pad as usize)));
    spans.push(Span::styled(
        right,
        Style::default().fg(t.muted),
    ));

    f.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(t.header_bg)),
        area,
    );
}

fn format_uptime(secs: u64) -> String {
    let d = secs / 86400;
    let h = (secs % 86400) / 3600;
    let m = (secs % 3600) / 60;
    if d > 0 {
        format!("{}d {:02}h {:02}m", d, h, m)
    } else {
        format!("{:02}h {:02}m", h, m)
    }
}

fn format_time(unix: u64) -> String {
    let secs_in_day = unix % 86400;
    let h = secs_in_day / 3600;
    let m = (secs_in_day % 3600) / 60;
    let s = secs_in_day % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}
