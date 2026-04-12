mod app;
mod config;
mod gpu;
mod logger;

use std::io::stdout;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use clap::Parser;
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

#[derive(Parser)]
#[command(name = "kenbun", version, about = "Terminal system resource monitor")]
struct Cli {
    /// Path to config file
    #[arg(short, long, value_name = "PATH")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let cfg = match Config::load_from(cli.config.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };

    // Detect hardware before entering TUI (prints to stderr so it shows briefly)
    let poll_interval = cfg.refresh_ms.max(100);
    let cpu_tdp_override = cfg.power.cpu_tdp;
    let gpu_tdp_override = cfg.power.gpu_tdp;
    let poller = Poller::new(cpu_tdp_override, gpu_tdp_override);

    let cpu_name = sysinfo::System::cpu_arch();
    let gpu_info = poller.gpu_name().unwrap_or("none detected");
    let rapl_ok = std::fs::read_to_string("/sys/class/powercap/intel-rapl:0/energy_uj").is_ok();
    eprintln!("kenbun v{}", env!("CARGO_PKG_VERSION"));
    eprintln!("  CPU: {cpu_name}");
    eprintln!("  GPU: {gpu_info}");
    if !rapl_ok {
        eprintln!("  CPU power: unavailable (run: sudo setcap cap_dac_read_search+ep $(which kenbun))");
    }

    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;

    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let shared_state = Arc::new(Mutex::new(AppState::default()));

    let poll_state = Arc::clone(&shared_state);
    tokio::spawn(async move {
        let mut poller = poller;
        let mut interval = tokio::time::interval(Duration::from_millis(poll_interval));
        loop {
            interval.tick().await;
            let snapshot = poller.poll();
            *poll_state.lock().unwrap() = snapshot;
        }
    });

    // Metrics logging task (separate interval from polling)
    let log_state = Arc::clone(&shared_state);
    let log_interval = cfg.logging.interval_secs;
    let log_cfg = cfg.logging;
    tokio::spawn(async move {
        let Some(mut metrics_logger) = logger::MetricsLogger::new(&log_cfg) else {
            return;
        };
        let mut interval = tokio::time::interval(Duration::from_secs(log_interval));
        loop {
            interval.tick().await;
            let state = log_state.lock().unwrap().clone();
            metrics_logger.log(&state);
        }
    });

    let accent = parse_color(&cfg.colors.accent);
    let cpu_spark_color = parse_color(&cfg.colors.cpu);
    let gpu_spark_color = parse_color(&cfg.colors.gpu);
    let net_rx_color = parse_color(&cfg.colors.network_rx);
    let net_tx_color = parse_color(&cfg.colors.network_tx);
    let temp_warn = cfg.temp.warn;
    let temp_crit = cfg.temp.critical;

    loop {
        {
            let state = shared_state.lock().unwrap();
            terminal.draw(|frame| {
                // Vertical layout:
                //   [0] Header (1 line)
                //   [1] CPU | GPU  (side by side, flexible)
                //   [2] RAM | NET  (side by side, 3 lines)
                //   [3] CPU spark | GPU spark (side by side, 5 lines)
                //   [4] Processes (flexible)
                //   [5] Footer (1 line)
                let rows = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(1),
                        Constraint::Min(6),
                        Constraint::Length(3),
                        Constraint::Length(5),
                        Constraint::Min(8),
                        Constraint::Length(1),
                    ])
                    .split(frame.area());

                // ── Header ──
                let header = Line::from(vec![
                    Span::styled(" kenbun", Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!(" v{}", env!("CARGO_PKG_VERSION")),
                        Style::default().fg(Color::DarkGray),
                    ),
                    Span::styled("  —  system monitor ", Style::default().fg(Color::DarkGray)),
                ]);
                frame.render_widget(Paragraph::new(header), rows[0]);

                // ── CPU | GPU side by side ──
                let top_half = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .split(rows[1]);

                render_cpu(frame, &state, top_half[0], temp_warn, temp_crit, state.power_limits.cpu_tdp);
                render_gpu(frame, &state, top_half[1], temp_warn, temp_crit, state.power_limits.gpu_tdp);

                // ── RAM | NET side by side ──
                let mid_row = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
                    .split(rows[2]);

                render_ram(frame, &state, mid_row[0]);
                render_net(frame, &state, mid_row[1], net_rx_color, net_tx_color);

                // ── Sparklines side by side ──
                let sparks = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .split(rows[3]);

                render_sparkline(frame, "CPU (60s)", &state.cpu_history, cpu_spark_color, sparks[0]);
                render_sparkline(frame, "GPU (60s)", &state.gpu_history, gpu_spark_color, sparks[1]);

                // ── Processes ──
                render_processes(frame, &state, rows[4]);

                // ── Footer ──
                let footer = Line::from(vec![
                    Span::styled(" q", Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" quit  ", Style::default().fg(Color::DarkGray)),
                ]);
                frame.render_widget(Paragraph::new(footer), rows[5]);
            })?;
        }

        if event::poll(Duration::from_millis(cfg.refresh_ms.max(100)))?
            && let Event::Key(key) = event::read()?
            && key.code == KeyCode::Char('q')
        {
            break;
        }
    }

    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;

    Ok(())
}

