use std::sync::Arc;
use tauri::{App, Manager, Wry};
use tauri_plugin_store::{Store, StoreExt};

pub type Settings = Arc<Store<Wry>>;

pub fn load(app: &App) -> Result<Settings, Box<dyn std::error::Error>> {
    // The v1 file is already a JSON object. Keep its absolute config path rather
    // than letting the v2 plugin resolve a relative path under appDataDir.
    let path = app.path().app_config_dir()?.join(".config.dat");
    let store = app.store_builder(&path).disable_auto_save().build()?;
    if store.is_empty() {
        // The plugin's builder ignores initial read errors. Do not overwrite an
        // unreadable existing configuration with first-run defaults.
        if path.try_exists()? {
            store.reload()?;
        }
        if store.is_empty() {
            store.set("init", true);
            store.set("hotkey_listen_to_selection", "");
            store.save()?;
        }
    }
    Ok(store)
}
