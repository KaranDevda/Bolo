# Voice benchmark

Every speech provider hears the same clips, and the agent's own command grammar decides whether it understood. The score is the SOP's measure: the right action on the right app.

## Record

The pilot is 100 lines in five parts of 20, each with 6 English, 6 Hindi and 8 Hinglish. Use at least five speakers, one part each. Repeat parts with more speakers if you can.

1. Keep the clips out of backups, once: `mkdir -p evals/voice/clips && tmutil addexclusion evals/voice/clips`
2. Go through [the consent form](CONSENT.md) with the speaker and sign it. Keep it somewhere else. The speaker gets a code, such as `s01`, and no name goes in this folder.
3. Create `evals/voice/clips/s01/consent.toml` with the form's dates and choice:

   ```toml
   signed = 2027-01-05
   delete_by = 2027-07-01
   cloud = false # true only if they ticked the second box
   ```

4. `scripts/voice-bench.sh record s01 1`. macOS asks to let your terminal use the microphone. Ask speakers to talk as they normally would, not to read carefully.

Run the same command to carry on after a break. Git ignores the clips folder.

If a speaker withdraws, delete their folder.

## Score

| Command | Does |
|---|---|
| `scripts/voice-bench.sh run` | Scores the local model. Add provider names to compare several |
| `scripts/voice-bench.sh run --show` | Also shows each miss with what was heard. Do not paste that anywhere |
| `scripts/voice-bench.sh synthetic` | Tries the runner on the Mac's own voices. Proves nothing about quality |

Copy real results to [PERFORMANCE_BENCHMARKS.md](../../docs/PERFORMANCE_BENCHMARKS.md). Compare two results only if their clip set codes match.

The runner leaves out speakers with no consent file, an unclear one, or a passed deletion date. Cloud providers only get speakers with `cloud = true`.

## Read the result

- **Opened wrong app** matters most. One is worse than several misses.
- **Asked first** means it asked "Did you mean Finder?" about the right app. It is not counted as understood.
- **Likely range** shows how much a score could move by chance. With 40 Hinglish clips, 85% means roughly 71% to 93%, so a narrow pass on the pilot is weak evidence.
- It covers short commands only: opening apps, stop, yes and no. It says nothing about long sentences or file names.
- The local model is given sample commands as a hint. Give other providers their equivalent, or note the difference.

## Add a provider

Implement `SpeechToText` from [providers.py](../../gateway/src/bolo_gateway/providers.py) and add it to `PROVIDERS` in [bench.py](bench.py). Set `local=False` for anything that sends audio away: the consent check depends on it.
