//! Runs the real engine, gateway, app launcher and output device on recorded phrases.
//!
//!     slice "<phrase.wav>=<expected reply>|<other acceptable reply>" ...
//!
//! Only the microphone is replaced, so results say nothing about recognising a real voice. Output
//! is a real stream of silence unless BOLO_AUDIBLE is set.

use bolo_core::audio::{AudioEvent, AudioSink, Microphone, SPEECH_RATE, Speaker, SystemSpeaker};
use bolo_core::contract::{CoreEvent, ProblemCode, SpeechStatus};
use bolo_core::engine::{Parts, start};
use bolo_core::gateway::{self, GatewayConfig};
use bolo_core::latency::{Mark, TurnTiming};
use bolo_core::state::SessionState;
use bolo_core::stop::StopController;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

const FRAME: usize = SPEECH_RATE as usize / 100;

struct FileMic {
    audio: Arc<Mutex<Vec<i16>>>,
    finished: UnboundedSender<()>,
}

impl Microphone for FileMic {
    fn open(&mut self, turn: u32, _: Option<&str>, sink: AudioSink) {
        let (audio, finished) = (self.audio.lock().unwrap().clone(), self.finished.clone());
        std::thread::spawn(move || {
            let began = Instant::now();
            for (i, pcm) in audio.chunks(FRAME).enumerate() {
                let due = began + Duration::from_millis(10) * i as u32;
                std::thread::sleep(due.saturating_duration_since(Instant::now()));
                let _ = sink.send(AudioEvent::Mic { turn, pcm: pcm.into(), at: Instant::now() });
            }
            let _ = finished.send(());
        });
    }
    fn close(&mut self) {}
    fn is_synthetic(&self) -> bool {
        true
    }
}

struct Silent(SystemSpeaker);
impl Speaker for Silent {
    fn begin(&mut self, turn: u32, rate: u32, device: Option<&str>, sink: AudioSink) {
        self.0.begin(turn, rate, device, sink);
    }
    fn push(&mut self, turn: u32, pcm: &[i16]) {
        self.0.push(turn, &vec![0; pcm.len()]);
    }
    fn end(&mut self, turn: u32) {
        self.0.end(turn);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

#[tokio::main]
async fn main() {
    let cases: Vec<(String, String)> = std::env::args()
        .skip(1)
        .map(|a| a.split_once('=').map(|(f, e)| (f.into(), e.into())).expect("file.wav=reply"))
        .collect();
    let data_dir = std::env::temp_dir().join(format!("slice-{}", std::process::id()));
    std::fs::create_dir_all(&data_dir).unwrap();

    let stop = StopController::default();
    let audio = Arc::new(Mutex::new(Vec::new()));
    let (finished, mut mic_done) = unbounded_channel();
    let (speech_tx, speech_events) = unbounded_channel();
    let (emit, mut events) = unbounded_channel();
    let speaker = SystemSpeaker::new(stop.gate.clone());
    let handle = start(Parts {
        platform: Arc::new(bolo_platform::Native),
        microphone: Box::new(FileMic { audio: audio.clone(), finished }),
        speaker: if std::env::var_os("BOLO_AUDIBLE").is_some() {
            Box::new(speaker)
        } else {
            Box::new(Silent(speaker))
        },
        speech: gateway::launch(GatewayConfig::from_env(), speech_tx),
        speech_events,
        stop,
        data_dir: data_dir.clone(),
        emit: Box::new(move |e| {
            let _ = emit.send(e.clone());
        }),
    });

    let began = Instant::now();
    loop {
        match events.recv().await.unwrap() {
            CoreEvent::Speech { status: SpeechStatus::Ready { stt, tts } } => {
                println!("ready in {:.1?}: {} / {}", began.elapsed(), stt.model, tts.model);
                break;
            }
            CoreEvent::Speech { status: SpeechStatus::Lost { detail } } => {
                eprintln!("{detail}");
                std::process::exit(1);
            }
            _ => {}
        }
    }
    tokio::time::sleep(Duration::from_millis(500)).await;

    let (mut failures, mut timings) = (0, Vec::new());
    for (file, expected) in cases {
        let mut wav = hound::WavReader::open(&file).expect("a 16 kHz mono wav");
        assert_eq!((wav.spec().sample_rate, wav.spec().channels), (SPEECH_RATE, 1), "{file}");
        *audio.lock().unwrap() = wav.samples::<i16>().map(Result::unwrap).collect();
        handle.talk();
        mic_done.recv().await;
        handle.release();
        let (mut heard, mut reply, mut partials) = (String::new(), String::new(), 0);
        loop {
            match tokio::time::timeout(Duration::from_secs(40), events.recv()).await {
                Ok(Some(CoreEvent::Transcript { settled: false, .. })) => partials += 1,
                Ok(Some(CoreEvent::Transcript { text, .. })) => heard = text,
                Ok(Some(CoreEvent::Reply { text, .. })) => reply = text,
                Ok(Some(CoreEvent::Problem { problem })) => {
                    reply = format!("{:?}", problem.code);
                    assert_ne!(problem.code, ProblemCode::SpeechStarting);
                    break;
                }
                Ok(Some(CoreEvent::Timing { timing })) => timings.push(timing),
                Ok(Some(CoreEvent::State { state: SessionState::Idle, .. })) => break,
                Ok(Some(_)) => {}
                Ok(None) | Err(_) => {
                    reply = "nothing happened for 40 s".into();
                    break;
                }
            }
        }
        let ok = expected.split('|').any(|e| e == reply);
        failures += usize::from(!ok);
        println!(
            "{} heard {heard:?} ({partials} partials), said {reply:?}",
            if ok { "ok  " } else { "FAIL" }
        );
        if !ok {
            println!("     expected {expected:?}");
        }
    }

    println!("\nstage (synthetic speech)          median      p95    n");
    for (name, from, to) in [
        ("key down to first mic frame", Mark::TalkDown, Mark::MicFirstFrame),
        ("key down to first partial", Mark::TalkDown, Mark::FirstPartial),
        ("key up to final text", Mark::TalkUp, Mark::FinalText),
        ("action to verified", Mark::ActionStart, Mark::Verified),
        ("reply text to first audio", Mark::TtsRequest, Mark::TtsFirstAudio),
        ("key up to voice heard", Mark::TalkUp, Mark::PlaybackStart),
    ] {
        report(name, &timings, from, to);
    }
    let _ = std::fs::remove_dir_all(data_dir);
    std::process::exit(i32::from(failures > 0));
}

fn report(name: &str, timings: &[TurnTiming], from: Mark, to: Mark) {
    let mut ms: Vec<f64> = timings.iter().filter_map(|t| t.between(from, to)).collect();
    if ms.is_empty() {
        return println!("{name:<30} {:>9}", "none");
    }
    ms.sort_by(f64::total_cmp);
    let at = |q: f64| ms[((ms.len() as f64 * q).ceil() as usize).clamp(1, ms.len()) - 1];
    println!("{name:<30} {:>6.0} ms {:>5.0} ms {:>4}", at(0.5), at(0.95), ms.len());
}
