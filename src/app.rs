const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

pub struct AppState {
    pub cpu_usage: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu_usage: f32,
    pub gpu_temp: f32,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            cpu_usage: 42.0,
            ram_used: (12.0 * GIB) as u64,
            ram_total: (64.0 * GIB) as u64,
            gpu_usage: 45.0,
            gpu_temp: 50.0,
        }
    }

    pub fn summary(&self) -> String {
        let total_ram_gb = self.ram_total as f64 / (GIB);
        let ram_gb = self.ram_used as f64 / (GIB);
        format!(
            "CPU USAGE: {:.1}% | RAM USED : {:.1}/{:.1} GB | GPU USAGE : {:.1} @ {:.1}°C",
            self.cpu_usage, ram_gb, total_ram_gb, self.gpu_usage, self.gpu_temp
        )
    }
}
