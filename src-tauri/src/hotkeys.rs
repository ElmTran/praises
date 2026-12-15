use crate::event::PLAY_AUDIO;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Default)]
pub struct SelectionHotkey(Mutex<Option<Shortcut>>);

impl SelectionHotkey {
    pub fn replace(&self, app: &AppHandle, shortcut: &str) -> Result<(), String> {
        let shortcut = shortcut.trim();
        let next = if shortcut.is_empty() {
            None
        } else {
            Some(shortcut.parse::<Shortcut>().map_err(|e| e.to_string())?)
        };
        let mut current = self.0.lock().map_err(|e| e.to_string())?;
        if next == *current {
            return Ok(());
        }

        // Keep the old binding if another application owns the requested key.
        let manager = app.global_shortcut();
        if let Some(key) = next {
            manager
                .on_shortcut(key, |app, _, event| {
                    if event.state == ShortcutState::Pressed {
                        let app = app.clone();
                        tauri::async_runtime::spawn_blocking(move || {
                            let text = selection::get_text();
                            if !text.is_empty() {
                                let _ = app.emit(PLAY_AUDIO, text);
                            }
                        });
                    }
                })
                .map_err(|e| e.to_string())?;
        }
        if let Some(previous) = *current {
            if let Err(error) = manager.unregister(previous) {
                if let Some(key) = next {
                    let _ = manager.unregister(key);
                }
                return Err(error.to_string());
            }
        }
        *current = next;
        Ok(())
    }
}
