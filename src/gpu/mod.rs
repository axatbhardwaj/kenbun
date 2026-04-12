#[cfg(target_os = "linux")]
mod nvidia;
#[cfg(target_os = "linux")]
mod amd;
#[cfg(target_os = "linux")]
mod intel;
#[cfg(target_os = "macos")]
mod apple;

/// GPU metrics snapshot
#[derive(Clone, Debug, Default)]
pub struct GpuState {
    pub name: String,
    pub utilization: u32,
    pub vram_used: Option<u64>,
    pub vram_total: Option<u64>,
    pub temperature: Option<u32>,
    pub power_watts: Option<f32>,
}

/// Trait for GPU monitoring backends
pub trait GpuBackend: Send {
    fn name(&self) -> &str;
    fn poll(&mut self) -> Option<GpuState>;
    fn tdp(&self) -> Option<f32>;
}

/// Auto-detect available GPU and return the appropriate backend
pub fn detect_gpu(gpu_tdp_override: Option<f32>) -> Option<Box<dyn GpuBackend>> {
    #[cfg(target_os = "linux")]
    {
        if let Some(b) = nvidia::NvidiaBackend::new(gpu_tdp_override) {
            return Some(Box::new(b));
        }
        if let Some(b) = amd::AmdBackend::new(gpu_tdp_override) {
            return Some(Box::new(b));
        }
        if let Some(b) = intel::IntelBackend::new(gpu_tdp_override) {
            return Some(Box::new(b));
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(b) = apple::AppleBackend::new(gpu_tdp_override) {
            return Some(Box::new(b));
        }
    }
    None
}
