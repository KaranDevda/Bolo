//! The whole engine against fakes: no microphone, speaker, gateway or real apps.

use bolo_core::audio::{AudioEvent, AudioSink, Microphone, Speaker};
use bolo_core::contract::{CoreEvent, ProblemCode, ProviderInfo, StepStatus, Task};
use bolo_core::engine::{Handle, Parts, start};
use bolo_core::gateway::{SpeechCommand, SpeechEvent};
use bolo_core::intent::Reading;
use bolo_core::latency::Mark;
use bolo_core::settings::{Mode, ReplyLanguage, Settings};
use bolo_core::state::SessionState::{self, *};
use bolo_core::stop::{OutputGate, StopController};
use bolo_platform::{AppStatus, Platform, PlatformError};
use bolo_policy::AppRef;
use std::sync::{Arc, Mutex, mpsc as std_mpsc};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::timeout;

fn app(id: &str, name: &str) -> AppRef {
    AppRef { bundle_id: id.into(), name: name.into() }
}

struct FakePlatform {
    opened: Mutex<Vec<String>>,
    status: Mutex<AppStatus>,
    /// When set, `open_app` waits here, as a slow system would.
    hold: Mutex<Option<std_mpsc::Receiver<()>>>,
    refuse: bool,
}

impl Platform for FakePlatform {
    fn installed_apps(&self) -> Vec<AppRef> {
        vec![
            app("com.apple.finder", "Finder"),
            app("com.apple.Notes", "Notes"),
            app("com.apple.Passwords", "Passwords"),
        ]
    }
    fn open_app(&self, app: &AppRef) -> Result<(), PlatformError> {
        self.opened.lock().unwrap().push(app.name.clone());
        if let Some(hold) = self.hold.lock().unwrap().take() {
            let _ = hold.recv();
        }
        if self.refuse { Err(PlatformError::OpenFailed) } else { Ok(()) }
    }
    fn app_status(&self, _: &AppRef) -> Result<AppStatus, PlatformError> {
        Ok(*self.status.lock().unwrap())
    }
}

type Mic = Arc<Mutex<Option<(u32, AudioSink)>>>;
struct FakeMic(Mic);
impl Microphone for FakeMic {
    fn open(&mut self, turn: u32, _: Option<&str>, sink: AudioSink) {
        *self.0.lock().unwrap() = Some((turn, sink));
    }
    fn close(&mut self) {
        *self.0.lock().unwrap() = None;
    }
    fn is_synthetic(&self) -> bool {
        true
    }
}

type Out = Arc<Mutex<Option<(u32, AudioSink)>>>;
struct FakeSpeaker(Out);
impl Speaker for FakeSpeaker {
    fn begin(&mut self, turn: u32, _: u32, _: Option<&str>, sink: AudioSink) {
        *self.0.lock().unwrap() = Some((turn, sink));
    }
    fn push(&mut self, _: u32, _: &[i16]) {}
    fn end(&mut self, _: u32) {}
    fn close(&mut self) {
        *self.0.lock().unwrap() = None;
    }
}

struct Rig {
    handle: Handle,
    platform: Arc<FakePlatform>,
    mic: Mic,
    out: Out,
    gate: Arc<OutputGate>,
    gateway: UnboundedSender<SpeechEvent>,
    sent: UnboundedReceiver<SpeechCommand>,
    events: UnboundedReceiver<CoreEvent>,
    seen: Vec<CoreEvent>,
    dir: tempfile::TempDir,
}

fn rig_with(platform: FakePlatform) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let platform = Arc::new(platform);
    let (mic, out) = (Mic::default(), Out::default());
    let stop = StopController::default();
    let (speech, sent) = unbounded_channel();
    let (gateway, speech_events) = unbounded_channel();
    let (emit, events) = unbounded_channel();
    let gate = stop.gate.clone();
    let handle = start(Parts {
        platform: platform.clone(),
        microphone: Box::new(FakeMic(mic.clone())),
        speaker: Box::new(FakeSpeaker(out.clone())),
        stop,
        speech,
        speech_events,
        data_dir: dir.path().into(),
        emit: Box::new(move |e| {
            let _ = emit.send(e.clone());
        }),
    });
    Rig { handle, platform, mic, out, gate, gateway, sent, events, seen: vec![], dir }
}

fn platform(status: AppStatus) -> FakePlatform {
    FakePlatform {
        opened: Mutex::default(),
        status: Mutex::new(status),
        hold: Mutex::default(),
        refuse: false,
    }
}

async fn rig() -> Rig {
    ready(rig_with(platform(AppStatus::Frontmost))).await
}

