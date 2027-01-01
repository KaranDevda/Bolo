//! Runs one turn at a time: listen, understand, get permission, act, check, answer.
//!
//! [`Handle::stop`] does its work on the caller's thread before the engine hears about it, so a
//! busy engine cannot delay it.

use crate::apps::{Catalog, Match};
use crate::audio::{AudioEvent, AudioSink, Microphone, Speaker};
use crate::contract::{
    CoreEvent, LevelSource, Problem, ProblemCode, Snapshot, SpeechStatus, Step, StepStatus, Task,
};
use crate::dictation::tidy;
use crate::executor::{self, Outcome};
use crate::gateway::{SpeechCommand, SpeechEvent};
use crate::intent::{Intent, Language, Reading, interpret};
use crate::latency::{Mark, Stopwatch};
use crate::reply::{Say, choose, line};
use crate::settings::{DictationLanguage, Mode, Settings};
use crate::state::SessionState;
use crate::stop::{Epoch, StopController};
use bolo_platform::Platform;
use bolo_policy::{Action, AppRef, BlockReason, Decision, KillSwitch, Level, PolicyEngine};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::Instant as Deadline;

/// The gateway keeps at most this much of one utterance.
const MAX_LISTEN: Duration = Duration::from_secs(30);
const MAX_TRANSCRIBE: Duration = Duration::from_secs(20);
const MAX_WAIT_FOR_VOICE: Duration = Duration::from_secs(15);
const MAX_SPEAK: Duration = Duration::from_secs(60);
const MAX_WAIT_FOR_QUIET: Duration = Duration::from_secs(1);
/// "Did you mean Notes?" can be answered for this long.
const QUESTION_LIFETIME: Duration = Duration::from_secs(60);
/// Typed requests are short commands, not documents.
const MAX_TYPED: usize = 300;
const LEVEL_EVERY: Duration = Duration::from_millis(15);

const KILL_FILE: &str = "actions-disabled";
const SETTINGS_FILE: &str = "settings.json";
const TIMINGS_FILE: &str = "timings.jsonl";

enum Command {
    Talk { at: Instant },
    Release { at: Instant },
    Stop { at: Instant },
    Dismiss,
    Settings(Settings),
    Ask { text: String, at: Instant },
    SampleVoice { at: Instant },
}

/// What the hotkeys and the interface hold.
#[derive(Clone)]
pub struct Handle {
    commands: UnboundedSender<Command>,
    stop: StopController,
    snapshot: Arc<Mutex<Snapshot>>,
}

impl Handle {
    /// Starts a turn. Whatever was being said or done stops first.
    pub fn talk(&self) {
        let at = Instant::now();
        self.stop.halt();
        let _ = self.commands.send(Command::Talk { at });
    }

    pub fn release(&self) {
        let _ = self.commands.send(Command::Release { at: Instant::now() });
    }

    /// Silences output and makes all pending work stale before returning.
    pub fn stop(&self) {
        let at = Instant::now();
        self.stop.halt();
        let _ = self.commands.send(Command::Stop { at });
    }

    pub fn dismiss(&self) {
        let _ = self.commands.send(Command::Dismiss);
    }

    /// A typed request. It takes the same path as a spoken one, through the same policy.
    pub fn ask(&self, text: &str) {
        let at = Instant::now();
        self.stop.halt();
        let text = text.trim().chars().take(MAX_TYPED).collect();
        let _ = self.commands.send(Command::Ask { text, at });
    }

    /// Says one fixed line, so the user can check the voice and the speaker.
    pub fn sample_voice(&self) {
        let at = Instant::now();
        self.stop.halt();
        let _ = self.commands.send(Command::SampleVoice { at });
    }

    pub fn change_settings(&self, settings: Settings) {
        let _ = self.commands.send(Command::Settings(settings));
    }

