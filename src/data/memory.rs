use std::collections::VecDeque;

const HISTORY_LEN: usize = 60;

pub struct MemData {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub cached: u64,
    pub buffers: u64,
    pub total_swap: u64,
    pub used_swap: u64,
    pub ram_history: VecDeque<u64>,
    pub swap_history: VecDeque<u64>,
}

impl MemData {
    pub fn new() -> Self {
        Self {
            total: 1,
            used: 0,
            free: 0,
            cached: 0,
            buffers: 0,
            total_swap: 1,
            used_swap: 0,
            ram_history: VecDeque::with_capacity(HISTORY_LEN),
            swap_history: VecDeque::with_capacity(HISTORY_LEN),
        }
    }

    pub fn update(&mut self, system: &sysinfo::System) {
        self.total = system.total_memory();
        self.used = system.used_memory();
        self.free = system.free_memory();
        self.cached = system.available_memory().saturating_sub(system.free_memory());
        self.total_swap = system.total_swap().max(1);
        self.used_swap = system.used_swap();

        let ram_pct = (self.used * 100) / self.total.max(1);
        let swap_pct = (self.used_swap * 100) / self.total_swap;

        if self.ram_history.len() >= HISTORY_LEN {
            self.ram_history.pop_front();
        }
        self.ram_history.push_back(ram_pct);

        if self.swap_history.len() >= HISTORY_LEN {
            self.swap_history.pop_front();
        }
        self.swap_history.push_back(swap_pct);
    }

    pub fn ram_pct(&self) -> u16 {
        ((self.used * 100) / self.total.max(1)) as u16
    }

    pub fn swap_pct(&self) -> u16 {
        ((self.used_swap * 100) / self.total_swap) as u16
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB"];
    let mut val = bytes as f64;
    let mut unit = 0;
    while val >= 1024.0 && unit < UNITS.len() - 1 {
        val /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} B", val as u64)
    } else {
        format!("{:.1} {}", val, UNITS[unit])
    }
}

pub fn format_bytes_rate(bytes_per_sec: u64) -> String {
    format!("{}/s", format_bytes(bytes_per_sec))
}
