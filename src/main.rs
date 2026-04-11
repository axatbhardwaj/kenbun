mod app;

use std::io::stdout;
use std::time::Duration;

use crossterm::ExecutableCommand;
use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Gauge, Paragraph};

use app::AppState;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;

    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut state = AppState::new();

    loop {
        state.refresh();

        terminal.draw(|frame| {
            let outer = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(3), Constraint::Min(0)])
                .split(frame.area());

            // Title bar
            let title = Paragraph::new(format!("kenbun v{}", env!("CARGO_PKG_VERSION")))
                .block(Block::bordered().title("kenbun"))
                .style(Style::default().fg(Color::Cyan));
            frame.render_widget(title, outer[0]);

            // Body: CPU gauges + RAM gauge
            let body = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(0), Constraint::Length(3)])
                .split(outer[1]);

            render_cpu_gauges(frame, &state, body[0]);
            render_ram_gauge(frame, &state, body[1]);
        })?;

        if event::poll(Duration::from_millis(500))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }
    }

    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;

    Ok(())
}

fn render_cpu_gauges(frame: &mut ratatui::Frame, state: &AppState, area: Rect) {
    let cpu_block = Block::bordered().title("CPU");
    let inner = cpu_block.inner(area);
    frame.render_widget(cpu_block, area);

    if state.cpu_usage.is_empty() {
        return;
    }

    // One row per core, each 1 line tall
    let constraints: Vec<Constraint> = state
        .cpu_usage
        .iter()
        .map(|_| Constraint::Length(1))
        .collect();
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    for (i, (&usage, &row)) in state.cpu_usage.iter().zip(rows.iter()).enumerate() {
        let ratio = (usage as f64 / 100.0).clamp(0.0, 1.0);
        let gauge = Gauge::default()
            .label(format!("CPU{i}: {usage:5.1}%"))
            .ratio(ratio)
            .gauge_style(Style::default().fg(cpu_color(usage)));
        frame.render_widget(gauge, row);
    }
}

fn render_ram_gauge(frame: &mut ratatui::Frame, state: &AppState, area: Rect) {
    let used_gb = state.ram_used as f64 / 1_073_741_824.0;
    let total_gb = state.ram_total as f64 / 1_073_741_824.0;
    let ratio = if state.ram_total > 0 {
        (state.ram_used as f64 / state.ram_total as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let gauge = Gauge::default()
        .block(Block::bordered().title("RAM"))
        .label(format!("{used_gb:.1} / {total_gb:.1} GB"))
        .ratio(ratio)
        .gauge_style(Style::default().fg(Color::Green));
    frame.render_widget(gauge, area);
}

fn cpu_color(usage: f32) -> Color {
    if usage > 80.0 {
        Color::Red
    } else if usage > 50.0 {
        Color::Yellow
    } else {
        Color::Green
    }
}
