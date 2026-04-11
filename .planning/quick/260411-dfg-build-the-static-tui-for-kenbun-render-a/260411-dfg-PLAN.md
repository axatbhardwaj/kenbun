---
phase: quick
plan: 01
type: execute
wave: 1
depends_on: []
files_modified:
  - Cargo.toml
  - src/main.rs
autonomous: false
must_haves:
  truths:
    - "Running cargo run opens a fullscreen TUI showing 'kenbun' and the version"
    - "The terminal is restored to normal state when the program exits"
    - "The TUI renders a bordered box with the app name and version centered"
  artifacts:
    - path: "src/main.rs"
      provides: "Terminal init, draw, restore, showing app name + version"
      contains: "ratatui"
    - path: "Cargo.toml"
      provides: "Correct crossterm version matching ratatui 0.29"
      contains: 'crossterm = "0.28"'
  key_links:
    - from: "src/main.rs"
      to: "ratatui::Terminal"
      via: "CrosstermBackend wrapping stdout"
      pattern: "CrosstermBackend::new"
---

<objective>
Build Assignment 3 -- Static TUI: render a fullscreen ratatui terminal UI that
displays the app name "kenbun" and its version (from Cargo.toml) inside a bordered
box, then immediately exits and restores the terminal.

Purpose: First contact with ratatui + crossterm -- learning terminal setup/teardown
and basic widget rendering.

Output: A working `cargo run` that briefly shows the TUI, then exits cleanly.
</objective>

<execution_context>
@$HOME/.claude/get-shit-done/workflows/execute-plan.md
@$HOME/.claude/get-shit-done/templates/summary.md
</execution_context>

<context>
@Cargo.toml
@src/main.rs
@src/app.rs

<interfaces>
<!-- ratatui 0.29 + crossterm 0.28 initialization pattern -->
<!--
  crossterm::terminal::{enable_raw_mode, disable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen}
  crossterm::execute!(stdout, EnterAlternateScreen)
  ratatui::Terminal::new(CrosstermBackend::new(stdout))
  terminal.draw(|frame| { ... })
  frame.render_widget(widget, area)

  Key widgets: Block, Paragraph
  ratatui::widgets::{Block, Paragraph}
  ratatui::layout::Alignment
  ratatui::style::{Style, Color}
  Block::bordered().title("...")
  Paragraph::new("text").block(block).alignment(Alignment::Center)
-->
</interfaces>
</context>

<tasks>

<task type="auto">
  <name>Task 1: Fix crossterm version and implement static TUI</name>
  <files>Cargo.toml, src/main.rs</files>
  <action>
1. In Cargo.toml, change `crossterm = "0.27"` to `crossterm = "0.28"` so the
   user's direct crossterm dependency matches what ratatui 0.29 uses internally
   (avoids two crossterm versions in the dependency tree).

2. Rewrite src/main.rs to render a static TUI:

   a) Terminal setup:
      - Call `crossterm::terminal::enable_raw_mode()`
      - Use `crossterm::execute!(stdout(), EnterAlternateScreen)` to enter alternate screen
      - Create `Terminal::new(CrosstermBackend::new(stdout()))` for the ratatui terminal

   b) Draw one frame:
      - Call `terminal.draw(|frame| { ... })`
      - Inside the closure, create a `Block::bordered()` with title "kenbun"
      - Create a `Paragraph` widget showing "kenbun v0.1.0" (use `env!("CARGO_PKG_VERSION")` macro
        to pull version from Cargo.toml at compile time instead of the hardcoded VERSION const)
      - Center the paragraph text with `Alignment::Center`
      - Render the paragraph with the block into `frame.area()`

   c) Wait briefly so the user can see the TUI:
      - Use `std::thread::sleep(std::time::Duration::from_secs(2))` to hold the screen
        for 2 seconds (the event loop comes in Assignment 4)

   d) Terminal teardown:
      - Call `crossterm::terminal::disable_raw_mode()`
      - Use `crossterm::execute!(stdout(), LeaveAlternateScreen)` to leave alternate screen

   e) Error handling: Use `Result<(), Box<dyn std::error::Error>>` as main's return type
      and propagate errors with `?`. This is idiomatic Rust for small programs.

   f) Remove the `mod app` and `use app::AppState` lines -- the AppState struct is not
      needed for this assignment (it will return in Assignment 5). Keep app.rs on disk
      but do not import it.

   Note: The program should NOT use any `println!` -- all output goes through ratatui's
   terminal abstraction.
  </action>
  <verify>
    <automated>cargo build 2>&1 && echo "BUILD OK"</automated>
  </verify>
  <done>
    - `cargo build` compiles without errors or warnings
    - `cargo run` opens a fullscreen alternate-screen TUI
    - A bordered box appears with "kenbun" as the title
    - The version string "kenbun v{version}" is centered inside the box
    - After 2 seconds the terminal restores to normal
    - No println! output -- all rendering through ratatui
  </done>
</task>

<task type="checkpoint:human-verify" gate="blocking">
  <name>Task 2: Verify TUI renders correctly</name>
  <files>n/a</files>
  <action>
  User visually verifies the static TUI output by running the program.
  </action>
  <verify>User confirms visual output matches expectations.</verify>
  <done>User approves the TUI rendering.</done>
  <what-built>Static TUI rendering with ratatui -- bordered box showing "kenbun" and version, 2-second display, clean terminal restore.</what-built>
  <how-to-verify>
    1. Run `cargo run` in the terminal
    2. Verify: A fullscreen TUI appears with a bordered box
    3. Verify: The box title says "kenbun"
    4. Verify: Inside the box, centered text shows "kenbun v0.1.0"
    5. Verify: After ~2 seconds, the terminal returns to normal with no visual artifacts
    6. Verify: No text printed to stdout before or after the TUI
  </how-to-verify>
  <resume-signal>Type "approved" or describe issues</resume-signal>
</task>

</tasks>

<verification>
- `cargo build` succeeds with zero errors and zero warnings
- `cargo run` displays the TUI and exits cleanly
- Terminal state is fully restored after exit (no garbled text, cursor visible)
</verification>

<success_criteria>
Running `cargo run` shows a bordered ratatui TUI with "kenbun" title and centered
version string, holds for 2 seconds, then cleanly restores the terminal. No warnings,
no panics, no residual terminal state issues.
</success_criteria>

<output>
After completion, create `.planning/quick/260411-dfg-build-the-static-tui-for-kenbun-render-a/260411-dfg-SUMMARY.md`
</output>
