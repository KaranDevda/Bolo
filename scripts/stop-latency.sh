#!/bin/sh
# Release gate: 100 of 100 stops silent within 100 ms on the real output device. Plays silence.
# Run it alone. It covers the stop call to silence, not the key press that triggers the call.
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
cargo run -q -p bolo-core --example stop_latency