async fn ready(mut r: Rig) -> Rig {
    let info = |m: &str| ProviderInfo { provider: "fake".into(), model: m.into(), local: true };
    r.gateway.send(SpeechEvent::Ready { stt: info("stt"), tts: info("tts") }).unwrap();
    r.until(|e| matches!(e, CoreEvent::Speech { .. })).await;
    // The app list is read on another thread.
    tokio::time::sleep(Duration::from_millis(30)).await;
    r
}

impl Rig {
    async fn until(&mut self, test: impl Fn(&CoreEvent) -> bool) -> CoreEvent {
        loop {
            let event = timeout(Duration::from_secs(120), self.events.recv())
                .await
                .unwrap_or_else(|_| panic!("never happened; saw {:#?}", self.seen))
                .unwrap();
            self.seen.push(event.clone());
            if test(&event) {
                return event;
            }
        }
    }
    async fn state(&mut self, wanted: SessionState) {
        self.until(|e| matches!(e, CoreEvent::State { state, .. } if *state == wanted)).await;
    }
    fn turn(&self) -> u32 {
        self.handle.snapshot().turn
    }
    fn frames(&self, sample: i16) {
        let (turn, sink) = self.mic.lock().unwrap().clone().expect("the microphone is open");
        sink.send(AudioEvent::Mic { turn, pcm: vec![sample; 160], at: Instant::now() }).unwrap();
    }
    fn hear(&self, en: &str, hi: &str) {
        let readings = [(false, en), (true, hi)]
            .into_iter()
            .filter(|(_, t)| !t.is_empty())
            .map(|(hindi, t)| Reading { hindi, text: t.into() })
            .collect();
        self.gateway.send(SpeechEvent::Final { turn: self.turn(), readings }).unwrap();
    }
    async fn utter(&mut self, en: &str, hi: &str) {
        self.handle.talk();
        self.state(Listening).await;
        self.frames(900);
        self.handle.release();
        self.state(Transcribing).await;
        self.hear(en, hi);
    }
    async fn reply(&mut self) -> String {
        match self.until(|e| matches!(e, CoreEvent::Reply { .. })).await {
            CoreEvent::Reply { text, .. } => text,
            _ => unreachable!(),
        }
    }
    /// Has the gateway produce audio and waits until the speaker is open.
    async fn voice(&mut self) {
        self.state(Speaking).await;
        let turn = self.turn();
        self.gateway.send(SpeechEvent::VoiceBegin { turn, rate: 22_050 }).unwrap();
        self.gateway.send(SpeechEvent::VoiceAudio { turn, pcm: vec![500; 2205] }).unwrap();
        while self.out.lock().unwrap().is_none() {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }
    fn speaker(&self, event: impl Fn(u32) -> AudioEvent) {
        let (turn, sink) = self.out.lock().unwrap().clone().expect("the speaker is open");
        sink.send(event(turn)).unwrap();
    }
    fn opened(&self) -> Vec<String> {
        self.platform.opened.lock().unwrap().clone()
    }
    fn last_task(&self) -> Task {
        self.handle.snapshot().task.expect("a task")
    }
    fn commands(&mut self) -> Vec<SpeechCommand> {
        std::iter::from_fn(|| self.sent.try_recv().ok()).collect()
    }
}

#[tokio::test]
async fn a_spoken_command_opens_the_app_checks_it_and_answers() {
    let mut r = rig().await;
    r.utter("Open Finder", "").await;
    assert_eq!(r.reply().await, "Finder is open.");
    r.voice().await;
    r.speaker(|turn| AudioEvent::PlaybackStarted { turn, at: Instant::now() });
    r.speaker(|turn| AudioEvent::PlaybackFinished { turn });
    let CoreEvent::Timing { timing } = r.until(|e| matches!(e, CoreEvent::Timing { .. })).await
    else {
        unreachable!()
    };
    r.state(Idle).await;

    assert_eq!(r.opened(), ["Finder"]);
    assert!(r.last_task().steps.iter().all(|s| s.status == StepStatus::Done));
    for mark in [
        Mark::TalkDown,
        Mark::MicFirstFrame,
        Mark::TalkUp,
        Mark::FinalText,
        Mark::Intent,
        Mark::ActionStart,
        Mark::Verified,
        Mark::TtsRequest,
        Mark::TtsFirstAudio,
        Mark::PlaybackStart,
    ] {
        assert!(timing.marks.contains_key(&mark), "{mark:?} missing");
    }
    assert!(timing.synthetic, "test audio must never pass for a real measurement");
    let order: Vec<_> = r
        .seen
        .iter()
        .filter_map(|e| if let CoreEvent::State { state, .. } = e { Some(*state) } else { None })
        .collect();
    assert_eq!(order, [Listening, Transcribing, Thinking, Acting, Speaking, Idle]);
}

#[tokio::test]
async fn timings_on_disk_hold_no_words() {
    let mut r = rig().await;
    r.utter("Open Finder", "").await;
    r.voice().await;
    r.speaker(|turn| AudioEvent::PlaybackFinished { turn });
    r.state(Idle).await;
    let saved = std::fs::read_to_string(r.dir.path().join("timings.jsonl")).unwrap();
    assert_eq!(saved.lines().count(), 1);
    assert!(!saved.to_lowercase().contains("finder") && !saved.contains("open"), "{saved}");
}

#[tokio::test(start_paused = true)]
async fn success_is_claimed_only_when_it_is_seen() {
    for (status, reply) in [
        (AppStatus::Running, "Notes is running, but it isn't in front."),
        (AppStatus::NotRunning, "I asked Notes to open, but I can't confirm that it did."),
    ] {
        let mut r = ready(rig_with(platform(status))).await;
        r.utter("Open Notes", "").await;
        assert_eq!(r.reply().await, reply);
        assert_eq!(r.last_task().steps[1].status, StepStatus::Failed);
    }
    let mut r =
        ready(rig_with(FakePlatform { refuse: true, ..platform(AppStatus::Frontmost) })).await;
    r.utter("Open Notes", "").await;
    assert_eq!(r.reply().await, "Notes didn't open. Try again, or open it yourself.");
    assert_eq!(r.last_task().steps[0].status, StepStatus::Failed);
}

#[tokio::test]
async fn stop_closes_the_gate_before_it_returns() {
    for _ in 0..100 {
        let mut r = rig().await;
        r.utter("Open Finder", "").await;
        r.voice().await;
        let turn = r.turn();
        assert!(r.gate.is_open(turn));
        r.handle.stop();
        // Checked with no await, so the engine has had no chance to help.
        assert!(!r.gate.is_open(turn));
        r.state(Idle).await;
        // Audio still arriving for the stopped line must not open it again.
        r.gateway.send(SpeechEvent::VoiceBegin { turn, rate: 22_050 }).unwrap();
        r.gateway.send(SpeechEvent::VoiceAudio { turn, pcm: vec![500; 100] }).unwrap();
        tokio::time::sleep(Duration::from_millis(1)).await;
        assert!(!r.gate.is_open(turn));
        assert!(r.commands().contains(&SpeechCommand::Hush { turn }));
    }
}

#[tokio::test]
async fn talking_again_interrupts_and_records_when_it_went_quiet() {
    let mut r = rig().await;
    r.utter("Open Finder", "").await;
    r.voice().await;
    let (first, sink) = r.out.lock().unwrap().clone().unwrap();
    r.handle.talk();
    assert!(!r.gate.is_open(first));
    r.state(Listening).await;
    assert_eq!(r.turn(), first + 1);
    sink.send(AudioEvent::Quiet { turn: first, at: Instant::now() }).unwrap();
    let CoreEvent::Timing { timing } = r.until(|e| matches!(e, CoreEvent::Timing { .. })).await
    else {
        unreachable!()
    };
    assert_eq!(timing.turn, first);
    assert!(timing.between(Mark::Interrupt, Mark::Quiet).is_some());
}

#[tokio::test]
async fn results_that_arrive_after_stop_do_nothing() {
    let mut r = rig().await;
    r.handle.talk();
    r.state(Listening).await;
    r.frames(900);
    r.handle.release();
    r.state(Transcribing).await;
    let turn = r.turn();
    r.handle.stop();
    r.state(Idle).await;
    let readings = vec![Reading { hindi: false, text: "Open Finder".into() }];
    r.gateway.send(SpeechEvent::Final { turn, readings }).unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(r.opened().is_empty());
    assert_eq!(r.handle.snapshot().state, Idle);
}

#[tokio::test]
async fn stopping_during_an_action_cancels_the_rest_and_says_what_may_still_happen() {
    let (release, hold) = std_mpsc::channel();
    let slow = FakePlatform { hold: Mutex::new(Some(hold)), ..platform(AppStatus::Frontmost) };
    let mut r = ready(rig_with(slow)).await;
    r.utter("Open Notes", "").await;
    r.state(Acting).await;
    while r.opened().is_empty() {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    r.handle.stop();
    r.state(Idle).await;
    let notice = r.until(|e| matches!(e, CoreEvent::Notice { .. })).await;
    assert!(format!("{notice:?}").contains("Notes may still open"));
    assert!(r.last_task().steps.iter().all(|s| s.status == StepStatus::Cancelled));
    release.send(()).unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(r.handle.snapshot().reply.is_none(), "a stopped task must not announce success");
}

#[tokio::test]
async fn a_spoken_stop_word_stops() {
    let mut r = rig().await;
    r.utter("Open Finder", "रुको").await;
    r.state(Idle).await;
    assert!(r.opened().is_empty());
    assert!(r.handle.snapshot().reply.is_none());
}

#[tokio::test]
async fn an_unclear_app_is_a_question_and_yes_answers_it() {
    let mut r = rig().await;
    r.utter("Open Nodes", "").await;
    assert_eq!(r.reply().await, "Did you mean Notes?");
    assert!(r.opened().is_empty());
    r.utter("Haan", "").await;
    assert_eq!(r.reply().await, "Notes khul gaya.");
    assert_eq!(r.opened(), ["Notes"]);
}

#[tokio::test]
async fn naming_the_offered_app_also_answers() {
    let mut r = rig().await;
    r.utter("Open Nodes", "").await;
    r.reply().await;
    r.utter("Notes", "").await;
    assert_eq!(r.reply().await, "Notes is open.");
}

#[tokio::test(start_paused = true)]
async fn yes_means_nothing_after_no_or_stop_or_a_minute_or_by_itself() {
    let mut r = rig().await;
    r.utter("Yes", "").await;
    r.reply().await;
    for way in 0..3 {
        r.utter("Open Nodes", "").await;
        assert_eq!(r.reply().await, "Did you mean Notes?");
        match way {
            0 => {
                r.utter("No", "").await;
                assert_eq!(r.reply().await, "Okay, I won't open it.");
            }
            1 => {
                r.handle.stop();
                r.state(Idle).await;
            }
            _ => tokio::time::sleep(Duration::from_secs(61)).await,
        }
        r.utter("Yes", "").await;
        r.reply().await;
    }
    assert!(r.opened().is_empty());
}

#[tokio::test]
async fn the_kill_switch_and_blocked_apps_hold() {
    let mut r = rig().await;
    r.utter("Open Passwords", "").await;
    assert_eq!(r.reply().await, "Passwords is blocked, so I left it alone.");
    std::fs::write(r.dir.path().join("actions-disabled"), "").unwrap();
    r.utter("Open Finder", "").await;
    assert_eq!(r.reply().await, "Actions are turned off, so I didn't do anything.");
    assert!(r.opened().is_empty());
}

#[tokio::test]
async fn a_kill_switch_that_cannot_be_checked_counts_as_off() {
    let mut r = rig().await;
    std::fs::remove_dir_all(r.dir.path()).unwrap();
    r.utter("Open Finder", "").await;
    assert_eq!(r.reply().await, "Actions are turned off, so I didn't do anything.");
    assert!(r.opened().is_empty());
}

#[tokio::test]
async fn silence_says_whether_the_microphone_or_the_user_was_silent() {
    let mut r = rig().await;
    r.handle.talk();
    r.state(Listening).await;
    r.frames(0);
    r.handle.release();
    r.until(
        |e| matches!(e, CoreEvent::Problem { problem } if problem.code == ProblemCode::MicSilent),
    )
    .await;
    assert!(r.mic.lock().unwrap().is_none(), "the microphone must close");

    r.utter("", "").await;
    r.state(Idle).await;
    r.until(|e| matches!(e, CoreEvent::Notice { text } if text.contains("didn't hear"))).await;
}

#[tokio::test]
async fn a_quick_tap_is_not_a_command() {
    let mut r = rig().await;
    r.handle.talk();
    r.handle.release();
    r.state(Idle).await;
    let turn = r.turn();
    assert!(r.commands().contains(&SpeechCommand::Forget { turn }));
}

#[tokio::test]
async fn losing_speech_or_the_microphone_is_named_and_recoverable() {
    let mut r = rig_with(platform(AppStatus::Frontmost));
    r.handle.talk();
    r.until(|e| matches!(e, CoreEvent::Problem { problem } if problem.code == ProblemCode::SpeechStarting))
        .await;
    assert!(r.mic.lock().unwrap().is_none(), "nothing could use the audio");

    let mut r = ready(r).await;
    r.handle.talk();
    r.state(Listening).await;
    let (turn, sink) = r.mic.lock().unwrap().clone().unwrap();
    sink.send(AudioEvent::MicFailed { turn }).unwrap();
    r.until(|e| matches!(e, CoreEvent::Problem { problem } if problem.code == ProblemCode::MicUnavailable))
        .await;

    r.handle.talk();
    r.state(Listening).await;
    r.gateway.send(SpeechEvent::Lost { detail: "Speech disconnected.".into() }).unwrap();
    r.until(
        |e| matches!(e, CoreEvent::Problem { problem } if problem.code == ProblemCode::SpeechLost),
    )
    .await;
    assert!(r.mic.lock().unwrap().is_none());

    let mut r = ready(r).await;
    r.utter("Open Finder", "").await;
    assert_eq!(r.reply().await, "Finder is open.");
}

#[tokio::test(start_paused = true)]
async fn nothing_waits_forever() {
    let mut r = rig().await;
    r.handle.talk();
    r.state(Listening).await;
    r.frames(900);
    // The key is never released and the gateway never answers.
    r.state(Transcribing).await;
    r.until(|e| matches!(e, CoreEvent::Problem { problem } if problem.code == ProblemCode::SpeechTimeout))
        .await;
    // The voice never comes.
    r.utter("Open Finder", "").await;
    r.state(Speaking).await;
    r.state(Idle).await;
    assert_eq!(r.handle.snapshot().reply.as_deref(), Some("Finder is open."));
}

#[tokio::test]
async fn settings_apply_at_once_and_survive_a_restart() {
    let mut r = rig().await;
    let settings = Settings { reply_language: ReplyLanguage::Hindi, ..Default::default() };
    r.handle.change_settings(settings.clone());
    r.until(|e| matches!(e, CoreEvent::Settings { .. })).await;
    r.utter("Open Finder", "").await;
    assert_eq!(r.reply().await, "Finder खुल गया।");
    assert_eq!(Settings::load(&r.dir.path().join("settings.json")), settings);
}

#[tokio::test]
async fn dictated_words_are_written_down_and_never_acted_on() {
    let mut r = rig().await;
    r.handle.change_settings(Settings { mode: Mode::Dictation, ..Default::default() });
    r.until(|e| matches!(e, CoreEvent::Settings { .. })).await;
    r.utter("um, open Finder", "").await;
    let event = r.until(|e| matches!(e, CoreEvent::Dictation { .. })).await;
    assert!(matches!(event, CoreEvent::Dictation { text, .. } if text == "Open Finder"));
    r.state(Idle).await;
    assert!(r.opened().is_empty());
    assert!(!r.seen.iter().any(|e| matches!(e, CoreEvent::Reply { .. })));
    let turn = r.turn();
    assert!(r.commands().contains(&SpeechCommand::Dictate { turn, hindi: false }));
}

#[tokio::test]
async fn a_typed_request_takes_the_same_path_as_a_spoken_one() {
    let mut r = rig().await;
    r.handle.ask("  open Finder ");
    assert_eq!(r.reply().await, "Finder is open.");
    assert_eq!(r.opened(), ["Finder"]);
    r.handle.ask("open passwords");
    assert_eq!(r.reply().await, "Passwords is blocked, so I left it alone.");
    r.handle.ask("फाइंडर मत खोलो");
    assert_eq!(r.reply().await, "ठीक है, नहीं खोलूँगा।");
    assert_eq!(r.opened(), ["Finder"]);
}

#[tokio::test]
async fn an_app_the_user_blocked_stays_closed_until_they_allow_it() {
    let mut r = rig().await;
    let blocked = Settings { blocked_apps: vec!["com.apple.Notes".into()], ..Default::default() };
    r.handle.change_settings(blocked);
    r.handle.ask("open Notes");
    assert_eq!(r.reply().await, "Notes is blocked, so I left it alone.");
    r.handle.change_settings(Settings::default());
    r.handle.ask("open Notes");
    assert_eq!(r.reply().await, "Notes is open.");
    r.handle.ask("open passwords");
    assert_eq!(r.reply().await, "Passwords is blocked, so I left it alone.");
}

#[tokio::test]
async fn muted_replies_are_written_but_not_spoken() {
    let mut r = rig().await;
    r.handle.change_settings(Settings { mute_replies: true, ..Default::default() });
    r.handle.ask("open Finder");
    assert_eq!(r.reply().await, "Finder is open.");
    r.state(Idle).await;
    assert!(!r.commands().iter().any(|c| matches!(c, SpeechCommand::Say { .. })));
    // Trying the voice is a request to hear it.
    r.handle.sample_voice();
    r.state(Speaking).await;
    assert!(r.commands().iter().any(|c| matches!(c, SpeechCommand::Say { .. })));
}
