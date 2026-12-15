// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cmd;
mod config;
mod constants;
mod event;
mod hotkeys;
mod services;
mod tray;
mod window;

fn main() -> tauri::Result<()> {
    app::run()
}
