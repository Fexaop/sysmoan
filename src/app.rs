use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEventKind};

use crate::data::{DataCollector, SortColumn};
use crate::events::AppEvent;
use crate::theme::ColorTheme;

#[derive(Clone, PartialEq, Debug)]
pub enum ActivePanel {
    Overview,
    Cpu,
    Memory,
    Network,
    Disk,
    Processes,
    Temps,
}

#[derive(Clone, PartialEq)]
pub enum InputMode {
    Normal,
    Search,
    Confirm(ConfirmAction),
}

#[derive(Clone, PartialEq)]
pub enum ConfirmAction {
    KillTerm(u32),
    KillForce(u32),
}

pub struct App {
    pub data: DataCollector,
    pub themes: Vec<(&'static str, ColorTheme)>,
    pub theme_idx: usize,
    pub active_panel: ActivePanel,
    pub proc_cursor: usize,
    pub proc_scroll: usize,
    pub input_mode: InputMode,
    pub search_buf: String,
    pub show_help: bool,
    pub running: bool,
}

impl App {
    pub fn new() -> Self {
        let mut app = Self {
            data: DataCollector::new(),
            themes: ColorTheme::all(),
            theme_idx: 0,
            active_panel: ActivePanel::Overview,
            proc_cursor: 0,
            proc_scroll: 0,
            input_mode: InputMode::Normal,
            search_buf: String::new(),
            show_help: false,
            running: true,
        };
        app.data.refresh();
        app
    }

    pub fn theme(&self) -> &ColorTheme {
        &self.themes[self.theme_idx].1
    }

    pub fn theme_name(&self) -> &str {
        self.themes[self.theme_idx].0
    }

    pub fn tick(&mut self) {
        self.data.refresh();
        self.clamp_cursor();
    }

    fn clamp_cursor(&mut self) {
        let len = self.data.proc.filtered.len();
        if len == 0 {
            self.proc_cursor = 0;
            self.proc_scroll = 0;
        } else {
            self.proc_cursor = self.proc_cursor.min(len - 1);
        }
    }

    pub fn handle_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::Tick => self.tick(),
            AppEvent::Resize(_, _) => {}
            AppEvent::Key(key) => self.handle_key(key),
            AppEvent::Mouse(mouse) => self.handle_mouse(mouse),
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.running = false;
            return;
        }

