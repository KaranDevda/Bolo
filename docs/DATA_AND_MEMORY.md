# Data and memory

| Class | Holds | Kept | Status |
|---|---|---|---|
| Session | Transcript, current goal, observations | Until the session ends; never on disk | M1, in memory only |
| Latency log | Stage timings, state names, error codes, provider names | Local file, no content | M1 |
| Task log | Actions, approvals, results, timing | 30 days, encrypted | M4 |
| Long-term | Approved preferences, folders, terms, task summaries | Until the user edits or deletes | M5 |
| Settings | Theme, motion, mode, languages, devices, muted replies, apps turned off | Until changed | M1 |

Never stored: passwords, one-time codes, message bodies, raw audio, screenshots, anything from a blocked app.

Encrypted storage will use SQLite with SQLCipher and a key held in the OS keychain. Until that exists nothing sensitive is written, rather than written in the clear.

On crash recovery the agent re-observes and never repeats a step that may have sent, paid, submitted, deleted or shared something.
