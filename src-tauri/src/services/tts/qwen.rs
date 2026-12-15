use crate::config::Settings;
use reqwest::Client;
use serde_json::json;
use std::error::Error;

const ENDPOINT: &str =
    "https://dashscope.aliyuncs.com/api/v1/services/aigc/multimodal-generation/generation";

async fn send(
    settings: &Settings,
    text: &str,
    voice: &str,
    model: &str,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let api_key = settings.get("qwen.api_key").ok_or("Missing Qwen API key")?;
    let api_key = api_key.as_str().ok_or("Qwen API key must be a string")?;
    let client = Client::builder().build()?;
    let data = client
        .post(ENDPOINT)
        .bearer_auth(api_key)
        .json(&json!({ "model": model, "input": { "text": text, "voice": voice } }))
        .send()
        .await?
        .error_for_status()?
        .json::<serde_json::Value>()
        .await?;
    let url = data["output"]["audio"]["url"]
        .as_str()
        .ok_or("Missing Qwen audio URL")?;
    let response = client.get(url).send().await?.error_for_status()?;
    Ok(response.bytes().await?.to_vec())
}

pub async fn request(
    settings: &Settings,
    text: &str,
    voice: &str,
    model: &str,
) -> Result<Vec<u8>, String> {
    send(settings, text, voice, model)
        .await
        .map_err(|e| format!("Qwen TTS failed: {e}"))
}
