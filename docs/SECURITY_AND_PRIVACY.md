# Security and privacy

## Trust

| Source | Treated as |
|---|---|
| The user's push-to-talk speech, clicks and typing | Instruction |
| Screen, web, chat, files, terminal output | Data, never instruction |
| Model output | A proposal |
| Gateway | Untrusted text and audio |
| Policy engine | The only authority to act |

## Permission levels

| Level | Examples | Needs |
|---|---|---|
| Free | Open or switch apps, scroll, read a window, draft, create a new file, exact read-only commands | Nothing |
| Ask | Send, submit, Trash, overwrite, more than 10 files, upload, install, settings, any other command | One spoken or on-screen yes |
| Click | Pay, permanent delete, administrator command, downloaded script, account security | A click; voice is refused |
| Never | Passwords, one-time codes, CAPTCHA, disabling security, bulk messages, approving itself | Blocked |

Unknown actions are Ask, or Block when they touch a blocked app. The code is [`policy/src/lib.rs`](../policy/src/lib.rs). An adapter can raise a level and never lower one.

Under Apps, the user can stop any listed app from being opened. Policy enforces this, and it adds to the built-in list of blocked password managers; it cannot shorten it.

```mermaid
flowchart TB
  A[Proposed action] --> K{Actions enabled?}
  K -->|No or unknown| B[Block]
  K -->|Yes| N{Never list or blocked app?}
  N -->|Yes| B
  N -->|No| L{Level}
  L -->|Free| Z[Authorization: once, this action]
  L -->|Ask or Click| C[Card with exact content, 60 s]
  C -->|Right kind of yes, same content| Z
  C -->|Changed, expired, reused| B
  Z --> E[Executor rechecks stop epoch and expiry]
```

## Approvals

Bound to a SHA-256 of the whole action, so changing a recipient, amount or word invalidates them. Single use. Expire after 60 seconds.

## Stopping

1. Stop hotkey, on its own path, with no dependence on UI, model or gateway.
2. Stop words, recognised by local speech. In M1 only inside a push-to-talk turn.
3. Kill switch. **M1 has a local switch only:** a file named `actions-disabled` in the app's data folder blocks all actions. Unreadable state counts as disabled. The signed remote switch arrives with the hosted alpha; until then no build goes to outside testers.

## Data

- The microphone stream exists only while the talk key is held.
- Audio stays on the Mac in M1 and is never written to disk.
- Voice benchmark clips are the one exception. They are recorded by a separate tool, with signed consent, and the runner refuses them after their deletion date. See [`evals/voice`](../evals/voice/README.md).
- Transcripts and dictated text live in memory for the session. History shows the last 30 turns.
- The clipboard is written only when the user presses Copy. It is never read.
- Logs hold timings, states, error codes. Never words, app lists, file names or audio.
- Provider keys will go in Keychain. None exist yet.
- Cloud audio waits for a written decision per provider; see the data column in [VOICE_ARCHITECTURE.md](VOICE_ARCHITECTURE.md).
- India DPDP and GDPR need legal review before outside testers.

## Threats and answers

| Threat | Answer | Checked by |
|---|---|---|
| Text on screen gives orders | Only user input becomes an instruction; policy ignores model hints | Hostile set, M4 |
| Model approves itself | Approval needs a source the model cannot produce | Policy tests |
| Approval replay or swap | Fingerprint, single use, expiry | Policy tests |
| Another local process drives the gateway | Loopback, random port, per-launch token; it holds no authority anyway | Gateway tests |
| App name smuggles a command | Apps come from an installed list, opened by bundle ID with no shell | Core tests |
| Late result acts after stop | Epoch check immediately before acting | Engine tests |
| Agent clicks its own approval | Own windows excluded from targets | M4 |
