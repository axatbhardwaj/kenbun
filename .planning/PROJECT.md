# kenbun

## What This Is

A terminal-based system resource monitor (TUI) for Linux, designed to run on a second screen while gaming. Built as a structured Rust learning project — an experienced backend developer learning Rust through hands-on assignments.

## Core Value

Display real-time system metrics (CPU, RAM, GPU, network) in a clean terminal UI that's useful during gaming sessions.

## Requirements

### Validated

- ✓ Cargo project with startup message — Assignment 1
- ✓ AppState struct with placeholder metrics and summary display — Assignment 2

### Active

- [ ] Static TUI — render a ratatui bordered box showing app name "kenbun" + version, with AppState metrics displayed

### Out of Scope

- Event loop, keypress handling — Assignment 4
- Live sysinfo polling — Assignment 5
- Async/tokio — Assignment 6
- GPU metrics via nvml-wrapper — Assignment 7
- Sparklines — Assignment 8
- Network metrics — Assignment 9
- Temperature color thresholds — Assignment 10
- Layout polish — Assignment 11
- Config file — Assignment 12

## Context

- Assignments 1-2 complete: project compiles, AppState struct exists with placeholder data
- Dependencies already in Cargo.toml: ratatui 0.29, crossterm 0.27
- This is a learning project — the user implements code, gets reviewed
- Target: Linux with NVIDIA RTX 4070 Ti

## Constraints

- **Stack**: ratatui + crossterm (already in Cargo.toml)
- **Scope**: One assignment at a time — Assignment 3 only
- **Teaching model**: User writes the code, mentor reviews — GSD plans the assignment, user executes

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| ratatui 0.29 + crossterm 0.27 | Standard Rust TUI stack, already configured | — Pending |
| Edition 2024 | Latest Rust edition | — Pending |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd:transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd:complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-03-31 after initialization*
