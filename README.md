# kenbun

> **Archived.** This was a learning project for Rust and TUI development. [btop++](https://github.com/aristocratos/btop) now supports NVIDIA, AMD, and Intel GPUs natively (since v1.4.0) — use that instead.

A terminal system resource monitor for Linux, built with Rust using ratatui, sysinfo, and nvml-wrapper.

## What it does

- Per-core CPU gauges, temperature, power draw
- GPU metrics (NVIDIA, AMD, Intel Arc) with auto-detection
- RAM, network rx/tx, sparkline history, top processes
- TOML config, CSV metrics logger, TDP-aware power colors

## What I learned

- Rust ownership and borrowing in practice (shared state via `Arc<Mutex<>>`)
- Async polling with tokio tasks
- Trait objects for runtime polymorphism (GPU vendor abstraction)
- Conditional compilation with `#[cfg(target_os)]`
- sysfs interfaces for hardware monitoring on Linux
- Publishing to crates.io with CI/CD via GitHub Actions

## License

MIT
