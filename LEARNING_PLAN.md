# kenbun — Learning Plan

TUI system resource monitor for Linux, built as a structured Rust learning project.

## Assignment Progress

- [x] **1. Hello Rust** — cargo project setup, main.rs, println, cargo run
- [x] **2. Structs** — AppState struct with placeholder metrics, impl block, format!
- [ ] **3. Static TUI** — render a ratatui bordered box with app name + metrics
- [ ] **4. Event loop** — 500ms tick loop, quit on 'q' keypress
- [ ] **5. CPU + RAM** — poll sysinfo, store in AppState, render as gauges
- [ ] **6. Async refactor** — move polling to a tokio task
- [ ] **7. GPU metrics** — nvml-wrapper for GPU util/VRAM/temp/power
- [ ] **8. Sparklines** — ring buffer for 60s of CPU + GPU history
- [ ] **9. Network** — rx/tx rates via sysinfo
- [ ] **10. Temps** — CPU + GPU temps with color thresholds (green/yellow/red)
- [ ] **11. Layout polish** — multi-panel layout, borders, styled text
- [ ] **12. Config file** — TOML config for refresh rate, thresholds, colors

## Concepts Learned

### Assignment 1
- `cargo init`, `cargo run`
- `const`, `&str`, `println!` macro, string interpolation with `{}`

### Assignment 2
- `struct` (data) + `impl` (behavior) = Rust's answer to classes
- `&self` (borrow read-only) vs `self` (take ownership)
- `Self` as type alias inside `impl` blocks
- `::` for associated functions vs `.` for methods
- `format!` macro, float formatting `{:.2}`
- `as` for type casting (u64 → f64)
- `const` at module level
- `mod` and `use` for module system
- Ownership: a value has one owner, moves transfer ownership
- Generics syntax `<T>` — "of T"
- `Result<Ok, Err>` and the `?` operator
