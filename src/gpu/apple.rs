use super::{GpuBackend, GpuState};

pub struct AppleBackend {
    sampler: macmon::Sampler,
    tdp: Option<f32>,
}

impl AppleBackend {
    pub fn new(gpu_tdp_override: Option<f32>) -> Option<Self> {
        let sampler = macmon::Sampler::new().ok()?;
        Some(Self {
            sampler,
            tdp: gpu_tdp_override,
        })
    }
}

impl GpuBackend for AppleBackend {
    fn name(&self) -> &str {
        "Apple Silicon GPU"
    }

    fn poll(&mut self) -> Option<GpuState> {
        let metrics = self.sampler.get_metrics(100).ok()?;
        Some(GpuState {
            name: "Apple Silicon GPU".to_string(),
            utilization: (metrics.gpu_usage.1 * 100.0) as u32,
            vram_used: None,
            vram_total: None,
            temperature: Some(metrics.temp.gpu_temp_avg as u32),
            power_watts: Some(metrics.gpu_power),
        })
    }

    fn tdp(&self) -> Option<f32> {
        self.tdp
    }
}
