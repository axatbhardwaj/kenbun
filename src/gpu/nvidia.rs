use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;

use super::{GpuBackend, GpuState};

pub struct NvidiaBackend {
    nvml: Nvml,
    device_name: String,
    tdp: Option<f32>,
}

impl NvidiaBackend {
    pub fn new(gpu_tdp_override: Option<f32>) -> Option<Self> {
        let nvml = Nvml::init().ok()?;
        let device = nvml.device_by_index(0).ok()?;
        let device_name = device.name().ok()?;
        let tdp = gpu_tdp_override.or_else(|| {
            let limit_mw = device.power_management_limit().ok()?;
            Some(limit_mw as f32 / 1000.0)
        });
        Some(Self {
            nvml,
            device_name,
            tdp,
        })
    }
}

impl GpuBackend for NvidiaBackend {
    fn name(&self) -> &str {
        &self.device_name
    }

    fn poll(&mut self) -> Option<GpuState> {
        let device = self.nvml.device_by_index(0).ok()?;
        let util = device.utilization_rates().ok()?;
        let mem = device.memory_info().ok()?;
        let temp = device.temperature(TemperatureSensor::Gpu).ok()?;
        let power_mw = device.power_usage().ok()?;

        Some(GpuState {
            name: self.device_name.clone(),
            utilization: util.gpu,
            vram_used: Some(mem.used),
            vram_total: Some(mem.total),
            temperature: Some(temp),
            power_watts: Some(power_mw as f32 / 1000.0),
        })
    }

    fn tdp(&self) -> Option<f32> {
        self.tdp
    }
}
