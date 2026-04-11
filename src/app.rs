use sysinfo::System;

/// Snapshot of metrics that the UI reads. Protected by Arc<Mutex<>> in main.
#[derive(Clone)]
pub struct AppState {
    pub cpu_usage: Vec<f32>,
    pub ram_used: u64,
    pub ram_total: u64,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            cpu_usage: Vec::new(),
            ram_used: 0,
            ram_total: 0,
        }
    }
}

/// Owns the sysinfo::System handle. Lives in the polling task only.
pub struct Poller {
    sys: System,
}

impl Poller {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_cpu_all();
        sys.refresh_memory();
        Self { sys }
    }

    pub fn poll(&mut self) -> AppState {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();

        AppState {
            cpu_usage: self.sys.cpus().iter().map(|cpu| cpu.cpu_usage()).collect(),
            ram_used: self.sys.used_memory(),
            ram_total: self.sys.total_memory(),
        }
    }
}
