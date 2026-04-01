# Requirements: kenbun — Assignment 3

**Defined:** 2026-03-31
**Core Value:** Render a static TUI showing app identity and system metrics

## v1 Requirements

### TUI Setup

- [ ] **TUI-01**: Program initializes a ratatui terminal with crossterm backend
- [ ] **TUI-02**: Program restores terminal state on exit (no corrupted terminal)

### Rendering

- [ ] **RENDER-01**: A bordered box is rendered filling the terminal
- [ ] **RENDER-02**: App name "kenbun" and version are displayed inside the box
- [ ] **RENDER-03**: AppState metrics (CPU, RAM, GPU) are displayed inside the box

### Code Quality

- [ ] **CODE-01**: TUI setup/teardown logic is separated from main business logic
- [ ] **CODE-02**: Compiles without warnings

## v2 Requirements

### Event Loop (Assignment 4)

- **EVNT-01**: 500ms tick refresh loop
- **EVNT-02**: Quit on 'q' keypress

## Out of Scope

| Feature | Reason |
|---------|--------|
| Live metric polling | Assignment 5 — requires sysinfo |
| Keyboard input handling | Assignment 4 — event loop |
| Multiple panels/layout | Assignment 11 — layout polish |
| Colors/styling | Assignment 10-11 — temps + polish |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| TUI-01 | Phase 1 | Pending |
| TUI-02 | Phase 1 | Pending |
| RENDER-01 | Phase 1 | Pending |
| RENDER-02 | Phase 1 | Pending |
| RENDER-03 | Phase 1 | Pending |
| CODE-01 | Phase 1 | Pending |
| CODE-02 | Phase 1 | Pending |

**Coverage:**
- v1 requirements: 7 total
- Mapped to phases: 7
- Unmapped: 0 ✓

---
*Requirements defined: 2026-03-31*
*Last updated: 2026-03-31 — traceability confirmed after roadmap creation*
