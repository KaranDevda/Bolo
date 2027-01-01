mod device;
mod resample;

pub use device::{AudioDevice, AudioDevices, SystemMic, SystemSpeaker, devices};
pub use resample::Resampler;

use crate::contract::LevelSource;
use std::time::Instant;

pub const SPEECH_RATE: u32 = 16_000;

#[derive(Debug, Clone)]
pub enum AudioEvent {
    /// Mono PCM16 at [`SPEECH_RATE`].
    Mic {
        turn: u32,
        pcm: Vec<i16>,
        at: Instant,
    },
    MicFailed {
        turn: u32,
    },
    Level {
        source: LevelSource,
        value: f32,
    },
    /// Estimated moment the first sample reached the speaker.
    PlaybackStarted {
        turn: u32,
        at: Instant,
    },
    PlaybackFinished {
        turn: u32,
    },
    /// Estimated moment the speaker went silent after being cut off.
    Quiet {
        turn: u32,
        at: Instant,
    },
    SpeakerFailed {
        turn: u32,
    },
}

pub type AudioSink = tokio::sync::mpsc::UnboundedSender<AudioEvent>;

/// The microphone runs from `open` until `close`, and at no other time.
pub trait Microphone: Send + 'static {
    fn open(&mut self, turn: u32, device: Option<&str>, sink: AudioSink);
    fn close(&mut self);
    /// True for file playback in tests, so its timings are never mistaken for real ones.
    fn is_synthetic(&self) -> bool {
        false
    }
}

pub trait Speaker: Send + 'static {
    fn begin(&mut self, turn: u32, rate: u32, device: Option<&str>, sink: AudioSink);
    fn push(&mut self, turn: u32, pcm: &[i16]);
    /// No more audio will come; report when the rest has played.
    fn end(&mut self, turn: u32);
    fn close(&mut self);
}

pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}