        match &self.input_mode.clone() {
            InputMode::Search => self.handle_search_key(key),
            InputMode::Confirm(action) => self.handle_confirm_key(key, action.clone()),
            InputMode::Normal => self.handle_normal_key(key),
        }
    }

    fn handle_normal_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.running = false,
            KeyCode::Char('h') | KeyCode::Char('?') => self.show_help = !self.show_help,
            KeyCode::Esc => self.show_help = false,
            KeyCode::Tab => self.cycle_panel(1),
            KeyCode::BackTab => self.cycle_panel(-1),
            KeyCode::Char('1') => self.active_panel = ActivePanel::Overview,
            KeyCode::Char('2') => self.active_panel = ActivePanel::Cpu,
            KeyCode::Char('3') => self.active_panel = ActivePanel::Memory,
            KeyCode::Char('4') => self.active_panel = ActivePanel::Network,
            KeyCode::Char('5') => self.active_panel = ActivePanel::Disk,
            KeyCode::Char('6') => self.active_panel = ActivePanel::Processes,
            KeyCode::Char('7') => self.active_panel = ActivePanel::Temps,
            KeyCode::Char('t') => {
                self.theme_idx = (self.theme_idx + 1) % self.themes.len();
            }
            KeyCode::Char('c') => {
                self.data.proc.set_sort(SortColumn::Cpu);
                self.data.proc.apply_filter();
            }
            KeyCode::Char('m') => {
                self.data.proc.set_sort(SortColumn::Memory);
                self.data.proc.apply_filter();
            }
            KeyCode::Char('p') => {
                self.data.proc.set_sort(SortColumn::Pid);
                self.data.proc.apply_filter();
            }
            KeyCode::Char('n') => {
                self.data.proc.set_sort(SortColumn::Name);
                self.data.proc.apply_filter();
            }
            KeyCode::Char('s') => {
                self.data.proc.sort_rev = !self.data.proc.sort_rev;
                self.data.proc.apply_filter();
            }
            KeyCode::Char('e') => {
                self.data.proc.toggle_tree();
                self.proc_cursor = 0;
                self.proc_scroll = 0;
            }
            KeyCode::Char('/') => {
                self.input_mode = InputMode::Search;
                self.search_buf.clear();
            }
            KeyCode::Char('k') => {
                if let Some(proc) = self.data.proc.filtered.get(self.proc_cursor) {
                    let pid = proc.pid;
                    self.input_mode = InputMode::Confirm(ConfirmAction::KillTerm(pid));
                }
            }
            KeyCode::Char('K') => {
                if let Some(proc) = self.data.proc.filtered.get(self.proc_cursor) {
                    let pid = proc.pid;
                    self.input_mode = InputMode::Confirm(ConfirmAction::KillForce(pid));
                }
            }
            KeyCode::Down | KeyCode::Char('j') => self.proc_down(1),
            KeyCode::Up | KeyCode::Char('i') => self.proc_up(1),
            KeyCode::PageDown => self.proc_down(20),
            KeyCode::PageUp => self.proc_up(20),
            KeyCode::Home => {
                self.proc_cursor = 0;
                self.proc_scroll = 0;
            }
            KeyCode::End => {
                let len = self.data.proc.filtered.len();
                if len > 0 {
                    self.proc_cursor = len - 1;
                }
            }
            _ => {}
        }
    }

    fn handle_search_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Enter => {
                self.input_mode = InputMode::Normal;
            }
            KeyCode::Backspace => {
                self.search_buf.pop();
                self.data.proc.filter = self.search_buf.clone();
                self.data.proc.apply_filter();
                self.proc_cursor = 0;
                self.proc_scroll = 0;
            }
            KeyCode::Char(c) => {
                self.search_buf.push(c);
                self.data.proc.filter = self.search_buf.clone();
                self.data.proc.apply_filter();
                self.proc_cursor = 0;
                self.proc_scroll = 0;
            }
            _ => {}
        }
    }

    fn handle_confirm_key(&mut self, key: KeyEvent, action: ConfirmAction) {
        match key.code {
            KeyCode::Char('y') | KeyCode::Enter => {
                match action {
                    ConfirmAction::KillTerm(pid) => {
                        self.data.proc.kill_pid(pid, &self.data.system, false);
                    }
                    ConfirmAction::KillForce(pid) => {
                        self.data.proc.kill_pid(pid, &self.data.system, true);
                    }
                }
                self.input_mode = InputMode::Normal;
            }
            _ => {
                self.input_mode = InputMode::Normal;
            }
        }
    }

    fn handle_mouse(&mut self, mouse: crossterm::event::MouseEvent) {
        match mouse.kind {
            MouseEventKind::ScrollDown => self.proc_down(3),
            MouseEventKind::ScrollUp => self.proc_up(3),
            _ => {}
        }
    }

    fn cycle_panel(&mut self, dir: i32) {
        let panels = [
            ActivePanel::Overview,
            ActivePanel::Cpu,
            ActivePanel::Memory,
            ActivePanel::Network,
            ActivePanel::Disk,
            ActivePanel::Processes,
            ActivePanel::Temps,
        ];
        let cur = panels.iter().position(|p| p == &self.active_panel).unwrap_or(0);
        let next = ((cur as i32 + dir).rem_euclid(panels.len() as i32)) as usize;
        self.active_panel = panels[next].clone();
    }

    pub fn proc_down(&mut self, n: usize) {
        let len = self.data.proc.filtered.len();
        if len == 0 { return; }
        self.proc_cursor = (self.proc_cursor + n).min(len - 1);
    }

    pub fn proc_up(&mut self, n: usize) {
        self.proc_cursor = self.proc_cursor.saturating_sub(n);
    }

    pub fn adjust_scroll(&mut self, visible_rows: usize) {
        if self.proc_cursor < self.proc_scroll {
            self.proc_scroll = self.proc_cursor;
        }
        if self.proc_cursor >= self.proc_scroll + visible_rows {
            self.proc_scroll = self.proc_cursor + 1 - visible_rows;
        }
    }
}
