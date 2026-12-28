#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod appearance;
mod brand;
mod diagnostics;
mod document;
mod landscape;
mod markdown;
mod palette;
mod platform;
mod state;
mod terminal;
mod terminal_view;
mod theme;

fn main() {
    #[cfg(windows)]
    brand::identify_to_windows_shell();
    if let Err(error) = app::run() {
        let _ = std::fs::create_dir_all(state::data_dir());
        let _ = std::fs::write(state::data_dir().join("error.log"), format!("{error:#}"));
        eprintln!("Nova Terminal: {error:#}");
        platform::error_dialog(&format!("{error:#}"));
        std::process::exit(1);
    }
}
