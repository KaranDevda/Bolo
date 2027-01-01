//! Real audio devices. Streams live on their own threads because they cannot move between threads.

use super::{AudioEvent, AudioSink, Microphone, Resampler, SPEECH_RATE, Speaker, rms};
use crate::contract::LevelSource;
use crate::stop::OutputGate;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct AudioDevices {
    pub inputs: Vec<AudioDevice>,
    pub outputs: Vec<AudioDevice>,
}

fn device_id(d: &cpal::Device) -> Option<String> {
    d.id().ok().map(|id| id.to_string())
}

/// The devices present right now.
pub fn devices() -> AudioDevices {
    let host = cpal::default_host();
    let list = |found: Vec<cpal::Device>, default: Option<cpal::Device>| {
        let default = default.as_ref().and_then(device_id);
        found
            .iter()
            .filter_map(|d| {
                let id = device_id(d)?;
                let name = d.description().ok()?.name().to_owned();
                Some(AudioDevice { is_default: Some(&id) == default.as_ref(), id, name })
            })
            .collect()
    };
    AudioDevices {
        inputs: list(
            host.input_devices().map(Iterator::collect).unwrap_or_default(),
            host.default_input_device(),
        ),
        outputs: list(
            host.output_devices().map(Iterator::collect).unwrap_or_default(),
            host.default_output_device(),
        ),
    }
}

/// The chosen device, or the system default when it is unset or unplugged.
fn pick(wanted: Option<&str>, input: bool) -> Option<cpal::Device> {
    let host = cpal::default_host();
    wanted
        .and_then(|id| host.device_by_id(&id.parse().ok()?))
        .filter(|d| if input { d.supports_input() } else { d.supports_output() })
        .or_else(|| if input { host.default_input_device() } else { host.default_output_device() })
}

/// Holds a stream open on its own thread. Dropping it ends the stream.
struct Running {
    _hold: mpsc::Sender<()>,
}

impl Running {
    fn start(
        build: impl FnOnce() -> Option<cpal::Stream> + Send + 'static,
        on_fail: impl FnOnce() + Send + 'static,
    ) -> Self {
        let (hold, released) = mpsc::channel::<()>();
        thread::spawn(move || match build() {
            Some(stream) => {
                // Returns when the sender is dropped.
                let _ = released.recv();
                drop(stream);
            }
            None => on_fail(),
        });
        Self { _hold: hold }
    }
}

#[derive(Default)]
pub struct SystemMic(Option<Running>);

impl Microphone for SystemMic {
    fn open(&mut self, turn: u32, device: Option<&str>, sink: AudioSink) {
        let device = device.map(str::to_owned);
        let failed = sink.clone();
        self.0 = Some(Running::start(
            move || input_stream(turn, device.as_deref(), sink),
            move || {
                let _ = failed.send(AudioEvent::MicFailed { turn });
            },
        ));
    }

    fn close(&mut self) {
        self.0 = None;
    }
}

fn input_stream(turn: u32, device: Option<&str>, sink: AudioSink) -> Option<cpal::Stream> {
    let device = pick(device, true)?;
    let config = device.default_input_config().ok()?;
    let stream = match config.sample_format() {
        SampleFormat::F32 => input_as::<f32>(&device, config.into(), turn, sink),
        SampleFormat::I16 => input_as::<i16>(&device, config.into(), turn, sink),
        SampleFormat::I32 => input_as::<i32>(&device, config.into(), turn, sink),
        _ => return None,
    }?;
    stream.play().ok()?;
    Some(stream)
}

