//! Records the voice benchmark's lines, one WAV each, through the same capture code as the app.
//!
//!     record_clips <folder> "<id>=<line to read>" ...
//!
//! Start it with `scripts/voice-bench.sh record`, which checks consent first. The microphone is
//! open only between the two presses of Return.

use bolo_core::audio::{AudioEvent, Microphone, SPEECH_RATE, SystemMic};
use std::io::{Write, stdin, stdout};
use std::path::Path;
use tokio::sync::mpsc::unbounded_channel;

fn ask(prompt: &str) -> String {
    print!("{prompt}");
    stdout().flush().unwrap();
    let mut answer = String::new();
    if stdin().read_line(&mut answer).unwrap() == 0 {
        std::process::exit(0);
    }
    answer.trim().to_lowercase()
}

fn take(turn: u32) -> Vec<i16> {
    let (sink, mut events) = unbounded_channel();
    let mut mic = SystemMic::default();
    mic.open(turn, None, sink);
    ask("  Recording. Return to finish. ");
    mic.close();
    let mut audio = Vec::new();
    // The stream's thread drops the sender once the microphone is really closed.
    while let Some(event) = events.blocking_recv() {
        match event {
            AudioEvent::Mic { pcm, .. } => audio.extend(pcm),
            AudioEvent::MicFailed { .. } => {
                eprintln!("The microphone stopped or is not allowed. Check Privacy & Security.");
                std::process::exit(1);
            }
            _ => {}
        }
    }
    audio
}

fn complaint(audio: &[i16]) -> Option<&'static str> {
    let peak = audio.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
    match (audio.len(), peak) {
        (n, _) if n < SPEECH_RATE as usize / 2 => Some("That was under half a second."),
        (_, 0..=600) => {
            Some("That was almost silent. Is this terminal allowed to use the microphone?")
        }
        (_, 32_700..) => Some("That was too loud and is distorted."),
        _ => None,
    }
}

fn save(path: &Path, audio: &[i16]) {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: SPEECH_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::create(path, spec).expect("a writable clips folder");
    audio.iter().for_each(|s| wav.write_sample(*s).unwrap());
    wav.finalize().unwrap();
}

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = args.next().expect("a folder");
    let lines: Vec<(String, String)> = args
        .map(|a| a.split_once('=').map(|(i, t)| (i.into(), t.into())).expect("id=line"))
        .collect();
    let total = lines.len();
    for (n, (id, text)) in lines.into_iter().enumerate() {
        println!("\n[{}/{total}]  {text}", n + 1);
        match ask("  Return to start, s to skip, q to quit. ").as_str() {
            "s" => continue,
            // Each line is saved as it is kept, so quitting loses nothing.
            "q" => return,
            _ => {}
        }
        loop {
            let audio = take(n as u32 + 1);
            if let Some(problem) = complaint(&audio) {
                println!("  {problem}");
            }
            if !ask("  Return to keep, r to record it again. ").starts_with('r') {
                save(&Path::new(&folder).join(format!("{id}.wav")), &audio);
                break;
            }
        }
    }
}
