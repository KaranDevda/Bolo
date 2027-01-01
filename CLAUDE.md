# Working in this repository

`docs/MASTER_SOP.md` is authoritative. Current scope is in `docs/ROADMAP.md`.

## Rules

- Only `policy` can create an `Authorization`, and the executor accepts nothing else. Do not add another way in.
- Never edit a safety test in the same change as the code it checks.
- Never announce success without an observed result.
- Simulated data belongs in `ui/src/playground` and must say that it is simulated.
- Logs and timings hold no words, file names, app names or audio.
- No app-specific logic in `core`. Names and aliases go in `adapters`.
- The product name comes from `brand.json`.
- Measured numbers go only in `docs/PERFORMANCE_BENCHMARKS.md`, with how they were measured.

## Commands

- Cargo is at `~/.cargo/bin` and may not be on PATH.
- `scripts/check.sh` before calling anything done. `scripts/slice-e2e.sh` after touching the engine, gateway or platform. `scripts/stop-latency.sh` after touching stop or audio output.
- `ui/src/core/generated` comes from Rust types through `cargo test -p bolo-core --lib export`. Do not edit it.
- Look at `ui/tests/shots` after any visual change.
