use std::collections::VecDeque;
use std::fs;
use std::time::Instant;

use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use sysinfo::{Components, Networks, ProcessesToUpdate, System};

const RAPL_ENERGY_PATH: &str = "/sys/class/powercap/intel-rapl:0/energy_uj";
const RAPL_PL1_PATH: &str = "/sys/class/powercap/intel-rapl:0/constraint_0_power_limit_uw";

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

/// Auto-detected or user-overridden power limits
#[derive(Clone)]
pub struct PowerLimits {
    pub cpu_tdp: Option<f32>,
    pub gpu_tdp: Option<f32>,
}

#[derive(Clone)]
pub struct AppState {
    pub cpu_usage: Vec<f32>,
    pub cpu_temp: Option<f32>,
    pub cpu_power: Option<f32>,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu: Option<GpuState>,
    pub net: NetState,
    pub cpu_history: VecDeque<u64>,
    pub gpu_history: VecDeque<u64>,
    pub top_processes: Vec<ProcessInfo>,
    pub power_limits: PowerLimits,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            cpu_usage: Vec::new(),
            cpu_temp: None,
            cpu_power: None,
            ram_used: 0,
            ram_total: 0,
            gpu: None,
            net: NetState::default(),
            cpu_history: VecDeque::with_capacity(HISTORY_LEN),
            gpu_history: VecDeque::with_capacity(HISTORY_LEN),
            top_processes: Vec::new(),
            power_limits: PowerLimits {
                cpu_tdp: None,
                gpu_tdp: None,
            },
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
    prev_energy_uj: Option<u64>,
    prev_energy_time: Instant,
    power_limits: PowerLimits,
}

impl Poller {
    pub fn new(cpu_tdp_override: Option<f32>, gpu_tdp_override: Option<f32>) -> Self {
        let mut sys = System::new_all();
        sys.refresh_cpu_all();
        sys.refresh_memory();

        let components = Components::new_with_refreshed_list();
        let networks = Networks::new_with_refreshed_list();
        let nvml = Nvml::init().ok();
        let prev_energy_uj = read_rapl_energy();

        // Auto-detect CPU TDP from RAPL PL1 (world-readable)
        let cpu_tdp = cpu_tdp_override.or_else(|| {
            let uw: u64 = fs::read_to_string(RAPL_PL1_PATH).ok()?.trim().parse().ok()?;
            Some(uw as f32 / 1_000_000.0)
        });

        // Auto-detect GPU TDP from NVML power management limit
        let gpu_tdp = gpu_tdp_override.or_else(|| {
            let device = nvml.as_ref()?.device_by_index(0).ok()?;
            let limit_mw = device.power_management_limit().ok()?;
            Some(limit_mw as f32 / 1000.0)
        });

        Self {
            sys,
            components,
            networks,
            nvml,
            cpu_history: VecDeque::with_capacity(HISTORY_LEN),
            gpu_history: VecDeque::with_capacity(HISTORY_LEN),
            prev_energy_uj,
            prev_energy_time: Instant::now(),
            power_limits: PowerLimits { cpu_tdp, gpu_tdp },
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

        // CPU power via RAPL (requires read access to energy_uj)
        let cpu_power = read_rapl_energy().and_then(|energy_now| {
            let prev = self.prev_energy_uj?;
            let elapsed = self.prev_energy_time.elapsed().as_secs_f32();
            self.prev_energy_uj = Some(energy_now);
            self.prev_energy_time = Instant::now();
            if elapsed > 0.0 && energy_now >= prev {
                Some((energy_now - prev) as f32 / (elapsed * 1_000_000.0))
            } else {
                None
            }
        });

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
        procs.sort_by(|a, b| {
            b.cpu_pct
                .partial_cmp(&a.cpu_pct)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        procs.truncate(10);

        AppState {
            cpu_usage,
            cpu_temp,
            cpu_power,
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
            power_limits: self.power_limits.clone(),
        }
    }
}

fn read_rapl_energy() -> Option<u64> {
    fs::read_to_string(RAPL_ENERGY_PATH)
        .ok()?
        .trim()
        .parse()
        .ok()
}

fn push_ring(buf: &mut VecDeque<u64>, val: u64) {
    if buf.len() >= HISTORY_LEN {
        buf.pop_front();
    }
    buf.push_back(val);
}
