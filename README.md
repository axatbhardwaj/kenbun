# kenbun

Terminal system resource monitor for Linux and macOS.

Designed to run on a second screen while gaming or doing heavy workloads. Shows CPU, RAM, GPU, and network metrics in real time.

## Features

- Per-core CPU utilization gauges with average
- CPU temperature and power draw
- RAM usage
- GPU metrics (utilization, VRAM, temperature, power)
  - NVIDIA (via NVML)
  - AMD (via amdgpu sysfs)
  - Intel Arc (via i915 sysfs)
  - Apple Silicon (via macmon)
- Network rx/tx rates
- 60-second sparkline history for CPU and GPU
- Top 10 processes by CPU usage
- Auto-detected TDP with dynamic power draw colors
- TOML config for refresh rate, thresholds, and colors
- CSV metrics logger for crash post-mortem analysis
- Auto-detects GPU vendor at startup
- Graceful degradation when no GPU is present

## Install

### From crates.io

```sh
cargo install kenbun
```

### From source

```sh
git clone https://github.com/axatbhardwaj/kenbun.git
cd kenbun
cargo build --release
cp target/release/kenbun ~/.local/bin/
```

### Prebuilt binaries

Download from [GitHub Releases](https://github.com/axatbhardwaj/kenbun/releases).

### Arch Linux (AUR)

```sh
yay -S kenbun
```

### macOS (Homebrew)

```sh
brew install axatbhardwaj/tap/kenbun
```

## Usage

```sh
kenbun                      # start with default config
kenbun --config path.toml   # use custom config
kenbun --version            # show version
kenbun --help               # show help
```

Press `q` to quit.

## Config

Optional config at `~/.config/kenbun/config.toml`:

```toml
refresh_ms = 500

[temp]
warn = 60.0
critical = 80.0

[power]
cpu_tdp = 125.0   # override auto-detected TDP (watts)
gpu_tdp = 285.0

[power.nvidia]
tdp = 285.0

[power.amd]
tdp = 200.0

[logging]
enabled = true
interval_secs = 5
max_size_mb = 50

[colors]
accent = "cyan"
cpu = "cyan"
gpu = "magenta"
ram = "green"
network_rx = "green"
network_tx = "blue"
```

## Requirements

- **Linux**: No special permissions needed. NVIDIA requires the NVIDIA driver (NVML).
- **macOS**: Apple Silicon only. No sudo required.

## License

MIT
