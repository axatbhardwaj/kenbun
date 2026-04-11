mod app;

use std::io::stdout;

use crossterm::ExecutableCommand;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Alignment;
use ratatui::widgets::{Block, Paragraph};

use app::AppState;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;

    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let state = AppState::new();

    terminal.draw(|frame| {
        let block = Block::bordered().title("kenbun");
        let text = format!(
            "kenbun v{}\n\n{}",
            env!("CARGO_PKG_VERSION"),
            state.summary()
        );
        let paragraph = Paragraph::new(text)
            .block(block)
            .alignment(Alignment::Center);
        frame.render_widget(paragraph, frame.area());
    })?;

    std::thread::sleep(std::time::Duration::from_secs(2));

    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;

    Ok(())
}
