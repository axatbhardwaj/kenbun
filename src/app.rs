use std::collections::VecDeque;
use std::time::Instant;

use sysinfo::{Components, Networks, ProcessesToUpdate, System};

use crate::gpu::{self, GpuBackend, GpuState};

#[cfg(target_os = "linux")]
const RAPL_ENERGY_PATH: &str = "/sys/class/powercap/intel-rapl:0/energy_uj";
#[cfg(target_os = "linux")]
const RAPL_PL1_PATH: &str = "/sys/class/powercap/intel-rapl:0/constraint_0_power_limit_uw";

const HISTORY_LEN: usize = 60;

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
    pub gpu_name: Option<String>,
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
            gpu_name: None,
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
    gpu_backend: Option<Box<dyn GpuBackend>>,
    cpu_history: VecDeque<u64>,
    gpu_history: VecDeque<u64>,
    #[cfg(target_os = "linux")]
    prev_energy_uj: Option<u64>,
    #[cfg(target_os = "linux")]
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
        let gpu_backend = gpu::detect_gpu(gpu_tdp_override);

        // Auto-detect CPU TDP from RAPL PL1 (Linux only, world-readable)
        #[cfg(target_os = "linux")]
        let cpu_tdp = cpu_tdp_override.or_else(|| {
            let uw: u64 = std::fs::read_to_string(RAPL_PL1_PATH)
                .ok()?
                .trim()
                .parse()
                .ok()?;
            Some(uw as f32 / 1_000_000.0)
        });
        #[cfg(not(target_os = "linux"))]
        let cpu_tdp = cpu_tdp_override;

        let gpu_tdp = gpu_backend.as_ref().and_then(|b| b.tdp());

        #[cfg(target_os = "linux")]
        let prev_energy_uj = read_rapl_energy();

        Self {
            sys,
            components,
            networks,
            gpu_backend,
            cpu_history: VecDeque::with_capacity(HISTORY_LEN),
            gpu_history: VecDeque::with_capacity(HISTORY_LEN),
            #[cfg(target_os = "linux")]
            prev_energy_uj,
            #[cfg(target_os = "linux")]
            prev_energy_time: Instant::now(),
            power_limits: PowerLimits { cpu_tdp, gpu_tdp },
        }
    }

    pub fn gpu_name(&self) -> Option<&str> {
        self.gpu_backend.as_ref().map(|b| b.name())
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

        let cpu_power = self.poll_cpu_power();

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

        let gpu = self.gpu_backend.as_mut().and_then(|b| b.poll());
        let gpu_name = self.gpu_backend.as_ref().map(|b| b.name().to_string());

        if let Some(ref g) = gpu {
            push_ring(&mut self.gpu_history, g.utilization as u64);
        }

        let (rx, tx) = self
            .networks
            .list()
            .iter()
            .filter(|(name, _)| *name != "lo" && *name != "lo0")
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
            gpu_name,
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

    #[cfg(target_os = "linux")]
    fn poll_cpu_power(&mut self) -> Option<f32> {
        let energy_now = read_rapl_energy()?;
        let prev = self.prev_energy_uj?;
        let elapsed = self.prev_energy_time.elapsed().as_secs_f32();
        self.prev_energy_uj = Some(energy_now);
        self.prev_energy_time = Instant::now();
        if elapsed > 0.0 && energy_now >= prev {
            Some((energy_now - prev) as f32 / (elapsed * 1_000_000.0))
        } else {
            None
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn poll_cpu_power(&mut self) -> Option<f32> {
        None
    }
}

#[cfg(target_os = "linux")]
fn read_rapl_energy() -> Option<u64> {
    std::fs::read_to_string(RAPL_ENERGY_PATH)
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
