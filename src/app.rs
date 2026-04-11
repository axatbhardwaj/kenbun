use std::collections::VecDeque;

use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use sysinfo::System;

const HISTORY_LEN: usize = 60;

#[derive(Clone, Default)]
pub struct GpuState {
    pub utilization: u32,
    pub vram_used: u64,
    pub vram_total: u64,
    pub temperature: u32,
    pub power_watts: f32,
}

#[derive(Clone)]
pub struct AppState {
    pub cpu_usage: Vec<f32>,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu: Option<GpuState>,
    pub cpu_history: VecDeque<u64>,
    pub gpu_history: VecDeque<u64>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            cpu_usage: Vec::new(),
            ram_used: 0,
            ram_total: 0,
            gpu: None,
            cpu_history: VecDeque::with_capacity(HISTORY_LEN),
            gpu_history: VecDeque::with_capacity(HISTORY_LEN),
        }
    }
}

pub struct Poller {
    sys: System,
    nvml: Option<Nvml>,
    cpu_history: VecDeque<u64>,
    gpu_history: VecDeque<u64>,
}

impl Poller {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_cpu_all();
        sys.refresh_memory();

        let nvml = Nvml::init().ok();

        Self {
            sys,
            nvml,
            cpu_history: VecDeque::with_capacity(HISTORY_LEN),
            gpu_history: VecDeque::with_capacity(HISTORY_LEN),
        }
    }

    pub fn poll(&mut self) -> AppState {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();

        let cpu_usage: Vec<f32> = self.sys.cpus().iter().map(|cpu| cpu.cpu_usage()).collect();

        // Average CPU usage across all cores for the sparkline
        let avg_cpu = if cpu_usage.is_empty() {
            0.0
        } else {
            cpu_usage.iter().sum::<f32>() / cpu_usage.len() as f32
        };
        push_ring(&mut self.cpu_history, avg_cpu as u64);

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

        if let Some(ref g) = gpu {
            push_ring(&mut self.gpu_history, g.utilization as u64);
        }

        AppState {
            cpu_usage,
            ram_used: self.sys.used_memory(),
            ram_total: self.sys.total_memory(),
            gpu,
            cpu_history: self.cpu_history.clone(),
            gpu_history: self.gpu_history.clone(),
        }
    }
}

fn push_ring(buf: &mut VecDeque<u64>, val: u64) {
    if buf.len() >= HISTORY_LEN {
        buf.pop_front();
    }
    buf.push_back(val);
}
