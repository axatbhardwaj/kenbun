# Roadmap: kenbun v1.0

## Overview

Build a complete TUI system resource monitor for Linux gaming. Ten phases covering terminal rendering, event handling, system metrics polling (CPU, RAM, GPU, network), async architecture, sparkline history, temperature thresholds, layout polish, and configuration.

## Phases

- [ ] **Phase 1: Static TUI** — Finish bordered box with app name, version, and AppState metrics display
- [ ] **Phase 2: Event Loop** — Add 500ms tick refresh loop, quit on 'q' keypress
- [ ] **Phase 3: CPU + RAM Polling** — Poll sysinfo for live CPU/RAM, render as gauges
- [ ] **Phase 4: Async Refactor** — Move polling to tokio tasks, async event loop
- [ ] **Phase 5: GPU Metrics** — NVIDIA GPU util/VRAM/temp/power via nvml-wrapper
- [ ] **Phase 6: Sparklines** — Ring buffer for 60s CPU + GPU history, render sparkline widgets
- [ ] **Phase 7: Network** — Network rx/tx byte rates via sysinfo
- [ ] **Phase 8: Temperature Colors** — Color thresholds for CPU + GPU temps (green/yellow/red)
- [ ] **Phase 9: Layout Polish** — Multi-panel layout with aligned columns, borders, styled text
- [ ] **Phase 10: Config File** — TOML config for refresh rate, thresholds, color scheme

## Phase Details

### Phase 1: Static TUI
**Goal**: Display a bordered ratatui box showing "kenbun", version, and AppState placeholder metrics. Clean terminal setup/teardown.
**Depends on**: Nothing (first phase)
**Success Criteria**:
  1. `cargo run` draws a bordered box filling the terminal
  2. Box shows app name "kenbun" and version
  3. Box shows CPU, RAM, GPU placeholder values from AppState
  4. Terminal fully restored after exit
  5. Compiles without warnings

### Phase 2: Event Loop
**Goal**: Replace the 2-second sleep with a proper event loop — 500ms tick for redraws, 'q' keypress to quit.
**Depends on**: Phase 1
**Success Criteria**:
  1. TUI redraws every 500ms
  2. Pressing 'q' exits cleanly
  3. Terminal restored after quit
  4. No busy-waiting — uses crossterm event polling

### Phase 3: CPU + RAM Polling
**Goal**: Poll real CPU and RAM metrics via sysinfo crate, store in AppState, render as gauge widgets.
**Depends on**: Phase 2
**Success Criteria**:
  1. CPU usage per-core displayed as gauge bars
  2. RAM used/total displayed as a gauge
  3. Values update every tick (500ms)
  4. sysinfo dependency added to Cargo.toml

### Phase 4: Async Refactor
**Goal**: Move metric polling to a tokio async task, separate from the render loop. Main loop reads from a shared state.
**Depends on**: Phase 3
**Success Criteria**:
  1. tokio runtime drives the application
  2. Metric polling runs in a separate async task
  3. Render loop reads shared AppState (Arc<Mutex> or channel)
  4. Polling interval configurable (default 1s)
  5. UI responsiveness unaffected by polling

### Phase 5: GPU Metrics
**Goal**: Read NVIDIA GPU metrics (utilization, VRAM used/total, temperature, power draw) via nvml-wrapper. Display in TUI.
**Depends on**: Phase 4
**Success Criteria**:
  1. GPU utilization percentage displayed
  2. VRAM used/total displayed
  3. GPU temperature displayed
  4. GPU power draw displayed
  5. Graceful fallback if NVML unavailable

### Phase 6: Sparklines
**Goal**: Ring buffer storing last 60 seconds of CPU and GPU utilization history. Render as sparkline widgets.
**Depends on**: Phase 5
**Success Criteria**:
  1. CPU history sparkline shows last 60 data points
  2. GPU history sparkline shows last 60 data points
  3. Ring buffer wraps correctly at capacity
  4. Sparklines update each tick

### Phase 7: Network
**Goal**: Display network rx/tx byte rates (bytes/sec) via sysinfo. Show current throughput.
**Depends on**: Phase 6
**Success Criteria**:
  1. Network receive rate displayed (human-readable: KB/s, MB/s)
  2. Network transmit rate displayed
  3. Rate calculated as delta between polls
  4. Interface auto-detected or configurable

### Phase 8: Temperature Colors
**Goal**: Color-coded temperature display for CPU and GPU — green (normal), yellow (warm), red (hot).
**Depends on**: Phase 7
**Success Criteria**:
  1. CPU temp displayed with color based on threshold
  2. GPU temp displayed with color based on threshold
  3. Green < 60°C, Yellow 60-80°C, Red > 80°C (defaults)
  4. Thresholds work for both CPU and GPU

### Phase 9: Layout Polish
**Goal**: Professional multi-panel layout — CPU section, GPU section, memory, network. Aligned columns, borders, styled headers.
**Depends on**: Phase 8
**Success Criteria**:
  1. Distinct panels for CPU, GPU, Memory, Network
  2. Consistent borders and spacing
  3. Section headers styled with bold/color
  4. Layout adapts to terminal size (responsive)
  5. Sparklines positioned within their respective panels

### Phase 10: Config File
**Goal**: TOML configuration file for refresh rate, temperature thresholds, and color scheme.
**Depends on**: Phase 9
**Success Criteria**:
  1. Config loaded from `~/.config/kenbun/config.toml`
  2. Refresh rate configurable (default 500ms)
  3. Temperature thresholds configurable
  4. Color scheme configurable (at least warm/cool/custom)
  5. Missing config file uses sensible defaults
  6. Invalid config produces helpful error message

## Progress

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Static TUI | 0/TBD | Not started | - |
| 2. Event Loop | 0/TBD | Not started | - |
| 3. CPU + RAM Polling | 0/TBD | Not started | - |
| 4. Async Refactor | 0/TBD | Not started | - |
| 5. GPU Metrics | 0/TBD | Not started | - |
| 6. Sparklines | 0/TBD | Not started | - |
| 7. Network | 0/TBD | Not started | - |
| 8. Temperature Colors | 0/TBD | Not started | - |
| 9. Layout Polish | 0/TBD | Not started | - |
| 10. Config File | 0/TBD | Not started | - |
