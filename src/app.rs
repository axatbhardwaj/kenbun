use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use sysinfo::System;

#[derive(Clone, Default)]
pub struct GpuState {
    pub utilization: u32,
    pub vram_used: u64,
    pub vram_total: u64,
    pub temperature: u32,
    pub power_watts: f32,
}

#[derive(Clone, Default)]
pub struct AppState {
    pub cpu_usage: Vec<f32>,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu: Option<GpuState>,
}

pub struct Poller {
    sys: System,
    nvml: Option<Nvml>,
}

impl Poller {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_cpu_all();
        sys.refresh_memory();

        let nvml = Nvml::init().ok();

        Self { sys, nvml }
    }

    pub fn poll(&mut self) -> AppState {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();

        let gpu = self.nvml.as_ref().and_then(|nvml| {
            let device = nvml.device_by_index(0).ok()?;
            let util = device.utilization_rates().ok()?;
            let mem = device.memory_info().ok()?;
            let temp = device.temperature(TemperatureSensor::Gpu).ok()?;
            let power_mw = device.power_usage().ok()?;

            Some(GpuState {
                utilization: util.gpu,
                vram_used: mem.used,
                vram_total: mem.total,
                temperature: temp,
                power_watts: power_mw as f32 / 1000.0,
            })
        });

        AppState {
            cpu_usage: self.sys.cpus().iter().map(|cpu| cpu.cpu_usage()).collect(),
            ram_used: self.sys.used_memory(),
            ram_total: self.sys.total_memory(),
            gpu,
        }
    }
}
