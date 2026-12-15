use crate::{cmd, config, hotkeys, tray};
use tauri::Manager;

pub fn run() -> tauri::Result<()> {
    env_logger::builder()
        .filter_level(log::LevelFilter::Info)
        .init();
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            cmd::get_windows_devices,
            cmd::convert,
            cmd::register_hotkey
        ])
        .setup(|app| {
            let settings = config::load(app)?;
            let hotkey = hotkeys::SelectionHotkey::default();
            if let Some(shortcut) = settings.get("hotkey_listen_to_selection") {
                if let Err(error) =
                    hotkey.replace(app.handle(), shortcut.as_str().unwrap_or_default())
                {
                    log::warn!("Could not restore selection shortcut: {error}");
                }
            }
            app.manage(settings);
            app.manage(hotkey);
            tray::build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
}
