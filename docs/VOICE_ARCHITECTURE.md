# Voice architecture

## Pipeline

```mermaid
flowchart LR
  M[Mic] --> EC[Echo cancellation: M3] --> VAD[VAD: M3] --> TD[Turn end: hotkey in M1, model in M3]
  TD --> STT[Streaming STT] --> I[Intent, later LLM] --> CC[Clause chunking: M3] --> TTS --> GATE[Output gate] --> SPK[Speaker]
  STOP[Stop, or talk again] -.-> GATE
```

## Gateway protocol

Loopback WebSocket at `/v1/session`. Text frames are JSON; binary frames are audio. Every message has a `turn`.

| Direction | Message | Meaning |
|---|---|---|
| Core to gateway | `stt.start`, binary PCM16 mono 16 kHz, `stt.end`, `stt.cancel` | One utterance |
| Core to gateway | `stt.start {mode: "dictation", lang}` | The same, for text to keep. `lang` is `en` or `hi` |
| Core to gateway | `tts.start {text, lang}`, `tts.cancel` | One spoken line |
| Gateway to core | `ready {stt, tts}` | Real provider and model names, for display |
| Gateway to core | `stt.partial`, `stt.final {alternatives, speech}` | Text; finals may carry several readings |
| Gateway to core | `tts.begin {sample_rate}`, binary (turn, PCM16), `tts.end` | Audio |
| Gateway to core | `error {code, message}` | Classified failure |

The gateway binds to 127.0.0.1 on a random port and requires a token generated at each launch.

Adapter interface, the same for every provider: `start`, `stream`, `cancel`, `usage`, plus `dictate` for speech adapters and an error class of `auth`, `quota`, `timeout`, `network`, `unsupported` or `internal`.

## Language handling

- A final is decoded as English and as Hindi. The grammar takes the reading that forms a command; an exact app match beats a fuzzy one.
- A fuzzy app match is a question ("Did you mean Finder?"), never an action.
- The reply follows the user's language. App names stay in Latin script on screen.

## Dictation

One language is decoded, chosen by the user, without the sample commands that steer command recognition. The core then removes "um" and "uh", fixes spacing and capitalises the first letter. It does not rewrite anything: that needs a language model. One dictation is at most 30 seconds.

The result is shown with a Copy button. It is not typed into the app in front, because that needs the Accessibility permission, and [ADR-0002](adr/0002-processes.md) requires the executor to leave the app process first.

## Timings recorded for each turn

`talk_down`, `mic_first_frame`, `first_partial`, `talk_up`, `final_text`, `intent`, `action_start`, `verified`, `tts_request`, `tts_first_audio`, `playback_start`, plus `interrupt` and `quiet` when they happen. Stored locally without any words. Reports give median and p95 by stage.

## Provider shortlist (checked 1 Jan 2027)

Prices are list prices from vendor pages and will change. Latency figures are **vendor claims**.

| Job | Candidate | Hindi and mixed speech | Price | Data default | Vendor latency claim |
|---|---|---|---|---|---|
| STT | [Sarvam `saaras:v4`](https://docs.sarvam.ai/api/getting-started/models.md) | Yes, with a code-mix mode | [₹0.49/min](https://docs.sarvam.ai/api-reference-docs/getting-started/pricing) | **Its documents conflict** | [under 150 ms first token](https://www.sarvam.ai/blogs/introducing-saaras-v4) |
| STT | [Deepgram `flux-general-multi`](https://developers.deepgram.com/docs/flux/language-prompting) | Yes, switches mid-sentence | about $0.0078/min, from search excerpts only | [**Kept for model improvement** unless each request opts out](https://developers.deepgram.com/trust-security/your-data) | [about 260 ms end of turn](https://developers.deepgram.com/docs/flux/quickstart) |
| STT | [Soniox `stt-rt-v6`](https://docs.soniox.com/stt/models) | Yes, switches mid-sentence | [$0.12/hour](https://soniox.com/pricing) | [Not stored, not used for training](https://docs.soniox.com/security-and-privacy) | None found in docs |
| TTS | [ElevenLabs `eleven_flash_v2_5`](https://elevenlabs.io/docs/overview/models) | Hindi; mixed not documented | [$0.04/1K characters](https://elevenlabs.io/pricing/api) | [Retained; zero retention is for select enterprise](https://elevenlabs.io/docs/eleven-api/resources/zero-retention-mode) | about 100 ms, excluding network |
| TTS | [Cartesia `sonic-3.6`](https://docs.cartesia.ai/build-with-cartesia/tts-models/latest) | [Devanagari, Latin or mixed](https://cartesia.ai/blog/sonic-3.6/) | about $0.037/1K, derived | [**May train on content** unless opted out](https://www.cartesia.ai/legal/privacy) | under 90 ms |
| TTS | [Sarvam `bulbul:v4-flash`](https://docs.sarvam.ai/api/api-guides-tutorials/text-to-speech/overview.md) | Yes, mixed voices | ₹2.00/1K | As above | under 250 ms first audio |

**First to benchmark:** Soniox, because it has the cleanest data terms, then Sarvam, then Deepgram with the opt-out on every request. No vendor publishes a Hinglish error rate, so our own clips decide.

Local candidates: whisper.cpp (in use); [Nemotron 3.5 ASR Streaming 0.6B](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b), a true streaming model with good published Hindi scores but only community Mac ports; Kokoro for speech, whose four Hindi voices its own authors [grade C](https://huggingface.co/hexgrad/Kokoro-82M/blob/main/VOICES.md).

Turn detection: [Smart Turn v3.2](https://huggingface.co/pipecat-ai/smart-turn-v3/blob/main/benchmarks/smart-turn-v3.2-cpu.md) reports 8.6% false turn-ends in Hindi against 3.8% in English, so Hindi needs its own threshold.

Fast model candidates for M4: `claude-haiku-5-5` and `gpt-6-luna` (both $0.10 in, $0.50 out per million tokens), `gemini-3.5-flash-lite` ($0.30, $2.50). Planning: `claude-sonnet-5-6` ($2, $10). These are well below the prices assumed in the source SOP, so its hourly cost estimate needs redoing.
