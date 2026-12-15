use crate::{constants::SETTINGS_ROUTE, event::NAVIGATE, window::show_main_window};
use tauri::{
    menu::MenuBuilder,
    tray::{TrayIconBuilder, TrayIconEvent},
    App, Emitter,
};

pub fn build(app: &App) -> tauri::Result<()> {
    let menu = MenuBuilder::new(app)
        .text("show", "Show")
        .text("setting", "Settings")
        .separator()
        .text("quit", "Quit")
        .build()?;
    TrayIconBuilder::new()
        .icon(tauri::include_image!("icons/32x32.png"))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main_window(app),
            "setting" => {
                show_main_window(app);
                let _ = app.emit(NAVIGATE, SETTINGS_ROUTE);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::DoubleClick { .. } = event {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}
