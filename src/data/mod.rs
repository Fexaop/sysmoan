pub mod cpu;
pub mod disk;
pub mod memory;
pub mod network;
pub mod processes;
pub mod temps;

use sysinfo::{ProcessesToUpdate, System};

pub use cpu::CpuData;
pub use disk::DiskData;
pub use memory::MemData;
pub use network::NetData;
pub use processes::{ProcData, SortColumn};
pub use temps::TempData;

pub struct DataCollector {
    pub system: System,
    pub cpu: CpuData,
    pub mem: MemData,
    pub net: NetData,
    pub disk: DiskData,
    pub proc: ProcData,
    pub temps: TempData,
}

impl DataCollector {
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();

        Self {
            system,
            cpu: CpuData::new(),
            mem: MemData::new(),
            net: NetData::new(),
            disk: DiskData::new(),
            proc: ProcData::new(),
            temps: TempData::new(),
        }
    }

    pub fn refresh(&mut self) {
        self.system.refresh_cpu_all();
        self.system.refresh_memory();
        self.system.refresh_processes(ProcessesToUpdate::All);

        let num_cpus = self.system.cpus().len();

        self.cpu.update(&self.system);
        self.mem.update(&self.system);
        self.net.update();
        self.disk.update();
        self.proc.update(&self.system, num_cpus);
        self.temps.update();
    }
}
