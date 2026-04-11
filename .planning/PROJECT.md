# kenbun

## What This Is

A terminal-based system resource monitor (TUI) for Linux, designed to run on a second screen while gaming. Built with Rust using ratatui + crossterm for the UI, sysinfo for CPU/RAM/network, nvml-wrapper for NVIDIA GPU metrics, and tokio for async polling.

## Core Value

Display real-time system metrics (CPU, RAM, GPU, network) in a clean terminal UI that's useful during gaming sessions.

## Requirements

### Validated

- ✓ Cargo project with startup message — Assignment 1
- ✓ AppState struct with placeholder metrics and summary display — Assignment 2

### Active

- [ ] Static TUI with bordered box, app name, version, metrics — Phase 1
- [ ] Event loop with 500ms tick, 'q' to quit — Phase 2
- [ ] CPU + RAM polling via sysinfo, gauge widgets — Phase 3
- [ ] Async refactor with tokio tasks — Phase 4
- [ ] GPU metrics via nvml-wrapper — Phase 5
- [ ] Sparklines with 60s ring buffer history — Phase 6
- [ ] Network rx/tx rates — Phase 7
- [ ] Temperature color thresholds (green/yellow/red) — Phase 8
- [ ] Multi-panel layout polish — Phase 9
- [ ] TOML config file — Phase 10

### Out of Scope

None — all assignments are now in scope.

## Context

- Assignments 1-2 complete: project compiles, AppState struct exists with placeholder data
- Dependencies in Cargo.toml: ratatui 0.29, crossterm 0.27
- Target: Linux with NVIDIA RTX 4070 Ti
- Building autonomously — no longer assignment-by-assignment

## Constraints

- **Stack**: ratatui + crossterm, sysinfo, nvml-wrapper, tokio
- **Target OS**: Linux (procfs-based metrics)
- **GPU**: NVIDIA (NVML)

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| ratatui 0.29 + crossterm | Standard Rust TUI stack | Configured |
| Edition 2024 | Latest Rust edition | Configured |
| sysinfo for CPU/RAM/network | Widely used, cross-platform | Pending |
| nvml-wrapper for GPU | Direct NVML bindings for NVIDIA | Pending |
| tokio for async | De facto Rust async runtime | Pending |
| toml for config | Standard Rust config format | Pending |

## Evolution

This document evolves at phase transitions and milestone boundaries.

---
*Last updated: 2026-04-11 — expanded to full v1.0 scope*
