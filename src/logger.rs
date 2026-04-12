use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use crate::app::AppState;
use crate::config::LoggingConfig;

pub struct MetricsLogger {
    file: File,
    path: PathBuf,
    max_bytes: u64,
    wrote_header: bool,
}

impl MetricsLogger {
    pub fn new(cfg: &LoggingConfig) -> Option<Self> {
        if !cfg.enabled {
            return None;
        }

        let dir = log_dir();
        fs::create_dir_all(&dir).ok()?;

        let path = dir.join("metrics.csv");
        let exists = path.exists();
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .ok()?;

        Some(Self {
            file,
            path,
            max_bytes: cfg.max_size_mb * 1_048_576,
            wrote_header: exists,
        })
    }

    pub fn log(&mut self, state: &AppState) {
        self.rotate_if_needed();

        if !self.wrote_header {
            let _ = writeln!(
                self.file,
                "timestamp,cpu_avg_pct,cpu_temp_c,cpu_power_w,ram_used_bytes,ram_total_bytes,gpu_util_pct,gpu_temp_c,gpu_power_w,gpu_vram_used,gpu_vram_total,net_rx_bytes,net_tx_bytes,top_process"
            );
            self.wrote_header = true;
        }

        let now = chrono_timestamp();

        let cpu_avg = if state.cpu_usage.is_empty() {
            0.0
        } else {
            state.cpu_usage.iter().sum::<f32>() / state.cpu_usage.len() as f32
        };

        let cpu_temp = state.cpu_temp.map(|t| format!("{t:.1}")).unwrap_or_default();
        let cpu_power = state.cpu_power.map(|w| format!("{w:.1}")).unwrap_or_default();

        let (gpu_util, gpu_temp, gpu_power, gpu_vram_used, gpu_vram_total) = match &state.gpu {
            Some(g) => (
                format!("{}", g.utilization),
                g.temperature.map(|t| format!("{t}")).unwrap_or_default(),
                g.power_watts.map(|w| format!("{w:.1}")).unwrap_or_default(),
                g.vram_used.map(|v| format!("{v}")).unwrap_or_default(),
                g.vram_total.map(|v| format!("{v}")).unwrap_or_default(),
            ),
            None => (String::new(), String::new(), String::new(), String::new(), String::new()),
        };

        let top_proc = state
            .top_processes
            .first()
            .map(|p| format!("{}({:.1}%)", p.name, p.cpu_pct))
            .unwrap_or_default();

        let _ = writeln!(
            self.file,
            "{now},{cpu_avg:.1},{cpu_temp},{cpu_power},{},{},{gpu_util},{gpu_temp},{gpu_power},{gpu_vram_used},{gpu_vram_total},{},{},{top_proc}",
            state.ram_used,
            state.ram_total,
            state.net.rx_bytes_sec,
            state.net.tx_bytes_sec,
        );
    }

    fn rotate_if_needed(&mut self) {
        let size = fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        if size < self.max_bytes {
            return;
        }

        // Rotate: current -> .1, .1 -> .2 (keep 2 backups)
        let p1 = self.path.with_extension("csv.1");
        let p2 = self.path.with_extension("csv.2");
        let _ = fs::rename(&p1, &p2);
        let _ = fs::rename(&self.path, &p1);

        if let Ok(f) = OpenOptions::new().create(true).append(true).open(&self.path) {
            self.file = f;
            self.wrote_header = false;
        }
    }
}

fn log_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("kenbun")
}

fn chrono_timestamp() -> String {
    // Use system time formatted as ISO 8601
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs();
    let hours = (secs % 86400) / 3600;
    let mins = (secs % 3600) / 60;
    let s = secs % 60;
    // Date calculation from unix timestamp
    let days = secs / 86400;
    let (year, month, day) = days_to_date(days);
    format!("{year:04}-{month:02}-{day:02}T{hours:02}:{mins:02}:{s:02}")
}

fn days_to_date(days: u64) -> (u64, u64, u64) {
    // Civil calendar from days since epoch (algorithm by Howard Hinnant)
    let z = days + 719468;
    let era = z / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
