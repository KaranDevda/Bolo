//! Stops a real output stream 100 times and measures how long it stays audible. Plays silence.

use bolo_core::audio::{AudioEvent, Speaker, SystemSpeaker};
use bolo_core::stop::StopController;
use std::time::{Duration, Instant};
use tokio::time::timeout;

const LIMIT_MS: f64 = 100.0;

#[tokio::main]
async fn main() {
    let stop = StopController::default();
    let mut speaker = SystemSpeaker::new(stop.gate.clone());
    let mut ms = Vec::new();
    for turn in 1..=100u32 {
        let (sink, mut events) = tokio::sync::mpsc::unbounded_channel();
        let epoch = stop.halt();
        assert!(stop.open_gate(epoch, turn));
        speaker.begin(turn, 22_050, None, sink);
        speaker.push(turn, &vec![0; 22_050 * 5]);
        let wait = |e: Option<AudioEvent>| e.expect("the speaker failed");
        while !matches!(
            wait(timeout(Duration::from_secs(5), events.recv()).await.expect("no playback")),
            AudioEvent::PlaybackStarted { .. }
        ) {}
        // Different points in the buffer cycle.
        tokio::time::sleep(Duration::from_millis(20 + u64::from(turn * 7 % 23))).await;
        let pressed = Instant::now();
        stop.halt();
        loop {
            match timeout(Duration::from_secs(5), events.recv()).await {
                Ok(Some(AudioEvent::Quiet { at, .. })) => {
                    ms.push(at.saturating_duration_since(pressed).as_secs_f64() * 1000.0);
                    break;
                }
                Ok(Some(_)) => {}
                _ => {
                    ms.push(f64::INFINITY);
                    break;
                }
            }
        }
        speaker.close();
    }
    ms.sort_by(f64::total_cmp);
    let passed = ms.iter().filter(|m| **m <= LIMIT_MS).count();
    println!(
        "{passed}/100 silent within {LIMIT_MS:.0} ms: median {:.1}, p95 {:.1}, worst {:.1} ms",
        ms[49], ms[94], ms[99]
    );
    std::process::exit(i32::from(passed < 100));
}
