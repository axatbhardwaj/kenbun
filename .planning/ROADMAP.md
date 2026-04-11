# Roadmap: kenbun — Assignment 3

## Overview

One phase: get a static ratatui TUI on screen showing the app identity and AppState metrics. The terminal initializes cleanly, renders a bordered box with name, version, and metric values, then restores the terminal state on exit. No interaction, no live data — just a working TUI skeleton.

## Phases

- [ ] **Phase 1: Static TUI** - Render a bordered ratatui box showing "kenbun", version, and AppState metrics

## Phase Details

### Phase 1: Static TUI
**Goal**: The terminal renders a static TUI displaying app identity and system metrics, with clean setup and teardown
**Depends on**: Nothing (first phase)
**Requirements**: TUI-01, TUI-02, RENDER-01, RENDER-02, RENDER-03, CODE-01, CODE-02
**Success Criteria** (what must be TRUE):
  1. Running `cargo run` draws a bordered box that fills the terminal
  2. The box contains the app name "kenbun" and its version number
  3. The box contains CPU, RAM, and GPU placeholder values from AppState
  4. After the program exits, the terminal is fully restored (no corruption, cursor visible, normal input)
  5. The code compiles without warnings and TUI setup/teardown is not mixed into main business logic
**Plans**: TBD

## Progress

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Static TUI | 0/TBD | Not started | - |
