use sysinfo::{Signal, System};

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
    pub ppid: Option<u32>,
    pub name: String,
    pub cmd: String,
    pub cpu: f32,
    pub mem: u64,
    pub status: String,
    pub user: String,
    pub virtual_mem: u64,
    pub depth: usize,
}

pub struct ProcData {
    pub procs: Vec<ProcInfo>,
    pub sort_col: SortColumn,
    pub sort_rev: bool,
    pub filter: String,
    pub filtered: Vec<ProcInfo>,
    pub tree_mode: bool,
}

impl ProcData {
    pub fn new() -> Self {
        Self {
            procs: Vec::new(),
            sort_col: SortColumn::Cpu,
            sort_rev: false,
            filter: String::new(),
            filtered: Vec::new(),
            tree_mode: false,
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
                    ppid: p.parent().map(|p| p.as_u32()),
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
                    depth: 0,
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
        if self.tree_mode && self.filter.is_empty() {
            self.filtered = build_tree(&self.procs);
        } else if self.filter.is_empty() {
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

    pub fn toggle_tree(&mut self) {
        self.tree_mode = !self.tree_mode;
        self.apply_filter();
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

fn build_tree(procs: &[ProcInfo]) -> Vec<ProcInfo> {
    use std::collections::HashMap;

    let pid_set: std::collections::HashSet<u32> = procs.iter().map(|p| p.pid).collect();
    let mut children: HashMap<u32, Vec<usize>> = HashMap::new();
    let mut roots: Vec<usize> = Vec::new();

    for (i, p) in procs.iter().enumerate() {
        match p.ppid {
            Some(ppid) if pid_set.contains(&ppid) => {
                children.entry(ppid).or_default().push(i);
            }
            _ => roots.push(i),
        }
    }

    let mut result = Vec::with_capacity(procs.len());
    let mut stack: Vec<(usize, usize)> = roots.into_iter().map(|i| (i, 0)).collect();
    stack.reverse();

    while let Some((idx, depth)) = stack.pop() {
        let mut p = procs[idx].clone();
        p.depth = depth;
        let pid = p.pid;
        result.push(p);

        if let Some(kids) = children.get(&pid) {
            let mut kids = kids.clone();
            kids.reverse();
            for k in kids {
                stack.push((k, depth + 1));
            }
        }
    }

    result
}
