#!/bin/sh
# Records and scores the voice benchmark. Read evals/voice/README.md first.
#   record s01 1         one speaker's lines, after written consent
#   run [provider...]    scores every clip it is allowed to use
#   synthetic            tries the runner on the Mac's own voices, which proves nothing of quality
set -eu
cd "$(dirname "$0")/.."
exec gateway/.venv/bin/python evals/voice/bench.py "$@"
