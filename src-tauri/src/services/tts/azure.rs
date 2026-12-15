use crate::config::Settings;
use reqwest::{Client, Url};
use std::error::Error;

async fn send(settings: &Settings, xml: String) -> Result<Vec<u8>, Box<dyn Error>> {
    let endpoint = settings
        .get("azure.endpoint")
        .ok_or("Missing Azure endpoint")?;
    let endpoint = Url::parse(endpoint.as_str().ok_or("Azure endpoint must be a string")?)?;
    let subscription = settings
        .get("azure.subscription")
        .ok_or("Missing Azure subscription key")?;
    let subscription = subscription
        .as_str()
        .ok_or("Azure subscription key must be a string")?;
    let response = Client::builder()
        .build()?
        .post(endpoint)
        .header("Ocp-Apim-Subscription-Key", subscription)
        .header("Content-Type", "application/ssml+xml")
        .header(
            "X-Microsoft-OutputFormat",
            "audio-24khz-160kbitrate-mono-mp3",
        )
        .header("User-Agent", "curl")
        .body(xml)
        .send()
        .await?
        .error_for_status()?;
    Ok(response.bytes().await?.to_vec())
}

pub async fn request(settings: &Settings, xml: String) -> Result<Vec<u8>, String> {
    send(settings, xml)
        .await
        .map_err(|e| format!("Azure TTS failed: {e}"))
}
