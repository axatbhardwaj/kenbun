const VERSION: &str = "0.1.0";

mod app;
use app::AppState;

fn main() {
    println!("kenbun v{}", VERSION);
    println!("system monitor starting...");

    let app_state: AppState = AppState::new();
    println!("{}", app_state.summary());
}
