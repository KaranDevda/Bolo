//! What the interface is told. TypeScript types are generated from these, so the two cannot drift.

use crate::latency::TurnTiming;
use crate::settings::Settings;
use crate::state::SessionState;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProviderInfo {
    pub provider: String,
    pub model: String,
    pub local: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "phase", rename_all = "snake_case")]
#[ts(export)]
pub enum SpeechStatus {
    Starting,
    Ready { stt: ProviderInfo, tts: ProviderInfo },
    Lost { detail: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LevelSource {
    /// Measured from the microphone.
    User,
    /// Measured from what is being played.
    Agent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum StepStatus {
    Waiting,
    Active,
    Done,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Step {
    pub label: String,
    pub status: StepStatus,
    /// What was actually observed.
    pub evidence: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Task {
    pub turn: u32,
    pub title: String,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ProblemCode {
    SpeechStarting,
    SpeechLost,
    SpeechFailed,
    SpeechTimeout,
    MicUnavailable,
    MicSilent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Problem {
    pub code: ProblemCode,
    pub message: String,
    pub fix: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum CoreEvent {
    State {
        state: SessionState,
        turn: u32,
    },
    Speech {
        status: SpeechStatus,
    },
    Level {
        source: LevelSource,
        value: f32,
    },
    Transcript {
        turn: u32,
        text: String,
        settled: bool,
    },
    Task {
        task: Task,
    },
    Reply {
        turn: u32,
        text: String,
    },
    /// Words taken down in Dictation mode, ready to copy.
    Dictation {
        turn: u32,
        text: String,
    },
    /// A short remark that is not a failure.
    Notice {
        text: String,
    },
    Problem {
        problem: Problem,
    },
    Timing {
        timing: TurnTiming,
    },
    Settings {
        settings: Settings,
    },
}

/// Everything a window needs when it opens part-way through a session.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Snapshot {
    pub state: SessionState,
    pub turn: u32,
    pub speech: SpeechStatus,
    pub transcript: Option<String>,
    pub task: Option<Task>,
    pub reply: Option<String>,
    pub dictation: Option<String>,
    pub problem: Option<Problem>,
    pub timings: Vec<TurnTiming>,
    pub settings: Settings,
}

impl Snapshot {
    pub fn new(settings: Settings) -> Self {
        Self {
            state: SessionState::Idle,
            turn: 0,
            speech: SpeechStatus::Starting,
            transcript: None,
            task: None,
            reply: None,
            dictation: None,
            problem: None,
            timings: Vec::new(),
            settings,
        }
    }

    pub fn apply(&mut self, event: &CoreEvent) {
        match event.clone() {
            CoreEvent::State { state, turn } => {
                if turn != self.turn {
                    (self.transcript, self.task) = (None, None);
                    (self.reply, self.dictation) = (None, None);
                }
                if state != SessionState::Problem {
                    self.problem = None;
                }
                (self.state, self.turn) = (state, turn);
            }
            CoreEvent::Speech { status } => self.speech = status,
            CoreEvent::Transcript { text, .. } => self.transcript = Some(text),
            CoreEvent::Task { task } => self.task = Some(task),
            CoreEvent::Reply { text, .. } => self.reply = Some(text),
            CoreEvent::Dictation { text, .. } => self.dictation = Some(text),
            CoreEvent::Problem { problem } => self.problem = Some(problem),
            CoreEvent::Timing { timing } => {
                self.timings.push(timing);
                let excess = self.timings.len().saturating_sub(50);
                self.timings.drain(..excess);
            }
            CoreEvent::Settings { settings } => self.settings = settings,
            CoreEvent::Level { .. } | CoreEvent::Notice { .. } => {}
        }
    }
}
