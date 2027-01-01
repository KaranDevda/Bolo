#!/bin/sh
# The whole path on synthetic speech: audio file, gateway, intent, policy, macOS, check, reply.
# Opens Finder. This proves the plumbing. It is not evidence of recognition quality.
# Stop latency has its own script, because a busy speech model would distort it.
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
clips=$(mktemp -d)
trap 'rm -rf "$clips"' EXIT
clip() { printf '%s' "$3" | say -v "$2" -o "$clips/$1.wav" --data-format=LEI16@16000 -f -; }
clip english Rishi "Open Finder." &
clip hindi Lekha "फाइंडर खोलो।" &
clip unknown Rishi "Open Photoshop." &
clip negated Rishi "Don't open Finder." &
clip stop Lekha "रुको।" &
wait
# Hindi and Hinglish sound the same, so either spelling of that reply is right.
cargo run -q -p bolo-core --example slice -- \
  "$clips/english.wav=Finder is open." \
  "$clips/hindi.wav=Finder खुल गया।|Finder khul gaya." \
  "$clips/unknown.wav=I can't find an app called photoshop." \
  "$clips/negated.wav=Okay, I won't open it." \
  "$clips/stop.wav="
