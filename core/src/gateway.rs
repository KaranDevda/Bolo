//! Starts the speech gateway and talks to it. The gateway is treated as untrusted input.

use crate::contract::ProviderInfo;
use crate::intent::Reading;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio_tungstenite::tungstenite::{Message, client::IntoClientRequest, http::HeaderValue};

/// First launch compiles GPU shaders, which can take many seconds.
const START_TIMEOUT: Duration = Duration::from_secs(90);
const RETRY: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeechCommand {
    Listen {
        turn: u32,
    },
    /// Like `Listen`, but for free text in one language.
    Dictate {
        turn: u32,
        hindi: bool,
    },
    Audio(Vec<i16>),
    Finish {
        turn: u32,
    },
    Forget {
        turn: u32,
    },
    Say {
        turn: u32,
        text: String,
        hindi: bool,
    },
    Hush {
        turn: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeechEvent {
    Ready {
        stt: ProviderInfo,
        tts: ProviderInfo,
    },
    Lost {
        detail: String,
    },
    Partial {
        turn: u32,
        text: String,
    },
    /// Empty when nobody spoke.
    Final {
        turn: u32,
        readings: Vec<Reading>,
    },
    VoiceBegin {
        turn: u32,
        rate: u32,
    },
    VoiceAudio {
        turn: u32,
        pcm: Vec<i16>,
    },
    VoiceEnd {
        turn: u32,
    },
    Failed {
        turn: u32,
    },
}

pub struct GatewayConfig {
    pub python: PathBuf,
}

impl GatewayConfig {
    /// The gateway folder from `BOLO_GATEWAY_DIR`, or the one in this source tree.
    pub fn from_env() -> Self {
        let dir = std::env::var_os("BOLO_GATEWAY_DIR").map_or_else(
            || PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../gateway")),
            PathBuf::from,
        );
        Self { python: dir.join(".venv/bin/python") }
    }
}

/// Keeps a gateway running for as long as the returned sender lives.
pub fn launch(
    config: GatewayConfig,
    events: UnboundedSender<SpeechEvent>,
) -> UnboundedSender<SpeechCommand> {
    let (tx, mut rx) = unbounded_channel();
    tokio::spawn(async move {
        loop {
            match session(&config, &events, &mut rx).await {
                Ok(()) => return,
                Err(detail) => {
                    if events.send(SpeechEvent::Lost { detail }).is_err() {
                        return;
                    }
                }
            }
            tokio::time::sleep(RETRY).await;
            // Anything queued while the gateway was down belongs to a turn that already failed.
            while rx.try_recv().is_ok() {}
        }
    });
    tx
}

#[derive(Deserialize)]
struct Hello {
    port: Option<u16>,
    error: Option<String>,
}

async fn session(
    config: &GatewayConfig,
    events: &UnboundedSender<SpeechEvent>,
    commands: &mut UnboundedReceiver<SpeechCommand>,
) -> Result<(), String> {
    let token = uuid::Uuid::new_v4().to_string();
    let mut child = tokio::process::Command::new(&config.python)
        .args(["-m", "bolo_gateway"])
        .env("BOLO_GATEWAY_TOKEN", &token)
        // Held open: the gateway exits when this pipe closes, so it cannot outlive us.
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "Speech isn't installed. Run scripts/setup.sh.".to_owned())?;
    let mut lines = BufReader::new(child.stdout.take().expect("stdout is piped")).lines();
    let hello = tokio::time::timeout(START_TIMEOUT, lines.next_line())
        .await
        .map_err(|_| "Speech took too long to start.".to_owned())?
        .ok()
        .flatten()
        .and_then(|l| serde_json::from_str::<Hello>(&l).ok())
        .ok_or("Speech stopped while starting.")?;
    let port = match hello {
        Hello { port: Some(port), .. } => port,
        Hello { error, .. } => return Err(error.unwrap_or("Speech did not start.".into())),
    };

    let mut request = format!("ws://127.0.0.1:{port}/v1/session")
        .into_client_request()
        .map_err(|_| "Could not reach speech.")?;
    let bearer = HeaderValue::from_str(&format!("Bearer {token}")).expect("a UUID is valid here");
    request.headers_mut().insert("authorization", bearer);
    let (socket, _) =
        tokio_tungstenite::connect_async(request).await.map_err(|_| "Could not reach speech.")?;
    let (mut out, mut incoming) = socket.split();

    loop {
        tokio::select! {
            command = commands.recv() => {
                let Some(command) = command else { return Ok(()) };
                out.send(encode(command)).await.map_err(|_| "Speech disconnected.")?;
            }
            message = incoming.next() => {
                let message = message.and_then(Result::ok).ok_or("Speech disconnected.")?;
                if let Some(event) = decode(message)
                    && events.send(event).is_err()
                {
                    return Ok(());
                }
            }
        }
    }
}

fn encode(command: SpeechCommand) -> Message {
    let body = match command {
        SpeechCommand::Audio(pcm) => {
            let bytes: Vec<u8> = pcm.iter().flat_map(|s| s.to_le_bytes()).collect();
            return Message::binary(bytes);
        }
        SpeechCommand::Listen { turn } => json!({"type": "stt.start", "turn": turn}),
        SpeechCommand::Dictate { turn, hindi } => {
            json!({"type": "stt.start", "turn": turn, "mode": "dictation",
                   "lang": if hindi { "hi" } else { "en" }})
        }
        SpeechCommand::Finish { turn } => json!({"type": "stt.end", "turn": turn}),
        SpeechCommand::Forget { turn } => json!({"type": "stt.cancel", "turn": turn}),
        SpeechCommand::Say { turn, text, hindi } => {
            json!({"type": "tts.start", "turn": turn, "text": text,
                   "lang": if hindi { "hi" } else { "en" }})
        }
        SpeechCommand::Hush { turn } => json!({"type": "tts.cancel", "turn": turn}),
    };
    Message::text(body.to_string())
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum Incoming {
    #[serde(rename = "ready")]
    Ready { stt: ProviderInfo, tts: ProviderInfo },
    #[serde(rename = "stt.partial")]
    Partial { turn: u32, text: String },
    #[serde(rename = "stt.final")]
    Final { turn: u32, alternatives: Vec<Alternative> },
    #[serde(rename = "tts.begin")]
    Begin { turn: u32, sample_rate: u32 },
    #[serde(rename = "tts.end")]
    End { turn: u32 },
    #[serde(rename = "error")]
    Error { turn: u32 },
}

#[derive(Deserialize)]
struct Alternative {
    lang: String,
    text: String,
}

fn decode(message: Message) -> Option<SpeechEvent> {
    match message {
        Message::Binary(b) => {
            let (turn, pcm) = b.split_first_chunk::<4>()?;
            let pcm = pcm.as_chunks::<2>().0.iter().map(|c| i16::from_le_bytes(*c)).collect();
            Some(SpeechEvent::VoiceAudio { turn: u32::from_le_bytes(*turn), pcm })
        }
        Message::Text(t) => Some(match serde_json::from_str(&t).ok()? {
            Incoming::Ready { stt, tts } => SpeechEvent::Ready { stt, tts },
            Incoming::Partial { turn, text } => SpeechEvent::Partial { turn, text },
            Incoming::Final { turn, alternatives } => SpeechEvent::Final {
                turn,
                readings: alternatives
                    .into_iter()
                    .map(|a| Reading { hindi: a.lang == "hi", text: a.text })
                    .collect(),
            },
            Incoming::Begin { turn, sample_rate } => {
                SpeechEvent::VoiceBegin { turn, rate: sample_rate.clamp(8_000, 96_000) }
            }
            Incoming::End { turn } => SpeechEvent::VoiceEnd { turn },
            Incoming::Error { turn } => SpeechEvent::Failed { turn },
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rubbish_from_the_gateway_is_dropped() {
        for m in [
            Message::text("{"),
            Message::text(r#"{"type":"open_app"}"#),
            Message::text(r#"{"type":"stt.final","turn":-1,"alternatives":[]}"#),
            Message::binary(vec![1, 2]),
        ] {
            assert_eq!(decode(m), None);
        }
    }

    #[test]
    fn audio_frames_carry_their_turn() {
        let event = decode(Message::binary(vec![7, 0, 0, 0, 1, 0, 255, 255, 9]));
        assert_eq!(event, Some(SpeechEvent::VoiceAudio { turn: 7, pcm: vec![1, -1] }));
    }
}
