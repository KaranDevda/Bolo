//! Stage timings for each turn. Never any content.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::time::Instant;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Mark {
    TalkDown,
    MicFirstFrame,
    FirstPartial,
    TalkUp,
    FinalText,
    Intent,
    ActionStart,
    Verified,
    TtsRequest,
    TtsFirstAudio,
    PlaybackStart,
    Interrupt,
    Quiet,
}

/// Milliseconds since the talk key went down.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TurnTiming {
    pub turn: u32,
    pub stt: String,
    pub tts: String,
    /// True when audio came from a file instead of a microphone.
    pub synthetic: bool,
    pub marks: BTreeMap<Mark, f64>,
}

impl TurnTiming {
    pub fn between(&self, from: Mark, to: Mark) -> Option<f64> {
        Some(self.marks.get(&to)? - self.marks.get(&from)?)
    }

    pub fn append_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
        writeln!(file, "{}", serde_json::to_string(self)?)
    }
}

#[derive(Debug)]
pub struct Stopwatch {
    start: Instant,
    marks: BTreeMap<Mark, f64>,
}

impl Stopwatch {
    pub fn start(at: Instant) -> Self {
        Self { start: at, marks: BTreeMap::from([(Mark::TalkDown, 0.0)]) }
    }

    /// Keeps the first time only.
    pub fn mark(&mut self, mark: Mark, at: Instant) {
        let ms = at.saturating_duration_since(self.start).as_secs_f64() * 1000.0;
        self.marks.entry(mark).or_insert(ms);
    }

    pub fn finish(self, turn: u32, stt: String, tts: String, synthetic: bool) -> TurnTiming {
        TurnTiming { turn, stt, tts, synthetic, marks: self.marks }
    }
}