    pub fn snapshot(&self) -> Snapshot {
        self.snapshot.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

pub struct Parts {
    pub platform: Arc<dyn Platform>,
    pub microphone: Box<dyn Microphone>,
    pub speaker: Box<dyn Speaker>,
    /// Must share its gate with the speaker.
    pub stop: StopController,
    pub speech: UnboundedSender<SpeechCommand>,
    pub speech_events: UnboundedReceiver<SpeechEvent>,
    /// Holds settings, timings and the kill-switch file.
    pub data_dir: PathBuf,
    pub emit: Box<dyn Fn(&CoreEvent) + Send>,
}

/// Must be called inside a Tokio runtime. The engine ends when the last handle is dropped.
pub fn start(parts: Parts) -> Handle {
    let settings = Settings::load(&parts.data_dir.join(SETTINGS_FILE));
    let snapshot = Arc::new(Mutex::new(Snapshot::new(settings.clone())));
    let (commands, commands_rx) = unbounded_channel();
    let (audio, audio_rx) = unbounded_channel();
    let (internal, internal_rx) = unbounded_channel();
    let handle = Handle { commands, stop: parts.stop.clone(), snapshot: snapshot.clone() };
    let inbox = Inbox {
        commands: commands_rx,
        audio: audio_rx,
        speech: parts.speech_events,
        internal: internal_rx,
    };
    let mut policy = PolicyEngine::new();
    policy.set_blocked_apps(settings.blocked_apps.iter().map(String::as_str));
    let engine = Engine {
        turn: Turn::new(0, parts.stop.halt(), Instant::now()),
        platform: parts.platform,
        microphone: parts.microphone,
        speaker: parts.speaker,
        stop: parts.stop,
        speech: parts.speech,
        data_dir: parts.data_dir,
        emit: parts.emit,
        snapshot,
        audio,
        internal,
        policy,
        catalog: Catalog::new(Vec::new()),
        settings,
        state: SessionState::Idle,
        status: SpeechStatus::Starting,
        question: None,
        sounding: None,
        fading: None,
        last_level: Instant::now(),
    };
    engine.refresh_apps();
    tokio::spawn(engine.run(inbox));
    handle
}

enum Internal {
    Apps(Vec<AppRef>),
    Launched { turn: u32 },
    Acted { turn: u32, outcome: Outcome },
}

struct Inbox {
    commands: UnboundedReceiver<Command>,
    audio: UnboundedReceiver<AudioEvent>,
    speech: UnboundedReceiver<SpeechEvent>,
    internal: UnboundedReceiver<Internal>,
}

struct Turn {
    id: u32,
    epoch: Epoch,
    watch: Stopwatch,
    language: Language,
    /// Set when the words are to be written down, and never acted on.
    dictating: bool,
    target: Option<AppRef>,
    task: Option<Task>,
    deadline: Option<Deadline>,
    /// Any sample other than digital zero, which is what macOS sends without permission.
    mic_alive: bool,
    mic_frames: bool,
}

impl Turn {
    fn new(id: u32, epoch: Epoch, at: Instant) -> Self {
        Self {
            id,
            epoch,
            watch: Stopwatch::start(at),
            language: Language::English,
            dictating: false,
            target: None,
            task: None,
            deadline: None,
            mic_alive: false,
            mic_frames: false,
        }
    }
}

/// A line that was cut off, waiting for the speaker to confirm it is silent.
struct Fading {
    turn: u32,
    watch: Stopwatch,
    deadline: Deadline,
}

struct Engine {
    platform: Arc<dyn Platform>,
    microphone: Box<dyn Microphone>,
    speaker: Box<dyn Speaker>,
    stop: StopController,
    speech: UnboundedSender<SpeechCommand>,
    data_dir: PathBuf,
    emit: Box<dyn Fn(&CoreEvent) + Send>,
    snapshot: Arc<Mutex<Snapshot>>,
    audio: AudioSink,
    internal: UnboundedSender<Internal>,
    policy: PolicyEngine,
    catalog: Catalog,
    settings: Settings,
    state: SessionState,
    status: SpeechStatus,
    turn: Turn,
    question: Option<(Vec<AppRef>, Deadline)>,
    /// The turn the speaker was last opened for.
    sounding: Option<u32>,
    fading: Option<Fading>,
    last_level: Instant,
}

impl Engine {
    async fn run(mut self, mut inbox: Inbox) {
        loop {
            let wake = [self.turn.deadline, self.fading.as_ref().map(|f| f.deadline)]
                .into_iter()
                .flatten()
                .min();
            let timer = async {
                match wake {
                    Some(at) => tokio::time::sleep_until(at).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                biased;
                command = inbox.commands.recv() => {
                    let Some(command) = command else { break };
                    if let Command::Release { .. } = command {
                        // Words already captured belong to the turn, even if not yet forwarded.
                        while let Ok(event) = inbox.audio.try_recv() {
                            self.on_audio(event);
                        }
                    }
                    self.on_command(command);
                }
                Some(event) = inbox.audio.recv() => self.on_audio(event),
                Some(event) = inbox.internal.recv() => self.on_internal(event),
                Some(event) = inbox.speech.recv() => self.on_speech(event),
                () = timer => self.on_timer(),
            }
        }
        self.microphone.close();
        self.speaker.close();
    }

    // ---- What arrives ----

    fn on_command(&mut self, command: Command) {
        match command {
            Command::Talk { at } => self.talk(at),
            Command::Release { at } if self.state == SessionState::Listening => self.release(at),
            Command::Release { .. } => {}
            Command::Stop { at } => self.stop_everything(at),
            Command::Ask { text, at } => self.typed(text, at),
            Command::SampleVoice { at } => {
                self.begin(at);
                self.go(SessionState::Idle);
                self.go(SessionState::Thinking);
                self.say(&Say::Sample);
            }
            Command::Dismiss if self.state == SessionState::Problem => self.go(SessionState::Idle),
            Command::Dismiss => {}
            Command::Settings(settings) => {
                if settings.save(&self.data_dir.join(SETTINGS_FILE)).is_err() {
                    self.notice("Settings could not be saved, so they will reset when you quit.");
                }
                self.policy.set_blocked_apps(settings.blocked_apps.iter().map(String::as_str));
                self.settings = settings.clone();
                self.emit(CoreEvent::Settings { settings });
            }
        }
    }

    fn on_audio(&mut self, event: AudioEvent) {
        let listening = self.state == SessionState::Listening;
        match event {
            AudioEvent::Mic { turn, pcm, at } if listening && turn == self.turn.id => {
                self.turn.watch.mark(Mark::MicFirstFrame, at);
                self.turn.mic_frames = true;
                self.turn.mic_alive |= pcm.iter().any(|s| *s != 0);
                let _ = self.speech.send(SpeechCommand::Audio(pcm));
            }
            AudioEvent::MicFailed { turn } if listening && turn == self.turn.id => {
                self.problem(ProblemCode::MicUnavailable);
            }
            AudioEvent::Level { source, value } => {
                let wanted = match source {
                    LevelSource::User => listening,
                    LevelSource::Agent => self.state == SessionState::Speaking,
                };
                if wanted && self.last_level.elapsed() >= LEVEL_EVERY {
                    self.last_level = Instant::now();
                    self.emit(CoreEvent::Level { source, value });
                }
            }
            AudioEvent::PlaybackStarted { turn, at } => {
                if self.speaking(turn) {
                    self.turn.watch.mark(Mark::PlaybackStart, at);
                } else if let Some(f) = self.fading.as_mut().filter(|f| f.turn == turn) {
                    f.watch.mark(Mark::PlaybackStart, at);
                }
            }
            AudioEvent::PlaybackFinished { turn } => {
                if self.speaking(turn) {
                    self.finish_turn();
                    self.go(SessionState::Idle);
                }
                self.faded(turn, None);
            }
            AudioEvent::Quiet { turn, at } => self.faded(turn, Some(at)),
            AudioEvent::SpeakerFailed { turn } => {
                if self.speaking(turn) {
                    self.cannot_speak();
                }
                self.faded(turn, None);
            }
            AudioEvent::Mic { .. } | AudioEvent::MicFailed { .. } => {}
        }
    }

    fn on_speech(&mut self, event: SpeechEvent) {
        use SessionState::{Listening, Speaking, Transcribing};
        match event {
            SpeechEvent::Ready { stt, tts } => {
                self.status = SpeechStatus::Ready { stt, tts };
                self.emit(CoreEvent::Speech { status: self.status.clone() });
            }
            SpeechEvent::Lost { detail } => {
                self.status = SpeechStatus::Lost { detail };
                self.emit(CoreEvent::Speech { status: self.status.clone() });
                match self.state {
                    Listening | Transcribing => self.problem(ProblemCode::SpeechLost),
                    Speaking => self.cannot_speak(),
                    _ => {}
                }
            }
            SpeechEvent::Partial { turn, text } => {
                if turn == self.turn.id && self.state == Listening {
                    self.turn.watch.mark(Mark::FirstPartial, Instant::now());
                    self.emit(CoreEvent::Transcript { turn, text, settled: false });
                }
            }
            SpeechEvent::Final { turn, readings } => {
                if turn == self.turn.id && self.state == Transcribing {
                    if self.turn.dictating {
                        self.take_down(&readings);
                    } else {
                        self.understand(&readings);
                    }
                }
            }
            SpeechEvent::VoiceBegin { turn, rate } => {
                if self.speaking(turn) && self.stop.open_gate(self.turn.epoch, turn) {
                    let device = self.settings.output_device.as_deref();
                    self.speaker.begin(turn, rate, device, self.audio.clone());
                    self.sounding = Some(turn);
                    self.turn.deadline = Some(Deadline::now() + MAX_SPEAK);
                }
            }
            SpeechEvent::VoiceAudio { turn, pcm } => {
                if self.speaking(turn) {
                    self.turn.watch.mark(Mark::TtsFirstAudio, Instant::now());
                    self.speaker.push(turn, &pcm);
                }
            }
            SpeechEvent::VoiceEnd { turn } => {
                if self.speaking(turn) {
                    self.speaker.end(turn);
                }
            }
            SpeechEvent::Failed { turn } if turn == self.turn.id => match self.state {
                Listening | Transcribing => self.problem(ProblemCode::SpeechFailed),
                Speaking => self.cannot_speak(),
                _ => {}
            },
            SpeechEvent::Failed { .. } => {}
        }
    }

    fn on_internal(&mut self, event: Internal) {
        let acting = self.state == SessionState::Acting;
        match event {
            Internal::Apps(apps) => self.catalog = Catalog::new(apps),
            Internal::Launched { turn } if acting && turn == self.turn.id => {
                self.set_step(0, StepStatus::Done, None);
                self.set_step(1, StepStatus::Active, None);
            }
            Internal::Acted { turn, outcome } if acting && turn == self.turn.id => {
                self.report(outcome);
            }
            Internal::Launched { .. } | Internal::Acted { .. } => {}
        }
    }

    fn on_timer(&mut self) {
        let now = Deadline::now();
        if self.fading.as_ref().is_some_and(|f| f.deadline <= now) {
            let turn = self.fading.as_ref().map_or(0, |f| f.turn);
            self.faded(turn, None);
        }
        if self.turn.deadline.is_some_and(|d| d <= now) {
            self.turn.deadline = None;
            match self.state {
                SessionState::Listening => self.release(Instant::now()),
                SessionState::Transcribing => self.problem(ProblemCode::SpeechTimeout),
                SessionState::Speaking => self.cannot_speak(),
                _ => {}
            }
        }
    }

    // ---- One turn ----

    fn talk(&mut self, at: Instant) {
        // Talking while already listening restarts nothing, but the handle has raised the epoch.
        if self.state == SessionState::Listening {
            self.turn.epoch = self.stop.halt();
            return;
        }
        let id = self.begin(at);
        match self.status {
            SpeechStatus::Ready { .. } => {}
            SpeechStatus::Starting => return self.problem(ProblemCode::SpeechStarting),
            SpeechStatus::Lost { .. } => return self.problem(ProblemCode::SpeechLost),
        }
        self.turn.dictating = self.settings.mode == Mode::Dictation;
        let _ = self.speech.send(if self.turn.dictating {
            let hindi = self.settings.dictation_language == DictationLanguage::Hindi;
            SpeechCommand::Dictate { turn: id, hindi }
        } else {
            SpeechCommand::Listen { turn: id }
        });
        let device = self.settings.input_device.as_deref();
        self.microphone.open(id, device, self.audio.clone());
        self.turn.deadline = Some(Deadline::now() + MAX_LISTEN);
        self.go(SessionState::Listening);
        self.refresh_apps();
    }

    /// Ends whatever was going on and starts a new turn.
    fn begin(&mut self, at: Instant) -> u32 {
        self.cut_short(at);
        // Skips zero, which means "nobody" to the output gate.
        let id = self.turn.id.checked_add(1).unwrap_or(1);
        self.turn = Turn::new(id, self.stop.halt(), at);
        id
    }

    fn typed(&mut self, text: String, at: Instant) {
        self.begin(at);
        self.go(SessionState::Idle);
        if !text.is_empty() {
            let hindi = text.chars().any(|c| ('\u{0900}'..='\u{097f}').contains(&c));
            self.understand(&[Reading { hindi, text }]);
        }
    }

    /// Dictation ends here. Nothing in the words can reach the command grammar.
    fn take_down(&mut self, readings: &[Reading]) {
        self.turn.watch.mark(Mark::FinalText, Instant::now());
        self.question = None;
        let text = readings.first().map(|r| tidy(&r.text)).unwrap_or_default();
        if text.is_empty() {
            self.finish_turn();
            self.go(SessionState::Idle);
            return self.notice("I didn't hear any words.");
        }
        let turn = self.turn.id;
        self.emit(CoreEvent::Transcript { turn, text: text.clone(), settled: true });
        self.emit(CoreEvent::Dictation { turn, text });
        self.finish_turn();
        self.go(SessionState::Idle);
    }

    fn release(&mut self, at: Instant) {
        self.turn.watch.mark(Mark::TalkUp, at);
        self.microphone.close();
        let turn = self.turn.id;
        if !self.turn.mic_frames {
            let _ = self.speech.send(SpeechCommand::Forget { turn });
            self.turn.deadline = None;
            self.go(SessionState::Idle);
            self.notice("Hold the key while you speak, then let go.");
        } else if !self.turn.mic_alive {
            self.problem(ProblemCode::MicSilent);
        } else {
            let _ = self.speech.send(SpeechCommand::Finish { turn });
            self.turn.deadline = Some(Deadline::now() + MAX_TRANSCRIBE);
            self.go(SessionState::Transcribing);
        }
    }

    fn understand(&mut self, readings: &[Reading]) {
        self.turn.watch.mark(Mark::FinalText, Instant::now());
        self.turn.deadline = None;
        if readings.is_empty() {
            self.finish_turn();
            self.go(SessionState::Idle);
            self.notice("I didn't hear any words.");
            return;
        }
        let (intent, language) = interpret(readings, &self.catalog);
        self.turn.language = language;
        let shown = readings
            .iter()
            .find(|r| r.hindi == (language == Language::Hindi))
            .unwrap_or(&readings[0]);
        let (turn, text) = (self.turn.id, shown.text.clone());
        self.emit(CoreEvent::Transcript { turn, text, settled: true });
        self.turn.watch.mark(Mark::Intent, Instant::now());
        self.go(SessionState::Thinking);

        let asked = self
            .question
            .take()
            .filter(|(_, until)| Deadline::now() < *until)
            .map(|(apps, _)| apps);
        match intent {
            Intent::Stop => self.stop_everything(Instant::now()),
            Intent::Open(app) => self.propose(app),
            Intent::Unsure(apps) => self.ask(apps),
            Intent::OpenWhat => self.say(&Say::WhichApp),
            Intent::UnknownApp(name) => self.say(&Say::UnknownApp(name)),
            Intent::DoNot => self.say(&Say::LeftClosed),
            Intent::Yes => match asked {
                Some(mut apps) if apps.len() == 1 => self.propose(apps.remove(0)),
                // Yes to "Notes or Chrome?" settles nothing.
                Some(apps) => self.ask(apps),
                None => self.say(&Say::OnlyOpensApps),
            },
            Intent::No if asked.is_some() => self.say(&Say::LeftClosed),
            Intent::No => self.say(&Say::OnlyOpensApps),
            Intent::Other => match asked.and_then(|apps| self.named(readings, &apps)) {
                Some(app) => self.propose(app),
                None => self.say(&Say::OnlyOpensApps),
            },
        }
    }

    /// The bare name of an app that was just offered, in answer to "Did you mean…?"
    fn named(&self, readings: &[Reading], offered: &[AppRef]) -> Option<AppRef> {
        readings.iter().find_map(|r| match self.catalog.find(&r.text) {
            Match::Exact(app) if offered.contains(&app) => Some(app),
            _ => None,
        })
    }

    fn ask(&mut self, apps: Vec<AppRef>) {
        let names = apps.iter().map(|a| a.name.clone()).collect();
        self.question = Some((apps, Deadline::now() + QUESTION_LIFETIME));
        self.say(&Say::DidYouMean(names));
    }

    fn propose(&mut self, app: AppRef) {
        self.policy.set_kill_switch(kill_switch(&self.data_dir));
        let action = Action::OpenApp { app: app.clone() };
        let authorization = match self.policy.decide(action, Level::Free, Instant::now()) {
            Decision::Allow(authorization) => authorization,
            Decision::NeedsApproval(request) => {
                self.policy.decline(&request.id);
                return self.say(&Say::NeedsApproval);
            }
            Decision::Block(BlockReason::BlockedApp(name)) => {
                return self.say(&Say::BlockedApp(name));
            }
            Decision::Block(_) => return self.say(&Say::ActionsOff),
        };
        let step = |label: String, status| Step { label, status, evidence: None };
        let task = Task {
            turn: self.turn.id,
            title: format!("Open {}", app.name),
            steps: vec![
                step(format!("Open {}", app.name), StepStatus::Active),
                step("Check that it's in front".into(), StepStatus::Waiting),
            ],
        };
        self.turn.target = Some(app);
        self.turn.task = Some(task.clone());
        self.turn.watch.mark(Mark::ActionStart, Instant::now());
        self.go(SessionState::Acting);
        self.emit(CoreEvent::Task { task });

        let (turn, epoch) = (self.turn.id, self.turn.epoch);
        let (platform, stop, internal) =
            (self.platform.clone(), self.stop.clone(), self.internal.clone());
        tokio::spawn(async move {
            let launched = || {
                let _ = internal.send(Internal::Launched { turn });
            };
            let outcome = executor::run(platform, authorization, stop, epoch, launched).await;
            let _ = internal.send(Internal::Acted { turn, outcome });
        });
    }

    fn report(&mut self, outcome: Outcome) {
        let Some(name) = self.turn.target.as_ref().map(|a| a.name.clone()) else { return };
        let (status, evidence, say) = match outcome {
            Outcome::Opened => {
                self.turn.watch.mark(Mark::Verified, Instant::now());
                (StepStatus::Done, format!("{name} is in front"), Say::Opened(name))
            }
            Outcome::Behind => (
                StepStatus::Failed,
                format!("{name} is running behind another app"),
                Say::OpenedBehind(name),
            ),
            Outcome::NotConfirmed => (
                StepStatus::Failed,
                format!("{name} was not seen running"),
                Say::NotConfirmed(name),
            ),
            Outcome::Failed => {
                self.set_step(0, StepStatus::Failed, Some("macOS would not open it".into()));
                self.set_step(1, StepStatus::Cancelled, None);
                return self.say(&Say::OpenFailed(name));
            }
            // The stop command itself is already on its way.
            Outcome::Stopped => return,
        };
        self.set_step(1, status, Some(evidence));
        self.say(&say);
    }

    fn say(&mut self, say: &Say) {
        let line = line(say, choose(self.settings.reply_language, self.turn.language));
        let turn = self.turn.id;
        self.emit(CoreEvent::Reply { turn, text: line.shown });
        let muted = self.settings.mute_replies && *say != Say::Sample;
        if muted || !matches!(self.status, SpeechStatus::Ready { .. }) {
            self.finish_turn();
            return self.go(SessionState::Idle);
        }
        self.turn.watch.mark(Mark::TtsRequest, Instant::now());
        self.turn.deadline = Some(Deadline::now() + MAX_WAIT_FOR_VOICE);
        let (text, hindi) = (line.spoken, line.hindi_voice);
        let _ = self.speech.send(SpeechCommand::Say { turn, text, hindi });
        self.go(SessionState::Speaking);
    }

    // ---- Ways a turn ends ----

    fn stop_everything(&mut self, at: Instant) {
        self.policy.cancel_all();
        self.question = None;
        let launched = self.state == SessionState::Acting;
        let name = self.turn.target.as_ref().map(|a| a.name.clone());
        let was_busy = !matches!(self.state, SessionState::Idle | SessionState::Problem);
        self.cut_short(at);
        self.stop.halt();
        self.go(SessionState::Idle);
        match name {
            Some(name) if launched => {
                self.notice(&format!(
                    "Stopped. {name} may still open if macOS had already started it."
                ));
            }
            _ if was_busy => self.notice("Stopped."),
            _ => {}
        }
    }

    /// Abandons the current turn, whatever it was doing.
    fn cut_short(&mut self, at: Instant) {
        use SessionState::{Acting, Idle, Listening, Problem, Speaking, Transcribing};
        let turn = self.turn.id;
        match self.state {
            Idle | Problem => return,
            Listening | Transcribing => {
                self.microphone.close();
                let _ = self.speech.send(SpeechCommand::Forget { turn });
            }
            Speaking => {
                let _ = self.speech.send(SpeechCommand::Hush { turn });
                if self.sounding == Some(turn) {
                    return self.fade(at);
                }
            }
            Acting => {
                if let Some(task) = &mut self.turn.task {
                    for step in &mut task.steps {
                        if matches!(step.status, StepStatus::Active | StepStatus::Waiting) {
                            step.status = StepStatus::Cancelled;
                        }
                    }
                    let task = task.clone();
                    self.emit(CoreEvent::Task { task });
                }
            }
            _ => {}
        }
        self.turn.watch.mark(Mark::Interrupt, at);
        self.finish_turn();
    }

    /// The gate is already shut. The timing is complete once the speaker reports silence.
    fn fade(&mut self, at: Instant) {
        if let Some(older) = self.fading.take() {
            self.save_timing(older.turn, older.watch);
        }
        self.turn.deadline = None;
        self.turn.watch.mark(Mark::Interrupt, at);
        let watch = std::mem::replace(&mut self.turn.watch, Stopwatch::start(at));
        let deadline = Deadline::now() + MAX_WAIT_FOR_QUIET;
        self.fading = Some(Fading { turn: self.turn.id, watch, deadline });
    }

    fn faded(&mut self, turn: u32, quiet_at: Option<Instant>) {
        // A newer line may already be using the speaker.
        if self.sounding == Some(turn) && !self.speaking(turn) {
            self.speaker.close();
            self.sounding = None;
        }
        if let Some(mut f) = self.fading.take_if(|f| f.turn == turn) {
            if let Some(at) = quiet_at {
                f.watch.mark(Mark::Quiet, at);
            }
            self.save_timing(f.turn, f.watch);
        }
    }

    /// The reply stays on screen, so this is a remark and not a failure of the turn.
    fn cannot_speak(&mut self) {
        let _ = self.speech.send(SpeechCommand::Hush { turn: self.turn.id });
        self.stop.gate.close();
        self.speaker.close();
        self.sounding = None;
        self.finish_turn();
        self.go(SessionState::Idle);
        self.notice("I couldn't say that out loud, so it's only written here.");
    }

    fn problem(&mut self, code: ProblemCode) {
        if matches!(self.state, SessionState::Listening | SessionState::Transcribing) {
            self.microphone.close();
            let _ = self.speech.send(SpeechCommand::Forget { turn: self.turn.id });
            self.finish_turn();
        }
        self.turn.deadline = None;
        self.go(SessionState::Problem);
        let (message, fix) = match code {
            ProblemCode::SpeechStarting => {
                ("Speech is still starting.", "Try again in a few seconds.")
            }
            ProblemCode::SpeechLost => match &self.status {
                SpeechStatus::Lost { detail } => {
                    (detail.as_str(), "It restarts by itself. Try again in a few seconds.")
                }
                _ => ("Speech stopped working.", "Try again in a few seconds."),
            },
            ProblemCode::SpeechFailed => ("That couldn't be written down.", "Try saying it again."),
            ProblemCode::SpeechTimeout => {
                ("Writing that down took too long.", "Try again with a shorter sentence.")
            }
            ProblemCode::MicUnavailable => (
                "The microphone could not be opened.",
                "Check that it's plugged in, or choose another one in Settings.",
            ),
            ProblemCode::MicSilent => (
                "The microphone sent complete silence.",
                "Allow it in System Settings, Privacy & Security, Microphone. If it's allowed, check its mute switch.",
            ),
        };
        let problem = Problem { code, message: message.into(), fix: fix.into() };
        self.emit(CoreEvent::Problem { problem });
    }

    fn finish_turn(&mut self) {
        self.turn.deadline = None;
        let watch = std::mem::replace(&mut self.turn.watch, Stopwatch::start(Instant::now()));
        self.save_timing(self.turn.id, watch);
    }

    fn save_timing(&mut self, turn: u32, watch: Stopwatch) {
        let (stt, tts) = match &self.status {
            SpeechStatus::Ready { stt, tts } => (stt.model.clone(), tts.model.clone()),
            _ => Default::default(),
        };
        let timing = watch.finish(turn, stt, tts, self.microphone.is_synthetic());
        if timing.append_to(&self.data_dir.join(TIMINGS_FILE)).is_err() {
            self.notice("Timings could not be saved.");
        }
        self.emit(CoreEvent::Timing { timing });
    }

    // ---- Helpers ----

    fn speaking(&self, turn: u32) -> bool {
        self.state == SessionState::Speaking && turn == self.turn.id
    }

    fn set_step(&mut self, index: usize, status: StepStatus, evidence: Option<String>) {
        let Some(task) = &mut self.turn.task else { return };
        if let Some(step) = task.steps.get_mut(index) {
            (step.status, step.evidence) = (status, evidence);
        }
        let task = task.clone();
        self.emit(CoreEvent::Task { task });
    }

    fn go(&mut self, next: SessionState) {
        debug_assert!(self.state.can_become(next), "{:?} to {next:?}", self.state);
        self.state = next;
        self.emit(CoreEvent::State { state: next, turn: self.turn.id });
    }

    fn notice(&self, text: &str) {
        self.emit(CoreEvent::Notice { text: text.into() });
    }

    fn emit(&self, event: CoreEvent) {
        self.snapshot.lock().unwrap_or_else(PoisonError::into_inner).apply(&event);
        (self.emit)(&event);
    }

    /// Apps come and go, so the list is read again at each turn without holding it up.
    fn refresh_apps(&self) {
        let (platform, internal) = (self.platform.clone(), self.internal.clone());
        tokio::task::spawn_blocking(move || {
            let _ = internal.send(Internal::Apps(platform.installed_apps()));
        });
    }
}

/// The local kill switch: a file in the data folder. If that cannot be checked, actions are off.
fn kill_switch(data_dir: &Path) -> KillSwitch {
    match data_dir.join(KILL_FILE).try_exists() {
        Ok(false) if data_dir.is_dir() => KillSwitch::ActionsEnabled,
        Ok(true) => KillSwitch::ActionsDisabled,
        _ => KillSwitch::Unknown,
    }
}
