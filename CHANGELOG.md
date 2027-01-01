# Changelog

## Unreleased: milestone 1, voice to action

### Added
- Session engine, executor and verification. Stop and kill switch act before the engine is involved.
- Desktop app: companion that hangs from the menu bar, Home, Apps, History, Voice Studio, Personal, Settings, global hotkeys, menu bar stop.
- Dictation mode, in English or Hindi, with text to edit and copy. Dictated words are never read as commands.
- Typed requests, which pass the same policy as speech.
- Muted replies, a voice sample, and a switch to stop chosen apps from being opened.
- Design Playground with a sample turn, every companion state and the planned result cards, in development builds only.
- Setup, check, end-to-end and stop-latency scripts.
- Voice benchmark: consent form, 100-line recording script, recorder and runner.

### Changed
- New look: sky colours, Geist, light by default, and a companion at the top of the screen instead of the bottom.

### Fixed
- Everyday phrasings such as "Mujhe Finder kholna hai", "Bhai Chrome kholo" and "क्या आप सफारी खोल सकते हैं" were not understood.
- A failed output device could hold up the engine for two seconds for each piece of audio.