fn input_as<T: SizedSample>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    turn: u32,
    sink: AudioSink,
) -> Option<cpal::Stream>
where
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels).max(1);
    let mut resampler = Resampler::new(config.sample_rate, SPEECH_RATE);
    let (mut mono, mut out) = (Vec::new(), Vec::new());
    let errors = sink.clone();
    device
        .build_input_stream(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                mono.clear();
                mono.extend(data.chunks_exact(channels).map(|frame| {
                    frame.iter().map(|s| f32::from_sample(*s)).sum::<f32>() / channels as f32
                }));
                out.clear();
                resampler.push(&mono, &mut out);
                let pcm = out.iter().map(|s| i16::from_sample(s.clamp(-1.0, 1.0))).collect();
                let _ = sink.send(AudioEvent::Mic { turn, pcm, at: Instant::now() });
                let _ =
                    sink.send(AudioEvent::Level { source: LevelSource::User, value: rms(&mono) });
            },
            move |e| {
                if is_fatal(&e) {
                    let _ = errors.send(AudioEvent::MicFailed { turn });
                }
            },
            None,
        )
        .ok()
}

fn is_fatal(e: &cpal::Error) -> bool {
    use cpal::ErrorKind::{DeviceChanged, RealtimeDenied, Xrun};
    !matches!(e.kind(), DeviceChanged | Xrun | RealtimeDenied)
}

/// Audio at the voice's own rate. The player converts it, because only the player's thread knows the
/// device's rate, and the engine must never wait for a device.
#[derive(Default)]
struct Queue {
    samples: VecDeque<f32>,
    ended: bool,
}

struct Playing {
    turn: u32,
    queue: Arc<Mutex<Queue>>,
    _stream: Running,
}

pub struct SystemSpeaker {
    gate: Arc<OutputGate>,
    playing: Option<Playing>,
}

