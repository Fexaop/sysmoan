pub mod cpu;
pub mod disk;
pub mod footer;
pub mod header;
pub mod help;
pub mod memory;
pub mod network;
pub mod processes;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    Frame,
};

use crate::app::{ActivePanel, App};

pub fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();

    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    header::draw_header(f, main_chunks[0], app);
    footer::draw_footer(f, main_chunks[2], app);

    match app.active_panel {
        ActivePanel::Overview => draw_overview(f, main_chunks[1], app),
        ActivePanel::Cpu => cpu::draw_cpu(f, main_chunks[1], app),
        ActivePanel::Memory => memory::draw_memory(f, main_chunks[1], app),
        ActivePanel::Network => network::draw_network(f, main_chunks[1], app),
        ActivePanel::Disk => disk::draw_disk(f, main_chunks[1], app),
        ActivePanel::Processes => processes::draw_processes(f, main_chunks[1], app),
    }

    if app.show_help {
        help::draw_help(f, app);
    }
}

fn draw_overview(f: &mut Frame, area: Rect, app: &mut App) {
    let top_height = (area.height / 2).min(area.height.saturating_sub(8)).max(8);
    let mid_height = ((area.height - top_height) / 2).max(5);
    let bot_height = area.height.saturating_sub(top_height + mid_height);

    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(top_height),
            Constraint::Length(mid_height),
            Constraint::Min(bot_height),
        ])
        .split(area);

    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)])
        .split(vert[0]);

    let mid = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)])
        .split(vert[1]);

    cpu::draw_cpu(f, top[0], app);
    memory::draw_memory(f, top[1], app);
    network::draw_network(f, mid[0], app);
    disk::draw_disk(f, mid[1], app);
    processes::draw_processes(f, vert[2], app);
}
