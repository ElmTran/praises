use edge_tts_rust::{EdgeTtsClient, SpeakOptions, DEFAULT_OUTPUT_FORMAT_MP3};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use uuid::Uuid;

const SYNTH_URL: &str =
    "wss://speech.platform.bing.com/consumer/speech/synthesize/readaloud/edge/v1?TrustedClientToken=6A5AA1D4EAFF4E9FB37E23D68491D6F4";
const SPEECH_CONFIG: &str = concat!(
    "Content-Type:application/json; charset=utf-8\r\nPath:speech.config\r\n\r\n",
    r#"{"context":{"synthesis":{"audio":{"metadataoptions":{"sentenceBoundaryEnabled":false,"wordBoundaryEnabled":true},"outputFormat":"audio-24khz-96kbitrate-mono-mp3"}}}}"#,
);

fn audio_chunk(data: &[u8]) -> Option<&[u8]> {
    const DELIMITER: &[u8] = b"Path:audio\r\n";
    let index = data
        .windows(DELIMITER.len())
        .position(|part| part == DELIMITER)?;
    Some(&data[index + DELIMITER.len()..])
}

pub async fn synthesize(
    text: &str,
    speaker: &str,
    rate: i32,
    pitch: i32,
) -> Result<Vec<u8>, String> {
    let options = SpeakOptions {
        voice: speaker.to_owned(),
        rate: format!("{rate:+}%"),
        pitch: format!("{pitch:+}Hz"),
        output_format: DEFAULT_OUTPUT_FORMAT_MP3.to_owned(),
        ..Default::default()
    };
    EdgeTtsClient::new()
        .map_err(|e| e.to_string())?
        .synthesize(text, options)
        .await
        .map(|result| result.audio)
        .map_err(|e| format!("Edge TTS failed: {e}"))
}

pub async fn request(ssml: &str) -> Result<Vec<u8>, String> {
    let (mut ws, _) = connect_async(SYNTH_URL)
        .await
        .map_err(|e| format!("Edge connection failed: {e}"))?;
    ws.send(Message::text(SPEECH_CONFIG))
        .await
        .map_err(|e| format!("Edge configuration failed: {e}"))?;
    let request = format!(
        "X-RequestId:{}\r\nContent-Type:application/ssml+xml\r\nPath:ssml\r\n\r\n{ssml}",
        Uuid::new_v4()
    );
    ws.send(Message::text(request))
        .await
        .map_err(|e| format!("Edge request failed: {e}"))?;

    let mut audio = Vec::new();
    while let Some(message) = ws.next().await {
        match message.map_err(|e| format!("Edge response failed: {e}"))? {
            Message::Binary(data) => {
                if let Some(chunk) = audio_chunk(&data) {
                    audio.extend_from_slice(chunk);
                }
            }
            Message::Text(text) if text.contains("Path:turn.end") => {
                let _ = ws.close(None).await;
                return Ok(audio);
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
    Err("Edge closed the connection before synthesis finished".to_string())
}

#[cfg(test)]
mod tests {
    use super::audio_chunk;

    #[test]
    fn extracts_only_binary_audio_frames() {
        assert_eq!(audio_chunk(b"Path:audio.metadata\r\n{}"), None);
        assert_eq!(
            audio_chunk(b"\x00\x0cPath:audio\r\n\xff\xfa"),
            Some(&b"\xff\xfa"[..])
        );
    }
}
