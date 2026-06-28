use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
    Frame,
};

use crate::app::{App, ConfirmAction, InputMode};
use crate::data::memory::format_bytes;
use crate::data::processes::SortColumn;

pub fn draw_processes(f: &mut Frame, area: Rect, app: &mut App) {
    let sort_col = app.data.proc.sort_col.clone();
    let sort_rev = app.data.proc.sort_rev;
    let tree_mode = app.data.proc.tree_mode;
    let proc_count = app.data.proc.filtered.len();
    let proc_cursor = app.proc_cursor;
    let total_mem = app.data.mem.total.max(1);
    let input_mode = app.input_mode.clone();
    let search_buf = app.search_buf.clone();
    let t = app.theme().clone();

    let sort_arrow = if sort_rev { "▲" } else { "▼" };
    let col_label = |col: SortColumn, label: &str| -> String {
        if sort_col == col {
            format!("{} {}", label, sort_arrow)
        } else {
            label.to_string()
        }
    };

    let title_spans = vec![
        Span::styled(" Processes ", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
        Span::styled(format!("({}) ", proc_count), Style::default().fg(t.muted)),
        if tree_mode {
            Span::styled("[tree] ", Style::default().fg(t.accent))
        } else {
            Span::raw("")
        },
    ];

    let block = Block::default()
        .title(Line::from(title_spans))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.border))
        .style(Style::default().bg(t.bg));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    let footer_height: u16 = match &input_mode {
        InputMode::Search | InputMode::Confirm(_) => 1,
        InputMode::Normal => 0,
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(footer_height)])
        .split(inner);

    let table_area = chunks[0];
    let visible_rows = table_area.height.saturating_sub(1) as usize;
    app.adjust_scroll(visible_rows);
    let proc_scroll = app.proc_scroll;

    let header_cells = [
        col_label(SortColumn::Pid, "PID"),
        col_label(SortColumn::Name, "Name"),
        col_label(SortColumn::Cpu, "CPU%"),
        col_label(SortColumn::Memory, "MEM%"),
        "RES".to_string(),
        "VIRT".to_string(),
        "Status".to_string(),
        "User".to_string(),
    ];

    let header = Row::new(header_cells.iter().map(|h| {
        Cell::from(h.as_str())
            .style(Style::default().fg(t.accent).add_modifier(Modifier::BOLD))
    }))
    .height(1);

    let procs_snapshot: Vec<_> = app
        .data
        .proc
        .filtered
        .iter()
        .skip(proc_scroll)
        .cloned()
        .collect();

    let t2 = app.theme().clone();
    let rows: Vec<Row> = procs_snapshot
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let global_idx = i + proc_scroll;
            let is_selected = global_idx == proc_cursor;
            let mem_pct = (p.mem * 100) / total_mem;
            let cpu_color = t2.cpu_color(p.cpu as f64);

            let style = if is_selected {
                Style::default()
                    .bg(t2.selected_bg)
                    .fg(t2.selected_fg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(t2.fg).bg(t2.bg)
            };

            let indent = if tree_mode && p.depth > 0 {
                format!("{}└ ", "  ".repeat(p.depth.saturating_sub(1)))
            } else {
                String::new()
            };
            let name_cell = format!("{}{}", indent, p.name);

            let cells = vec![
                Cell::from(p.pid.to_string()).style(Style::default().fg(t2.muted)),
                Cell::from(name_cell).style(Style::default().fg(t2.proc_name)),
                Cell::from(format!("{:.1}", p.cpu)).style(Style::default().fg(cpu_color)),
                Cell::from(format!("{}", mem_pct)).style(Style::default().fg(t2.mem_color)),
                Cell::from(format_bytes(p.mem)),
                Cell::from(format_bytes(p.virtual_mem)).style(Style::default().fg(t2.muted)),
                Cell::from(p.status.clone()).style(Style::default().fg(t2.muted)),
                Cell::from(p.user.clone()).style(Style::default().fg(t2.muted)),
            ];

            Row::new(cells).style(style).height(1)
        })
        .collect();

    let widths = [
        Constraint::Length(7),
        Constraint::Min(15),
        Constraint::Length(6),
        Constraint::Length(5),
        Constraint::Length(9),
        Constraint::Length(9),
        Constraint::Length(10),
        Constraint::Length(8),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .style(Style::default().bg(t.bg));

    let mut state = TableState::default();
    if proc_count > 0 {
        state.select(Some(proc_cursor.saturating_sub(proc_scroll)));
    }
    f.render_stateful_widget(table, table_area, &mut state);

    if footer_height > 0 && chunks[1].height > 0 {
        let footer_text = match &input_mode {
            InputMode::Search => Line::from(vec![
                Span::styled(" Search: ", Style::default().fg(t.accent)),
                Span::styled(search_buf.as_str(), Style::default().fg(t.fg)),
                Span::styled("█", Style::default().fg(t.accent)),
                Span::styled(" [Esc/Enter to close]", Style::default().fg(t.muted)),
            ]),
            InputMode::Confirm(action) => {
                let (pid, label) = match action {
                    ConfirmAction::KillTerm(pid) => (*pid, "SIGTERM"),
                    ConfirmAction::KillForce(pid) => (*pid, "SIGKILL"),
                };
                Line::from(Span::styled(
                    format!(" Kill PID {} ({})? [y/N] ", pid, label),
                    Style::default().fg(t.cpu_high).add_modifier(Modifier::BOLD),
                ))
            }
            InputMode::Normal => Line::from(""),
        };
        f.render_widget(Paragraph::new(footer_text), chunks[1]);
    }
}
