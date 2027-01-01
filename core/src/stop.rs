//! Stop that does not wait for anyone. It touches only atomics, so the hotkey thread can call it
//! while the engine, the gateway or the interface is busy or stuck.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::SeqCst};

/// The audio callback plays a turn only while the gate is open for that turn.
#[derive(Debug, Default)]
pub struct OutputGate(AtomicU32);

impl OutputGate {
    pub fn open(&self, turn: u32) {
        self.0.store(turn, SeqCst);
    }
    pub fn close(&self) {
        self.0.store(0, SeqCst);
    }
    pub fn is_open(&self, turn: u32) -> bool {
        turn != 0 && self.0.load(SeqCst) == turn
    }
}

#[derive(Debug, Default, Clone)]
pub struct StopController {
    epoch: Arc<AtomicU64>,
    pub gate: Arc<OutputGate>,
}

/// Proof of which epoch some work began in. Work from an old epoch must not act.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Epoch(u64);

impl StopController {
    /// Makes all earlier work stale and silences output. Used by stop and by each new turn.
    pub fn halt(&self) -> Epoch {
        let epoch = self.epoch.fetch_add(1, SeqCst) + 1;
        self.gate.close();
        Epoch(epoch)
    }

    /// Lets `turn` be heard, unless `epoch` has been stopped. A stop that lands at the same moment
    /// wins: it raises the epoch before it closes the gate, and the epoch is checked after opening.
    pub fn open_gate(&self, epoch: Epoch, turn: u32) -> bool {
        self.gate.open(turn);
        let current = self.is_current(epoch);
        if !current {
            self.gate.close();
        }
        current
    }

    pub fn is_current(&self, epoch: Epoch) -> bool {
        self.epoch.load(SeqCst) == epoch.0
    }
}
