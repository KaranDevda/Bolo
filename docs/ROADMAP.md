# Roadmap

Planning baseline from the SOP: about 18 weeks at 40 focused hours to a macOS MVP. Re-estimate at each gate from real throughput. If a gate fails, extend or cut; do not start the next milestone.

| Milestone | SOP weeks | Delivers | Gate |
|---|---|---|---|
| **M0 Foundations** | 1 | Audit, documents, design system, repository | This document set |
| **M1 Voice to action** | 1–3 | Hotkey, mic, partials, open an app, verify, speak, stop | Ten real spoken commands; stop 100/100; timings recorded |
| **M2 Prove the risks** | 2–3 | 100 pilot clips, provider benchmark, read and press a button through accessibility in five apps | Providers chosen in writing; Hinglish at least 85% on pilot clips |
| **M3 Voice core** | 4–9 | Echo cancellation, VAD, turn detection, voice barge-in, hands-free stop words, provider fallback | 800 ms median reply; 200 ms quiet; 10 minutes on speakers without self-triggering |
| **M4 See and act safely** | 10–12 | Window capture, redaction, core and executor processes, approval card, agent loop, onboarding, Files adapter | Policy suite, hostile set, F1–F10 |
| **M5 MVP** | 13–18 | Terminal, Chrome, VS Code, WhatsApp draft-only, memory, remaining screens | 60 tasks, three runs each, 85% |
| **Alpha** | 19–24 | Hosted gateway if needed, sign-in, remote kill switch, updater, crash reports | Signed and notarised |
| **Windows, then Linux** | Later | Platform crates on real hardware; Ubuntu GNOME before KDE | Full suite on real machines |

## Where M1 stands, 1 Jan 2027

Built, with every automated check passing. **The gate is open until a person has spoken to it.**

| Criterion | Evidence |
|---|---|
| 1 Hotkey, Listening, waveform | Built. Needs a person with a microphone |
| 2 Partial text | Seen on synthetic speech |
| 3 Three phrasings open Finder | English and Hindi audio opened it. A spoken Latin-script "Finder kholo" is covered by parser tests only |
| 4 Success only after checking | Engine tests and the real run |
| 5 Talking or stop silences and cancels | Engine tests; 100 of 100 on the real output device. Needs the physical key |
| 6 Unclear app leads to a question | Engine tests |
| 7 Specific messages | Engine tests for gateway, microphone and silence. Needs a real denied permission |
| 8 Timings without content | Engine test |

Left to do: ten real spoken commands, 100 presses of the stop hotkey, and a look at the real windows, including over a full-screen app.

## The 2027 redesign

Built ahead of the M1 gate at the founder's request. It changes no milestone order.

| Part | State |
|---|---|
| Design system, companion at the menu bar, Home, Apps, History, Voice Studio, Personal, Settings | Built |
| Dictation, typed requests, muted replies, apps the user turns off | Built, with engine and policy tests. Dictation quality is untested on real speech |
| Typing dictated text into the app in front | Not built. Needs the Accessibility permission and the M4 process split |
| Message, event, file, research and code cards | Components exist, simulated in the Playground only. They go live with their adapters in M5 |
| Pause, context from the screen, rewriting, interrupting by voice | Not built. M3 and M4 |
| Marketing site | None in this repository |

## M1 acceptance criteria

1. Holding the hotkey in any app shows Listening and a waveform drawn from the real microphone.
2. Partial text appears while speaking.
3. "Open Finder", "Finder kholo" and "फाइंडर खोलो" each open Finder when transcribed correctly.
4. Success is announced only after Finder is confirmed running and in front.
5. Talking again or pressing stop silences speech; stop also cancels pending work.
6. An unknown or unclear app leads to a question, not an action.
7. Losing the gateway, microphone or permission shows a specific message.
8. Each turn's stage timings are saved without content.

## M2 first tasks

| Task | State |
|---|---|
| Consent form and recording script | Drafted in [`evals/voice`](../evals/voice/README.md). The form needs legal review and a second Hindi reader |
| Benchmark runner, same files for every adapter | Built. Run on synthetic speech only. The recorder has not been tried with a microphone |
| 100 pilot clips | Needs at least five people |
| Provider accounts with monthly caps | Needs the founder. Adapters follow |
| Accessibility read-and-press prototype | Not started |

These are preparations. The M1 gate still comes first.
