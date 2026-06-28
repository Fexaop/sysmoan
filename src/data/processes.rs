use sysinfo::{ProcessesToUpdate, Signal, System};

#[derive(Clone, Debug, PartialEq)]
pub enum SortColumn {
    Cpu,
    Memory,
    Pid,
    Name,
}

#[derive(Clone, Debug)]
pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
    pub cmd: String,
    pub cpu: f32,
    pub mem: u64,
    pub status: String,
    pub user: String,
    pub virtual_mem: u64,
}

pub struct ProcData {
    pub procs: Vec<ProcInfo>,
    pub sort_col: SortColumn,
    pub sort_rev: bool,
    pub filter: String,
    pub filtered: Vec<ProcInfo>,
}

impl ProcData {
    pub fn new() -> Self {
        Self {
            procs: Vec::new(),
            sort_col: SortColumn::Cpu,
            sort_rev: false,
            filter: String::new(),
            filtered: Vec::new(),
        }
    }

    pub fn update(&mut self, system: &System, num_cpus: usize) {
        let mut list: Vec<ProcInfo> = system
            .processes()
            .values()
            .map(|p| {
                let cpu = p.cpu_usage() / num_cpus.max(1) as f32;
                ProcInfo {
                    pid: p.pid().as_u32(),
                    name: p.name().to_string_lossy().to_string(),
                    cmd: p
                        .cmd()
                        .first()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    cpu,
                    mem: p.memory(),
                    status: format!("{:?}", p.status()),
                    user: p
                        .user_id()
                        .map(|u| u.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    virtual_mem: p.virtual_memory(),
                }
            })
            .collect();

        self.sort(&mut list);
        self.procs = list;
        self.apply_filter();
    }

    fn sort(&self, list: &mut Vec<ProcInfo>) {
        match self.sort_col {
            SortColumn::Cpu => list.sort_by(|a, b| {
                b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal)
            }),
            SortColumn::Memory => list.sort_by(|a, b| b.mem.cmp(&a.mem)),
            SortColumn::Pid => list.sort_by(|a, b| a.pid.cmp(&b.pid)),
            SortColumn::Name => list.sort_by(|a, b| a.name.cmp(&b.name)),
        }
        if self.sort_rev {
            list.reverse();
        }
    }

    pub fn apply_filter(&mut self) {
        if self.filter.is_empty() {
            self.filtered = self.procs.clone();
        } else {
            let f = self.filter.to_lowercase();
            self.filtered = self
                .procs
                .iter()
                .filter(|p| {
                    p.name.to_lowercase().contains(&f)
                        || p.cmd.to_lowercase().contains(&f)
                        || p.pid.to_string().contains(&f)
                })
                .cloned()
                .collect();
        }
    }

    pub fn set_sort(&mut self, col: SortColumn) {
        if self.sort_col == col {
            self.sort_rev = !self.sort_rev;
        } else {
            self.sort_col = col;
            self.sort_rev = false;
        }
    }

    pub fn kill_pid(&self, pid: u32, system: &System, force: bool) -> bool {
        let sig = if force { Signal::Kill } else { Signal::Term };
        if let Some(proc) = system.process(sysinfo::Pid::from_u32(pid)) {
            proc.kill_with(sig).unwrap_or(false)
        } else {
            false
        }
    }
}
