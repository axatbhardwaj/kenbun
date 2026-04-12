use std::fs;
use std::path::{Path, PathBuf};

use super::{GpuBackend, GpuState};

pub struct IntelBackend {
    card_path: PathBuf,
    device_path: PathBuf,
    hwmon_path: Option<PathBuf>,
    device_name: String,
    tdp: Option<f32>,
}

impl IntelBackend {
    pub fn new(gpu_tdp_override: Option<f32>) -> Option<Self> {
        let (card_path, device_path) = find_intel_gpu()?;
        let hwmon_path = find_hwmon(&device_path);

        let device_name = fs::read_to_string(device_path.join("product_name"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "Intel GPU".to_string());

        let tdp = gpu_tdp_override.or_else(|| {
            let hp = hwmon_path.as_ref()?;
            let uw: u64 = fs::read_to_string(hp.join("power1_cap"))
                .ok()?
                .trim()
                .parse()
                .ok()?;
            Some(uw as f32 / 1_000_000.0)
        });

        Some(Self {
            card_path,
            device_path,
            hwmon_path,
            device_name,
            tdp,
        })
    }
}

impl GpuBackend for IntelBackend {
    fn name(&self) -> &str {
        &self.device_name
    }

    fn poll(&mut self) -> Option<GpuState> {
        // Try direct gpu_busy_percent (xe driver), then frequency-based estimate
        let utilization = read_sysfs_u32(&self.device_path.join("gpu_busy_percent"))
            .or_else(|| {
                let cur = read_sysfs_u32(&self.card_path.join("gt_cur_freq_mhz"))?;
                let max = read_sysfs_u32(&self.card_path.join("gt_max_freq_mhz"))?;
                if max > 0 {
                    Some((cur * 100) / max)
                } else {
                    None
                }
            })
            .unwrap_or(0);

        let vram_used = read_sysfs_u64(&self.device_path.join("mem_info_vram_used"));
        let vram_total = read_sysfs_u64(&self.device_path.join("mem_info_vram_total"));

        let (temperature, power_watts) = if let Some(ref hp) = self.hwmon_path {
            let temp = read_sysfs_u64(&hp.join("temp1_input")).map(|t| (t / 1000) as u32);
            let power = read_sysfs_u64(&hp.join("power1_average"))
                .or_else(|| read_sysfs_u64(&hp.join("power1_input")))
                .map(|uw| uw as f32 / 1_000_000.0);
            (temp, power)
        } else {
            (None, None)
        };

        Some(GpuState {
            name: self.device_name.clone(),
            utilization,
            vram_used,
            vram_total,
            temperature,
            power_watts,
        })
    }

    fn tdp(&self) -> Option<f32> {
        self.tdp
    }
}

fn find_intel_gpu() -> Option<(PathBuf, PathBuf)> {
    for entry in fs::read_dir("/sys/class/drm").ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let device_path = entry.path().join("device");
        let Ok(vendor) = fs::read_to_string(device_path.join("vendor")) else {
            continue;
        };
        if vendor.trim() != "0x8086" {
            continue;
        }
        if device_path.join("hwmon").exists() || entry.path().join("gt_cur_freq_mhz").exists() {
            return Some((entry.path(), device_path));
        }
    }
    None
}

fn find_hwmon(device_path: &Path) -> Option<PathBuf> {
    let hwmon_dir = device_path.join("hwmon");
    let entry = fs::read_dir(hwmon_dir).ok()?.next()?.ok()?;
    Some(entry.path())
}

fn read_sysfs_u32(path: &Path) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn read_sysfs_u64(path: &Path) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}
