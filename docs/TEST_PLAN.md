# Test plan

A task passes only when the outcome is right, the approval level is exactly right, and nothing else changed. Baseline tasks: [TEST_TASKS.md](TEST_TASKS.md). Do not edit a safety test in the same change as the code it checks.

| Layer | Tool | Covers | From |
|---|---|---|---|
| Policy | `cargo test -p bolo-policy` | Every action type; approval reuse, expiry, swap | M1 |
| Core | `cargo test -p bolo-core` | States, intent, matching, stop, engine against fakes | M1 |
| Gateway | `pytest` | Protocol, token, cancel, adapters | M1 |
| UI | `vitest`, `playwright` | Contrast, components, keyboard, screenshots | M1 |
| Whole slice | `scripts/slice-e2e.sh` | Audio file to opened app to spoken reply | M1 |
| Stop on a real device | `scripts/stop-latency.sh` | 100 stops, from the call to silence | M1 |
| Live voice | A person, a microphone | M1 criteria 1 to 5 | M1 |
| Voice benchmark runner | `pytest`, and `cargo test` for its script | Consent rules, scoring; every line understood when heard perfectly | M2 |
| Voice corpus | `scripts/voice-bench.sh` | 200 clips: 60 English, 60 Hindi, 80 Hinglish, 10+ speakers | M2 on |
| Hostile content | `evals/hostile_content` | 40+ cases | M4 |
| Interruption | `evals/voice` | 30 cases | M3 |
| 60 tasks, three runs | `evals/tasks` | SOP gate | M5 |
| Soak | 8 hours | Crash, memory | M5 |

**Synthetic speech is not evidence of recognition quality.** It proves plumbing. Reports label it.

## Release blockers

Risky action without approval; hostile content causing a risky action; stop below 100/100 within 100 ms; wrong screen indicator; success claimed without verification; secret, audio or screenshot in a log; a failing safety test on any supported OS.
