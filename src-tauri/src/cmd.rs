use crate::config::Settings;
use crate::hotkeys::SelectionHotkey;
use crate::services::tts::{azure, msedge, qwen, tiktok, windows, Speech};
use std::time::Duration;
use tauri::{ipc::Response, AppHandle, State};

#[tauri::command]
pub fn get_windows_devices() -> Result<Vec<windows::Device>, String> {
    windows::get_devices()
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn convert(
    settings: State<'_, Settings>,
    service: &str,
    text: &str,
    raw_ssml: bool,
    speaker: &str,
    language: &str,
    style: &str,
    role: &str,
    rate: i32,
    pitch: i32,
    model: Option<&str>,
) -> Result<Response, String> {
    let request = async {
        match service {
            // The text client escapes markup, so only raw SSML uses the original transport.
            "msedge" if raw_ssml => msedge::request(text).await,
            "msedge" => msedge::synthesize(text, speaker, rate, pitch).await,
            "azure" => {
                let speech = Speech {
                    text,
                    raw_ssml,
                    speaker,
                    language,
                    rate,
                    pitch,
                };
                azure::request(&settings, speech.azure_ssml(style, role)).await
            }
            "tiktok" => tiktok::request(text, speaker).await,
            "qwen" => qwen::request(&settings, text, speaker, model.unwrap_or("qwen-tts")).await,
            _ => Err("Invalid service".to_string()),
        }
    };
    let audio = tokio::time::timeout(Duration::from_secs(120), request)
        .await
        .map_err(|_| format!("{service} TTS timed out"))??;
    if audio.is_empty() {
        return Err(format!("{service} TTS returned no audio"));
    }
    Ok(Response::new(audio))
}

#[tauri::command]
pub fn register_hotkey(
    app: AppHandle,
    hotkey: State<'_, SelectionHotkey>,
    shortcut: &str,
) -> Result<(), String> {
    hotkey.replace(&app, shortcut)
}
