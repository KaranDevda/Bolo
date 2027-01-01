# Changelog

## Unreleased: milestone 1, voice to action

### Added
- Session engine, executor and verification. Stop and kill switch act before the engine is involved.
- Desktop app: floating companion, Home, Voice, Settings, global hotkeys, menu bar stop.
- Design Playground with all nine companion states, in development builds only.
- Setup, check, end-to-end and stop-latency scripts.
- Voice benchmark: consent form, 100-line recording script, recorder and runner.

### Fixed
- Everyday phrasings such as "Mujhe Finder kholna hai", "Bhai Chrome kholo" and "क्या आप सफारी खोल सकते हैं" were not understood.
- A failed output device could hold up the engine for two seconds for each piece of audio.
