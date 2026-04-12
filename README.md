# kenbun

Terminal system resource monitor for Linux.

Designed to run on a second screen while gaming or doing heavy workloads. Shows CPU, RAM, GPU, and network metrics in real time.

## Features

- Per-core CPU utilization gauges with average
- CPU temperature and power draw
- RAM usage
- GPU metrics (utilization, VRAM, temperature, power)
  - NVIDIA (via NVML)
  - AMD (via amdgpu sysfs)
  - Intel Arc (via i915 sysfs)
- Network rx/tx rates
- 60-second sparkline history for CPU and GPU
- Top 10 processes by CPU usage
- Auto-detected TDP with dynamic power draw colors
- TOML config for refresh rate, thresholds, and colors
- CSV metrics logger for crash post-mortem analysis
- Auto-detects GPU vendor at startup
- Graceful degradation when no GPU is present

## Install

```sh
cargo install kenbun
sudo setcap cap_dac_read_search+ep ~/.cargo/bin/kenbun
```

The `setcap` command grants kenbun permission to read CPU power sensors (Intel RAPL). Without it, everything works except CPU power draw will not be shown.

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

- Linux only
- NVIDIA GPU monitoring requires the NVIDIA driver (NVML)
- CPU power draw requires `cap_dac_read_search` capability (set during install)

## License

MIT
