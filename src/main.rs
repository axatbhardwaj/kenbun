mod app;
mod config;

use std::io::stdout;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crossterm::ExecutableCommand;
use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Gauge, Paragraph, Row, Sparkline, Table};

use app::{AppState, Poller};
use config::{Config, parse_color};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = Config::load();

    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;

    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let shared_state = Arc::new(Mutex::new(AppState::default()));

    let poll_state = Arc::clone(&shared_state);
    let poll_interval = cfg.refresh_ms.max(100);
    tokio::spawn(async move {
        let mut poller = Poller::new();
        let mut interval = tokio::time::interval(Duration::from_millis(poll_interval));
        loop {
            interval.tick().await;
            let snapshot = poller.poll();
            *poll_state.lock().unwrap() = snapshot;
        }
    });

    let accent = parse_color(&cfg.colors.accent);
    let cpu_color_cfg = parse_color(&cfg.colors.cpu);
    let gpu_color_cfg = parse_color(&cfg.colors.gpu);
    let net_rx_color = parse_color(&cfg.colors.network_rx);
    let net_tx_color = parse_color(&cfg.colors.network_tx);
    let temp_warn = cfg.temp.warn;
    let temp_crit = cfg.temp.critical;

    loop {
        {
            let state = shared_state.lock().unwrap();
            terminal.draw(|frame| {
                let rows = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(3),
                        Constraint::Min(8),
                        Constraint::Length(3),
                        Constraint::Length(5),
                        Constraint::Length(4),
                        Constraint::Length(14),
                        Constraint::Length(1),
                    ])
                    .split(frame.area());

                // Title
                let title = Paragraph::new(format!(
                    " kenbun v{}  —  system monitor",
                    env!("CARGO_PKG_VERSION")
                ))
                .block(
                    Block::bordered().title(Span::styled(
                        " kenbun ",
                        Style::default().fg(accent).add_modifier(Modifier::BOLD),
                    )),
                )
                .style(Style::default().fg(Color::White));
                frame.render_widget(title, rows[0]);

                // CPU | GPU side by side
                let cpu_gpu = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .split(rows[1]);

                render_cpu_gauges(frame, &state, cpu_gpu[0], temp_warn, temp_crit);
                render_gpu(frame, &state, cpu_gpu[1], temp_warn, temp_crit);

                // RAM
                render_ram_gauge(frame, &state, rows[2]);

                // Sparklines side by side
                let sparks = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .split(rows[3]);

                render_sparkline(frame, "CPU History (60s)", &state.cpu_history, cpu_color_cfg, sparks[0]);
                render_sparkline(frame, "GPU History (60s)", &state.gpu_history, gpu_color_cfg, sparks[1]);

                // Network
                render_network(frame, &state, rows[4], net_rx_color, net_tx_color);

                // Top processes
                render_processes(frame, &state, rows[5]);

                // Status bar
                let status = Paragraph::new(Span::styled(
                    " Press 'q' to quit",
                    Style::default().fg(Color::DarkGray),
                ));
                frame.render_widget(status, rows[6]);
            })?;
        }

        if event::poll(Duration::from_millis(cfg.refresh_ms.max(100)))? {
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

fn render_cpu_gauges(
    frame: &mut ratatui::Frame,
    state: &AppState,
    area: Rect,
    temp_warn: f32,
    temp_crit: f32,
) {
    let avg_cpu = if state.cpu_usage.is_empty() {
        0.0
    } else {
        state.cpu_usage.iter().sum::<f32>() / state.cpu_usage.len() as f32
    };

    let title_text = match state.cpu_temp {
        Some(t) => format!(" CPU  {avg_cpu:.1}%  {t:.0}°C "),
        None => format!(" CPU  {avg_cpu:.1}% "),
    };
    let title_color = state
        .cpu_temp
        .map(|t| temp_color(t, temp_warn, temp_crit))
        .unwrap_or(Color::White);

    let cpu_block = Block::bordered().title(Span::styled(title_text, Style::default().fg(title_color)));
    let inner = cpu_block.inner(area);
    frame.render_widget(cpu_block, area);

    if state.cpu_usage.is_empty() {
        return;
    }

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
            .label(format!("CPU{i:>2}: {usage:5.1}%"))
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

    let color = if ratio > 0.9 {
        Color::Red
    } else if ratio > 0.7 {
        Color::Yellow
    } else {
        Color::Green
    };

    let gauge = Gauge::default()
        .block(Block::bordered().title(" RAM "))
        .label(format!(
            "{used_gb:.1} / {total_gb:.1} GB ({:.0}%)",
            ratio * 100.0
        ))
        .ratio(ratio)
        .gauge_style(Style::default().fg(color));
    frame.render_widget(gauge, area);
}

fn render_gpu(
    frame: &mut ratatui::Frame,
    state: &AppState,
    area: Rect,
    temp_warn: f32,
    temp_crit: f32,
) {
    match &state.gpu {
        None => {
            let block = Block::bordered().title(" GPU ");
            let text = Paragraph::new("  No NVIDIA GPU detected").block(block);
            frame.render_widget(text, area);
        }
        Some(gpu) => {
            let gpu_temp_color = temp_color(gpu.temperature as f32, temp_warn, temp_crit);
            let block = Block::bordered().title(Span::styled(
                format!(" GPU  {}°C ", gpu.temperature),
                Style::default().fg(gpu_temp_color),
            ));

            let vram_used_mb = gpu.vram_used as f64 / 1_048_576.0;
            let vram_total_mb = gpu.vram_total as f64 / 1_048_576.0;
            let vram_ratio = if gpu.vram_total > 0 {
                gpu.vram_used as f64 / gpu.vram_total as f64
            } else {
                0.0
            };

            let lines = vec![
                Line::from(vec![
                    Span::styled("  Util:  ", Style::default().fg(Color::DarkGray)),
                    Span::styled(
                        format!("{}%", gpu.utilization),
                        Style::default().fg(Color::White),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("  VRAM:  ", Style::default().fg(Color::DarkGray)),
                    Span::styled(
                        format!(
                            "{:.0} / {:.0} MB ({:.0}%)",
                            vram_used_mb,
                            vram_total_mb,
                            vram_ratio * 100.0
                        ),
                        Style::default().fg(Color::White),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("  Power: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(
                        format!("{:.1} W", gpu.power_watts),
                        Style::default().fg(Color::White),
                    ),
                ]),
            ];
            let text = Paragraph::new(lines).block(block);
            frame.render_widget(text, area);
        }
    }
}

fn render_network(
    frame: &mut ratatui::Frame,
    state: &AppState,
    area: Rect,
    rx_color: Color,
    tx_color: Color,
) {
    let rx = format_bytes(state.net.rx_bytes_sec);
    let tx = format_bytes(state.net.tx_bytes_sec);
    let lines = vec![
        Line::from(vec![
            Span::styled("  RX: ", Style::default().fg(Color::DarkGray)),
            Span::styled(format!("{rx}/s"), Style::default().fg(rx_color)),
        ]),
        Line::from(vec![
            Span::styled("  TX: ", Style::default().fg(Color::DarkGray)),
            Span::styled(format!("{tx}/s"), Style::default().fg(tx_color)),
        ]),
    ];
    let text = Paragraph::new(lines).block(Block::bordered().title(" Network "));
    frame.render_widget(text, area);
}

fn render_processes(frame: &mut ratatui::Frame, state: &AppState, area: Rect) {
    let header = Row::new(vec!["PID", "Name", "CPU%", "Memory"])
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD));

    let rows: Vec<Row> = state
        .top_processes
        .iter()
        .map(|p| {
            let mem = format_bytes(p.mem_bytes);
            Row::new(vec![
                format!("{}", p.pid),
                truncate_name(&p.name, 20),
                format!("{:.1}%", p.cpu_pct),
                mem,
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(8),
            Constraint::Min(20),
            Constraint::Length(8),
            Constraint::Length(12),
        ],
    )
    .header(header)
    .block(Block::bordered().title(" Top Processes "));

    frame.render_widget(table, area);
}

fn truncate_name(name: &str, max: usize) -> String {
    if name.len() > max {
        format!("{}...", &name[..max - 3])
    } else {
        name.to_string()
    }
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

fn render_sparkline(
    frame: &mut ratatui::Frame,
    title: &str,
    data: &std::collections::VecDeque<u64>,
    color: Color,
    area: Rect,
) {
    let data_slice: Vec<u64> = data.iter().copied().collect();
    let sparkline = Sparkline::default()
        .block(Block::bordered().title(format!(" {title} ")))
        .data(&data_slice)
        .max(100)
        .style(Style::default().fg(color));
    frame.render_widget(sparkline, area);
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

fn temp_color(temp: f32, warn: f32, critical: f32) -> Color {
    if temp > critical {
        Color::Red
    } else if temp > warn {
        Color::Yellow
    } else {
        Color::Green
    }
}
