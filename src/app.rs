use std::collections::VecDeque;

use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use sysinfo::{Components, Networks, ProcessesToUpdate, System};

const HISTORY_LEN: usize = 60;

#[derive(Clone, Default)]
pub struct GpuState {
    pub utilization: u32,
    pub vram_used: u64,
    pub vram_total: u64,
    pub temperature: u32,
    pub power_watts: f32,
}

#[derive(Clone, Default)]
pub struct NetState {
    pub rx_bytes_sec: u64,
    pub tx_bytes_sec: u64,
}

#[derive(Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_pct: f32,
    pub mem_bytes: u64,
}

#[derive(Clone)]
pub struct AppState {
    pub cpu_usage: Vec<f32>,
    pub cpu_temp: Option<f32>,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu: Option<GpuState>,
    pub net: NetState,
    pub cpu_history: VecDeque<u64>,
    pub gpu_history: VecDeque<u64>,
    pub top_processes: Vec<ProcessInfo>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            cpu_usage: Vec::new(),
            cpu_temp: None,
            ram_used: 0,
            ram_total: 0,
            gpu: None,
            net: NetState::default(),
            cpu_history: VecDeque::with_capacity(HISTORY_LEN),
            gpu_history: VecDeque::with_capacity(HISTORY_LEN),
            top_processes: Vec::new(),
        }
    }
}

pub struct Poller {
    sys: System,
    components: Components,
    networks: Networks,
    nvml: Option<Nvml>,
    cpu_history: VecDeque<u64>,
    gpu_history: VecDeque<u64>,
}

impl Poller {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_cpu_all();
        sys.refresh_memory();

        let components = Components::new_with_refreshed_list();
        let networks = Networks::new_with_refreshed_list();
        let nvml = Nvml::init().ok();

        Self {
            sys,
            components,
            networks,
            nvml,
            cpu_history: VecDeque::with_capacity(HISTORY_LEN),
            gpu_history: VecDeque::with_capacity(HISTORY_LEN),
        }
    }

    pub fn poll(&mut self) -> AppState {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.sys.refresh_processes(ProcessesToUpdate::All, true);
        self.components.refresh(false);
        self.networks.refresh(false);

        let cpu_usage: Vec<f32> = self.sys.cpus().iter().map(|cpu| cpu.cpu_usage()).collect();

        let avg_cpu = if cpu_usage.is_empty() {
            0.0
        } else {
            cpu_usage.iter().sum::<f32>() / cpu_usage.len() as f32
        };
        push_ring(&mut self.cpu_history, avg_cpu as u64);

        // Find highest CPU temperature from components
        let cpu_temp = self
            .components
            .list()
            .iter()
            .filter(|c| {
                let label = c.label().to_lowercase();
                label.contains("core") || label.contains("cpu") || label.contains("package")
            })
            .filter_map(|c| c.temperature())
            .reduce(f32::max);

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

        let (rx, tx) = self
            .networks
            .list()
            .iter()
            .filter(|(name, _)| *name != "lo")
            .fold((0u64, 0u64), |(rx, tx), (_, data)| {
                (rx + data.received(), tx + data.transmitted())
            });

        // Top 10 processes by CPU usage
        let mut procs: Vec<ProcessInfo> = self
            .sys
            .processes()
            .values()
            .filter(|p| p.cpu_usage() > 0.0)
            .map(|p| ProcessInfo {
                pid: p.pid().as_u32(),
                name: p.name().to_string_lossy().into_owned(),
                cpu_pct: p.cpu_usage(),
                mem_bytes: p.memory(),
            })
            .collect();
        procs.sort_by(|a, b| b.cpu_pct.partial_cmp(&a.cpu_pct).unwrap_or(std::cmp::Ordering::Equal));
        procs.truncate(10);

        AppState {
            cpu_usage,
            cpu_temp,
            ram_used: self.sys.used_memory(),
            ram_total: self.sys.total_memory(),
            gpu,
            net: NetState {
                rx_bytes_sec: rx,
                tx_bytes_sec: tx,
            },
            cpu_history: self.cpu_history.clone(),
            gpu_history: self.gpu_history.clone(),
            top_processes: procs,
        }
    }
}

fn push_ring(buf: &mut VecDeque<u64>, val: u64) {
    if buf.len() >= HISTORY_LEN {
        buf.pop_front();
    }
    buf.push_back(val);
}
