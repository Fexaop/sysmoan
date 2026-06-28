use std::collections::VecDeque;
use sysinfo::Disks;

const HISTORY_LEN: usize = 60;

#[derive(Clone)]
pub struct DiskInfo {
    pub name: String,
    pub mount: String,
    pub fs: String,
    pub total: u64,
    pub used: u64,
    pub read_rate: u64,
    pub write_rate: u64,
    pub read_history: VecDeque<u64>,
    pub write_history: VecDeque<u64>,
}

impl DiskInfo {
    pub fn pct(&self) -> u16 {
        if self.total == 0 {
            return 0;
        }
        ((self.used * 100) / self.total) as u16
    }
}

pub struct DiskData {
    pub disks: Vec<DiskInfo>,
    inner: Disks,
}

impl DiskData {
    pub fn new() -> Self {
        Self {
            disks: Vec::new(),
            inner: Disks::new_with_refreshed_list(),
        }
    }

    pub fn update(&mut self) {
        self.inner.refresh_list();

        let mut new_disks: Vec<DiskInfo> = Vec::new();

        for disk in self.inner.iter() {
            let name = disk.name().to_string_lossy().to_string();
            let mount = disk.mount_point().to_string_lossy().to_string();
            let fs = disk.file_system().to_string_lossy().to_string();
            let total = disk.total_space();
            let avail = disk.available_space();
            let used = total.saturating_sub(avail);

            let prev = self.disks.iter().find(|d| d.name == name && d.mount == mount);
            let (read_history, write_history) = if let Some(p) = prev {
                (p.read_history.clone(), p.write_history.clone())
            } else {
                (VecDeque::with_capacity(HISTORY_LEN), VecDeque::with_capacity(HISTORY_LEN))
            };

            new_disks.push(DiskInfo {
                name,
                mount,
                fs,
                total,
                used,
                read_rate: 0,
                write_rate: 0,
                read_history,
                write_history,
            });
        }

        self.disks = new_disks;
    }
}
