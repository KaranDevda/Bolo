# Performance benchmarks

Only measured values, each with its method. Targets are in [PRODUCT_REQUIREMENTS.md](PRODUCT_REQUIREMENTS.md).

## 1 Jan 2027, milestone 1

Apple M4, macOS 15.6.1, debug build, whisper.cpp `small-q5_1`, macOS system voices.

### Stop

`scripts/stop-latency.sh`: 100 stops on the built-in output, from the stop call to the estimated moment of silence.

| Silent within 100 ms | Median | p95 | Worst |
|---|---|---|---|
| **100 of 100** | 18.1 ms | 23.4 ms | 23.6 ms |

Not covered: the time from a physical key press to the stop call, Bluetooth output, and a Mac under load. **The release gate is therefore not yet met.**

### One turn

`scripts/slice-e2e.sh`, second run. **Synthetic speech and very few turns**, so read these as a rough guide.

| Stage | Median | p95 | Turns | Goal |
|---|---|---|---|---|
| Key down to first partial | 640 ms | 858 ms | 4 | |
| Key up to final text | 403 ms | 522 ms | 5 | |
| Action to verified | 76 ms | 90 ms | 2 | |
| Reply text to first audio | 357 ms | 421 ms | 4 | |
| **Key up to voice heard** | **1,001 ms** | 1,164 ms | 4 | 800 ms median: **missed**; 1,500 ms p95: met |

Finder was already running. Opening a closed app takes longer. An earlier run gave 883 ms for the last row.

The two largest parts are decoding each utterance twice, once per language, and a system voice that only hands over audio when the whole line is ready. Streaming providers (M2) address both.

### Recognition

Not measured. Synthetic speech cannot show it. One observation: the Hindi voice saying "फाइंडर खोल दो ना" was heard as "खाएंडर खोल दो। ना". The agent answered that it could not find that app, and opened nothing.

A second, from `scripts/voice-bench.sh synthetic`: with Figma not installed, the Hindi voice saying "फिग्मा खोलो" was heard as "Finder kholo" in the English reading, which **would have opened the wrong app**.

### Memory

Shortly after launch: app process 89 MB, speech gateway 425 MB resident, not counting WebKit's own processes. **The 250 MB idle target is missed**, mostly because the speech model is held in memory.

### Not measured yet

Real microphone turns, interruption on a real conversation, idle CPU over a long period, waveform delay.
