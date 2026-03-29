# kenbun — Setup Instructions

## Prerequisites
- Rust toolchain: `rustup` with stable channel
- GitHub CLI: `gh` (authenticated)

## Clone and run
```bash
gh repo clone kenbun
cd kenbun
cargo run
```

## Resume development on another machine
```bash
git clone git@github.com:<your-username>/kenbun.git
cd kenbun
cargo run
```

## Project structure
```
kenbun/
├── Cargo.toml          # dependencies and project metadata
├── src/
│   ├── main.rs         # entry point, module declarations
│   └── app.rs          # AppState struct and methods
├── LEARNING_PLAN.md    # assignment progress and concepts learned
└── SETUP.md            # this file
```

## Current assignment
Assignment 3 — Static TUI (ratatui + crossterm)

## Useful commands
```bash
cargo run               # compile and run
cargo check             # type-check without building (faster)
cargo build             # compile without running
cargo clippy            # linter — catches common mistakes
rustfmt src/main.rs     # auto-format a file
```
