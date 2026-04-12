use std::fs;
use std::path::{Path, PathBuf};

use super::{GpuBackend, GpuState};

pub struct AmdBackend {
    device_path: PathBuf,
    hwmon_path: PathBuf,
    device_name: String,
    tdp: Option<f32>,
}

impl AmdBackend {
    pub fn new(gpu_tdp_override: Option<f32>) -> Option<Self> {
        let device_path = find_amd_card()?;
        let hwmon_path = find_hwmon(&device_path)?;

        let device_name = fs::read_to_string(device_path.join("product_name"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "AMD GPU".to_string());

        let tdp = gpu_tdp_override.or_else(|| {
            let uw: u64 = fs::read_to_string(hwmon_path.join("power1_cap"))
                .ok()?
                .trim()
                .parse()
                .ok()?;
            Some(uw as f32 / 1_000_000.0)
        });

        Some(Self {
            device_path,
            hwmon_path,
            device_name,
            tdp,
        })
    }
}

impl GpuBackend for AmdBackend {
    fn name(&self) -> &str {
        &self.device_name
    }

    fn poll(&mut self) -> Option<GpuState> {
        let utilization = read_sysfs_u32(&self.device_path.join("gpu_busy_percent")).unwrap_or(0);
        let vram_used = read_sysfs_u64(&self.device_path.join("mem_info_vram_used"));
        let vram_total = read_sysfs_u64(&self.device_path.join("mem_info_vram_total"));
        let temperature =
            read_sysfs_u64(&self.hwmon_path.join("temp1_input")).map(|t| (t / 1000) as u32);
        let power_watts = read_sysfs_u64(&self.hwmon_path.join("power1_average"))
            .map(|uw| uw as f32 / 1_000_000.0);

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

fn find_amd_card() -> Option<PathBuf> {
    for entry in fs::read_dir("/sys/class/drm").ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let device_path = entry.path().join("device");
        if let Ok(vendor) = fs::read_to_string(device_path.join("vendor"))
            && vendor.trim() == "0x1002"
        {
            return Some(device_path);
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
