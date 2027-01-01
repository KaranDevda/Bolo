#!/bin/sh
# Prepares a Mac for development. Safe to run again: it skips what is already there.
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
for tool in cargo uv pnpm curl; do
  command -v "$tool" >/dev/null || { echo "Install $tool first."; exit 1; }
done
xcode-select -p >/dev/null || { echo "Run: xcode-select --install"; exit 1; }

model=models/ggml-small-q5_1.bin
sum=ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb
if [ ! -f "$model" ]; then
  mkdir -p models
  curl -fL --retry 3 -o "$model.part" \
    https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin
  echo "$sum  $model.part" | shasum -a 256 -c - || { echo "The download is damaged or has changed."; exit 1; }
  mv "$model.part" "$model"
else
  echo "$sum  $model" | shasum -a 256 -c -
fi
(cd gateway && uv sync --frozen)
(cd ui && pnpm install --frozen-lockfile && pnpm exec playwright install chromium-headless-shell)
echo "Ready. Build the app with: cd ui && pnpm app build --debug --bundles app"
