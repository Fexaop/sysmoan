use std::collections::VecDeque;

const HISTORY_LEN: usize = 60;
const EMA_ALPHA: f64 = 0.3;

fn ema(prev: f64, raw: f64) -> f64 {
    EMA_ALPHA * raw + (1.0 - EMA_ALPHA) * prev
}

#[derive(Clone)]
pub struct CpuCore {
    pub usage: f64,
    pub history: VecDeque<f64>,
    pub frequency_mhz: u64,
}

impl CpuCore {
    fn new() -> Self {
        Self {
            usage: 0.0,
            history: VecDeque::with_capacity(HISTORY_LEN),
            frequency_mhz: 0,
        }
    }

    fn update(&mut self, raw: f64, freq: u64) {
        self.usage = ema(self.usage, raw);
        self.frequency_mhz = freq;
        if self.history.len() >= HISTORY_LEN {
            self.history.pop_front();
        }
        self.history.push_back(self.usage);
    }
}

pub struct CpuData {
    pub global_usage: f64,
    pub global_history: VecDeque<f64>,
    pub cores: Vec<CpuCore>,
    pub brand: String,
    pub num_physical: usize,
}

impl CpuData {
    pub fn new() -> Self {
        Self {
            global_usage: 0.0,
            global_history: VecDeque::with_capacity(HISTORY_LEN),
            cores: Vec::new(),
            brand: String::new(),
            num_physical: 0,
        }
    }

    pub fn update(&mut self, system: &sysinfo::System) {
        let cpus = system.cpus();

        if self.cores.len() != cpus.len() {
            self.cores = vec![CpuCore::new(); cpus.len()];
            if let Some(cpu) = cpus.first() {
                self.brand = cpu.brand().to_string();
            }
            self.num_physical = cpus.len();
        }

        let raw_global: f64 = cpus.iter().map(|c| c.cpu_usage() as f64).sum::<f64>()
            / cpus.len().max(1) as f64;

        self.global_usage = ema(self.global_usage, raw_global);
        if self.global_history.len() >= HISTORY_LEN {
            self.global_history.pop_front();
        }
        self.global_history.push_back(self.global_usage);

        for (i, cpu) in cpus.iter().enumerate() {
            self.cores[i].update(cpu.cpu_usage() as f64, cpu.frequency());
        }
    }

    pub fn global_history_u64(&self) -> Vec<u64> {
        self.global_history.iter().map(|v| *v as u64).collect()
    }
}
