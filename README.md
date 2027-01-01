# BOLO (working name)

A voice-first desktop agent for macOS. Hold a key, say "Open Finder", "Finder kholo" or "फाइंडर खोलो", and it opens the app, checks that it opened, and tells you.

**Status: milestone 1, for development only.** It can open installed apps and write down what you dictate, and nothing else. It cannot see the screen. Speech runs on the Mac. The name is not cleared for public use.

## Run it

Needs macOS 14 or later on Apple silicon, Xcode command line tools, Rust, `uv` and `pnpm`.

```sh
scripts/setup.sh                                  # dependencies and the 190 MB speech model
cd ui && pnpm app build --debug --bundles app     # builds target/debug/bundle/macos/BOLO.app
open ../target/debug/bundle/macos/BOLO.app
```

macOS asks for the microphone the first time you talk. The build is signed ad hoc, so it may ask again after each rebuild.

| Key | Does |
|---|---|
| Control Option Space, held | Talk |
| Control Option Esc | Stop everything. Also in the menu bar |
| Control Option M | Switch between Agent and Dictation |

In Dictation mode your words become text that you can edit and copy. They are never read as commands. It does not type into other apps yet.

To turn all actions off, create an empty file named `actions-disabled` in `~/Library/Application Support/dev.local.voiceagent/`.

The app uses the gateway inside this source folder, so it does not run on another Mac yet.

## Check it

| Command | Covers |
|---|---|
| `scripts/check.sh` | Formatting, lint, types, and unit, engine, gateway and browser tests |
| `scripts/slice-e2e.sh` | The real path on synthetic speech. Opens Finder |
| `scripts/stop-latency.sh` | 100 stops on the real output device. Run it alone |
| `scripts/voice-bench.sh` | Speech providers on recorded clips. Read [its guide](evals/voice/README.md) first |
| `cd ui && pnpm dev` | The Design Playground at localhost:1420, all simulated |

After an intended visual change, run `cd ui && pnpm shots --update-snapshots=all` and look at the pictures in `ui/tests/shots` before keeping them.

## Find your way

`policy` decides what is allowed. `core` runs a turn. `platform` talks to macOS. `gateway` turns speech into text and back. `ui` shows it. Start with [the architecture](docs/SYSTEM_ARCHITECTURE.md), then [the roadmap](docs/ROADMAP.md).