impl SystemSpeaker {
    pub fn new(gate: Arc<OutputGate>) -> Self {
        Self { gate, playing: None }
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Speaker for SystemSpeaker {
    fn begin(&mut self, turn: u32, rate: u32, device: Option<&str>, sink: AudioSink) {
        let queue = Arc::new(Mutex::new(Queue::default()));
        let (gate, q) = (self.gate.clone(), queue.clone());
        let device = device.map(str::to_owned);
        let failed = sink.clone();
        let stream = Running::start(
            move || {
                let device = pick(device.as_deref(), false)?;
                let config: cpal::StreamConfig = device.default_output_config().ok()?.into();
                let mut player = Player::new(turn, gate, q, sink, rate, config.sample_rate);
                let errors = player.sink.clone();
                let channels = usize::from(config.channels).max(1);
                // CoreAudio, WASAPI and PipeWire all accept f32.
                let stream = device
                    .build_output_stream(
                        config,
                        move |data: &mut [f32], info: &cpal::OutputCallbackInfo| {
                            let t = info.timestamp();
                            let delay = t.playback.duration_since(t.callback);
                            player.render(data, channels, delay);
                        },
                        move |e| {
                            if is_fatal(&e) {
                                let _ = errors.send(AudioEvent::SpeakerFailed { turn });
                            }
                        },
                        None,
                    )
                    .ok()?;
                stream.play().ok()?;
                Some(stream)
            },
            move || {
                let _ = failed.send(AudioEvent::SpeakerFailed { turn });
            },
        );
        self.playing = Some(Playing { turn, queue, _stream: stream });
    }

    fn push(&mut self, turn: u32, pcm: &[i16]) {
        let Some(p) = self.playing.as_ref().filter(|p| p.turn == turn) else { return };
        lock(&p.queue).samples.extend(pcm.iter().map(|s| f32::from_sample(*s)));
    }

    fn end(&mut self, turn: u32) {
        if let Some(p) = self.playing.as_ref().filter(|p| p.turn == turn) {
            lock(&p.queue).ended = true;
        }
    }

    fn close(&mut self) {
        self.playing = None;
    }
}

/// Runs inside the audio callback.
struct Player {
    turn: u32,
    gate: Arc<OutputGate>,
    queue: Arc<Mutex<Queue>>,
    sink: AudioSink,
    resampler: Resampler,
    /// Converted samples waiting for the device.
    ready: VecDeque<f32>,
    converted: Vec<f32>,
    started: bool,
    done: bool,
    level: Vec<f32>,
    level_every: usize,
}

impl Player {
    fn new(
        turn: u32,
        gate: Arc<OutputGate>,
        queue: Arc<Mutex<Queue>>,
        sink: AudioSink,
        voice_rate: u32,
        device_rate: u32,
    ) -> Self {
        Self {
            turn,
            gate,
            queue,
            sink,
            resampler: Resampler::new(voice_rate, device_rate),
            ready: VecDeque::new(),
            converted: Vec::new(),
            started: false,
            done: false,
            level: Vec::new(),
            level_every: device_rate as usize / 60,
        }
    }

    fn send(&self, event: AudioEvent) {
        let _ = self.sink.send(event);
    }

    fn render(&mut self, data: &mut [f32], channels: usize, delay: Duration) {
        data.fill(0.0);
        if self.done {
            return;
        }
        let audible_at = Instant::now() + delay;
        if !self.gate.is_open(self.turn) {
            self.done = true;
            self.send(AudioEvent::Quiet { turn: self.turn, at: audible_at });
            return;
        }
        let finished = {
            // Never wait in an audio callback; a missed lock costs one silent buffer.
            let Ok(mut queue) = self.queue.try_lock() else { return };
            while self.ready.len() < data.len() / channels {
                let Some(sample) = queue.samples.pop_front() else { break };
                self.converted.clear();
                self.resampler.push(&[sample], &mut self.converted);
                self.ready.extend(&self.converted);
            }
            queue.ended && queue.samples.is_empty()
        };
        for frame in data.chunks_exact_mut(channels) {
            let Some(s) = self.ready.pop_front() else { break };
            frame.fill(s);
            self.level.push(s);
        }
        let finished = finished && self.ready.is_empty();
        if !self.started && !self.level.is_empty() {
            self.started = true;
            self.send(AudioEvent::PlaybackStarted { turn: self.turn, at: audible_at });
        }
        if self.level.len() >= self.level_every || (finished && !self.level.is_empty()) {
            let value = rms(&self.level);
            self.level.clear();
            self.send(AudioEvent::Level { source: LevelSource::Agent, value });
        }
        if finished {
            self.done = true;
            self.send(AudioEvent::PlaybackFinished { turn: self.turn });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(
        gate: &Arc<OutputGate>,
    ) -> (Player, tokio::sync::mpsc::UnboundedReceiver<AudioEvent>) {
        let (sink, events) = tokio::sync::mpsc::unbounded_channel();
        let queue = Arc::new(Mutex::new(Queue { samples: vec![0.5; 4800].into(), ended: true }));
        (Player::new(1, gate.clone(), queue, sink, 48_000, 48_000), events)
    }

    #[test]
    fn closing_the_gate_silences_the_very_next_buffer() {
        let gate = Arc::new(OutputGate::default());
        gate.open(1);
        let (mut p, mut events) = player(&gate);
        let mut buffer = [0.0; 1024];
        p.render(&mut buffer, 2, Duration::ZERO);
        // The first stereo frame ramps up from silence.
        assert!(buffer[2..].iter().all(|s| *s == 0.5));
        gate.close();
        p.render(&mut buffer, 2, Duration::ZERO);
        assert!(buffer.iter().all(|s| *s == 0.0));
        gate.open(1);
        p.render(&mut buffer, 2, Duration::ZERO);
        assert!(buffer.iter().all(|s| *s == 0.0), "a cut line must not resume");
        let seen: Vec<_> = std::iter::from_fn(|| events.try_recv().ok()).collect();
        assert_eq!(seen.iter().filter(|e| matches!(e, AudioEvent::Quiet { .. })).count(), 1);
    }

    #[test]
    fn a_line_plays_out_and_reports_once() {
        let gate = Arc::new(OutputGate::default());
        gate.open(1);
        let (mut p, mut events) = player(&gate);
        let mut buffer = [0.0; 1024];
        (0..20).for_each(|_| p.render(&mut buffer, 2, Duration::ZERO));
        let seen: Vec<_> = std::iter::from_fn(|| events.try_recv().ok()).collect();
        let count = |f: fn(&AudioEvent) -> bool| seen.iter().filter(|e| f(e)).count();
        assert_eq!(count(|e| matches!(e, AudioEvent::PlaybackStarted { .. })), 1);
        assert_eq!(count(|e| matches!(e, AudioEvent::PlaybackFinished { .. })), 1);
    }
}
