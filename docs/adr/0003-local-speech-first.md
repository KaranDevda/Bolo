# ADR-0003: Local speech for M1

**Context:** no provider account exists yet, cloud defaults on training and retention need decisions, and the vertical slice must use a real microphone and real transcription.

**Decision:** whisper.cpp `small` (quantised, Metal) for speech-to-text and the macOS system voice for speech, both behind the adapter interface that cloud providers will implement.

**Trial, 1 Jan 2027, M4, synthetic voices, 11 short phrases:**

- `large-v3-turbo` took roughly 1 to 2 s per reading, too slow for partials. `small` took roughly 0.25 to 1.3 s. Both ran at once, so treat these as rough.
- Automatic language detection mislabelled most short Hindi phrases, so every final is decoded twice, as English and as Hindi, and the command grammar picks.
- Shrinking the audio window without a token cap made the decoder repeat itself endlessly. A cap is mandatory.
- Short Hindi app names were often misheard ("Finder" as "Kinder"). Expect this to be the weak point.
- Apple's own recogniser offers on-device Indian English here but **not** on-device Hindi, so it was not chosen.

**Consequence:** this is a development baseline, not the product's Hindi quality. The system voice is for development only; its licence for commercial use has not been checked.
