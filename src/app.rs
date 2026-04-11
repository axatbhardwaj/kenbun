use sysinfo::System;

pub struct AppState {
    pub cpu_usage: Vec<f32>,
    pub cpu_global: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    sys: System,
}

impl AppState {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_cpu_all();
        sys.refresh_memory();

        AppState {
            cpu_usage: Vec::new(),
            cpu_global: 0.0,
            ram_used: sys.used_memory(),
            ram_total: sys.total_memory(),
            sys,
        }
    }

    pub fn refresh(&mut self) {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();

        self.cpu_usage = self.sys.cpus().iter().map(|cpu| cpu.cpu_usage()).collect();
        self.cpu_global = self.sys.global_cpu_usage();
        self.ram_used = self.sys.used_memory();
        self.ram_total = self.sys.total_memory();
    }
}