// ─── CPU Panel ───────────────────────────────────────────────────────────────

fn render_cpu(
    frame: &mut ratatui::Frame,
    state: &AppState,
    area: Rect,
    temp_warn: f32,
    temp_crit: f32,
    tdp: Option<f32>,
) {
    let avg_cpu = if state.cpu_usage.is_empty() {
        0.0
    } else {
        state.cpu_usage.iter().sum::<f32>() / state.cpu_usage.len() as f32
    };

    let mut title_spans = vec![
        Span::styled(" CPU ", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled(format!(" {avg_cpu:.1}% "), Style::default().fg(usage_color(avg_cpu))),
    ];
    if let Some(t) = state.cpu_temp {
        title_spans.push(Span::styled(
            format!(" {t:.0}°C "),
            Style::default().fg(temp_color(t, temp_warn, temp_crit)),
        ));
    }
    if let Some(w) = state.cpu_power {
        let color = tdp.map(|t| power_color(w, t)).unwrap_or(Color::White);
        title_spans.push(Span::styled(format!(" {w:.0}W "), Style::default().fg(color)));
    }

    let block = Block::bordered().title(Line::from(title_spans));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if state.cpu_usage.is_empty() {
        return;
    }

    let constraints: Vec<Constraint> = state.cpu_usage.iter().map(|_| Constraint::Length(1)).collect();
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    for (i, (&usage, &row)) in state.cpu_usage.iter().zip(rows.iter()).enumerate() {
        let ratio = (usage as f64 / 100.0).clamp(0.0, 1.0);
        let gauge = Gauge::default()
            .label(format!("{i:>2}  {usage:5.1}%"))
            .ratio(ratio)
            .gauge_style(Style::default().fg(usage_color(usage)));
        frame.render_widget(gauge, row);
    }
}

// ─── GPU Panel ───────────────────────────────────────────────────────────────

fn render_gpu(
    frame: &mut ratatui::Frame,
    state: &AppState,
    area: Rect,
    temp_warn: f32,
    temp_crit: f32,
    tdp: Option<f32>,
) {
    match &state.gpu {
        None => {
            let block = Block::bordered().title(
                Span::styled(" GPU ", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            );
            let text = Paragraph::new("  No GPU detected")
                .style(Style::default().fg(Color::DarkGray))
                .block(block);
            frame.render_widget(text, area);
        }
        Some(gpu) => {
            let gpu_label = if gpu.name.is_empty() { "GPU" } else { &gpu.name };
            let mut title_spans = vec![
                Span::styled(format!(" {gpu_label} "), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!(" {}% ", gpu.utilization),
                    Style::default().fg(usage_color(gpu.utilization as f32)),
                ),
            ];
            if let Some(temp) = gpu.temperature {
                title_spans.push(Span::styled(
                    format!(" {}°C ", temp),
                    Style::default().fg(temp_color(temp as f32, temp_warn, temp_crit)),
                ));
            }
            if let Some(watts) = gpu.power_watts {
                let color = tdp.map(|t| power_color(watts, t)).unwrap_or(Color::White);
                title_spans.push(Span::styled(
                    format!(" {:.0}W ", watts),
                    Style::default().fg(color),
                ));
            }

            let block = Block::bordered().title(Line::from(title_spans));
            let inner = block.inner(area);
            frame.render_widget(block, area);

            // Utilization gauge (always present)
            let has_vram = gpu.vram_used.is_some() && gpu.vram_total.is_some();
            let constraints = if has_vram {
                vec![Constraint::Length(1), Constraint::Length(1)]
            } else {
                vec![Constraint::Length(1)]
            };
            let gauge_rows = Layout::default()
                .direction(Direction::Vertical)
                .constraints(constraints)
                .split(inner);

            let util_ratio = (gpu.utilization as f64 / 100.0).clamp(0.0, 1.0);
            let util_gauge = Gauge::default()
                .label(format!("Util  {}%", gpu.utilization))
                .ratio(util_ratio)
                .gauge_style(Style::default().fg(usage_color(gpu.utilization as f32)));
            frame.render_widget(util_gauge, gauge_rows[0]);

            // VRAM gauge (only when available — not on Apple Silicon)
            if let (Some(vram_used), Some(vram_total)) = (gpu.vram_used, gpu.vram_total) {
                let vram_used_mb = vram_used as f64 / 1_048_576.0;
                let vram_total_mb = vram_total as f64 / 1_048_576.0;
                let vram_ratio = if vram_total > 0 {
                    (vram_used as f64 / vram_total as f64).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let vram_gauge = Gauge::default()
                    .label(format!("VRAM  {:.0}/{:.0} MB", vram_used_mb, vram_total_mb))
                    .ratio(vram_ratio)
                    .gauge_style(Style::default().fg(usage_color((vram_ratio * 100.0) as f32)));
                frame.render_widget(vram_gauge, gauge_rows[1]);
            }
        }
    }
}

// ─── RAM Panel ───────────────────────────────────────────────────────────────

fn render_ram(frame: &mut ratatui::Frame, state: &AppState, area: Rect) {
    let used_gb = state.ram_used as f64 / 1_073_741_824.0;
    let total_gb = state.ram_total as f64 / 1_073_741_824.0;
    let ratio = if state.ram_total > 0 {
        (state.ram_used as f64 / state.ram_total as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let pct = (ratio * 100.0) as f32;

    let title = Line::from(vec![
        Span::styled(" RAM ", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled(
            format!(" {pct:.0}% "),
            Style::default().fg(usage_color(pct)),
        ),
    ]);

    let gauge = Gauge::default()
        .block(Block::bordered().title(title))
        .label(format!("{used_gb:.1} / {total_gb:.1} GB"))
        .ratio(ratio)
        .gauge_style(Style::default().fg(usage_color(pct)));
    frame.render_widget(gauge, area);
}

// ─── Network Panel ───────────────────────────────────────────────────────────

fn render_net(
    frame: &mut ratatui::Frame,
    state: &AppState,
    area: Rect,
    rx_color: Color,
    tx_color: Color,
) {
    let rx = format_bytes(state.net.rx_bytes_sec);
    let tx = format_bytes(state.net.tx_bytes_sec);

    let title = Span::styled(
        " NET ",
        Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
    );

    let lines = vec![Line::from(vec![
        Span::styled(" ↓ ", Style::default().fg(rx_color)),
        Span::styled(format!("{rx}/s"), Style::default().fg(rx_color)),
        Span::raw("  "),
        Span::styled(" ↑ ", Style::default().fg(tx_color)),
        Span::styled(format!("{tx}/s"), Style::default().fg(tx_color)),
    ])];

    let text = Paragraph::new(lines).block(Block::bordered().title(title));
    frame.render_widget(text, area);
}

// ─── Sparklines ──────────────────────────────────────────────────────────────

fn render_sparkline(
    frame: &mut ratatui::Frame,
    title: &str,
    data: &std::collections::VecDeque<u64>,
    color: Color,
    area: Rect,
) {
    let data_slice: Vec<u64> = data.iter().copied().collect();
    let sparkline = Sparkline::default()
        .block(Block::bordered().title(Span::styled(
            format!(" {title} "),
            Style::default().fg(Color::DarkGray),
        )))
        .data(&data_slice)
        .max(100)
        .style(Style::default().fg(color));
    frame.render_widget(sparkline, area);
}

// ─── Processes ───────────────────────────────────────────────────────────────

fn render_processes(frame: &mut ratatui::Frame, state: &AppState, area: Rect) {
    let header = Row::new(vec![
        Span::styled("PID", Style::default().fg(Color::DarkGray)),
        Span::styled("Process", Style::default().fg(Color::DarkGray)),
        Span::styled("CPU%", Style::default().fg(Color::DarkGray)),
        Span::styled("Memory", Style::default().fg(Color::DarkGray)),
    ]);

    let rows: Vec<Row> = state
        .top_processes
        .iter()
        .map(|p| {
            let cpu_style = Style::default().fg(usage_color(p.cpu_pct));
            Row::new(vec![
                Span::styled(format!("{}", p.pid), Style::default().fg(Color::DarkGray)),
                Span::styled(truncate_name(&p.name, 24), Style::default().fg(Color::White)),
                Span::styled(format!("{:.1}%", p.cpu_pct), cpu_style),
                Span::styled(format_bytes(p.mem_bytes), Style::default().fg(Color::White)),
            ])
        })
        .collect();

    let title = Span::styled(
        " Processes ",
        Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
    );

    let table = Table::new(
        rows,
        [
            Constraint::Length(8),
            Constraint::Min(16),
            Constraint::Length(8),
            Constraint::Length(12),
        ],
    )
    .header(header)
    .block(Block::bordered().title(title));

    frame.render_widget(table, area);
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn truncate_name(name: &str, max: usize) -> String {
    if name.len() > max {
        format!("{}…", &name[..max - 1])
    } else {
        name.to_string()
    }
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_073_741_824 {
        format!("{:.1} GB", bytes as f64 / 1_073_741_824.0)
    } else if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

/// Unified color for any usage percentage (CPU, GPU, RAM, VRAM)
fn usage_color(pct: f32) -> Color {
    if pct > 80.0 {
        Color::Red
    } else if pct > 50.0 {
        Color::Yellow
    } else {
        Color::Green
    }
}

/// Unified color for temperatures
fn temp_color(temp: f32, warn: f32, critical: f32) -> Color {
    if temp > critical {
        Color::Red
    } else if temp > warn {
        Color::Yellow
    } else {
        Color::Green
    }
}

/// Dynamic color for power draw based on TDP percentage
fn power_color(watts: f32, tdp: f32) -> Color {
    if tdp <= 0.0 {
        return Color::White;
    }
    let pct = (watts / tdp) * 100.0;
    if pct > 90.0 {
        Color::Red
    } else if pct > 60.0 {
        Color::Yellow
    } else {
        Color::Green
    }
}
