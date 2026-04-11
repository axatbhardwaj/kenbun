use std::io::stdout;

use crossterm::ExecutableCommand;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Alignment;
use ratatui::widgets::{Block, Paragraph};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;

    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    // Draw one frame
    terminal.draw(|frame| {
        let block = Block::bordered().title("kenbun");
        let paragraph = Paragraph::new(format!("kenbun v{}", env!("CARGO_PKG_VERSION")))
            .block(block)
            .alignment(Alignment::Center);
        frame.render_widget(paragraph, frame.area());
    })?;

    // Hold the screen for 2 seconds
    std::thread::sleep(std::time::Duration::from_secs(2));

    // Teardown
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;

    Ok(())
}
