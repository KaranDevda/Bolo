# Product requirements

Derived from [MASTER_SOP.md](MASTER_SOP.md), which wins where the two disagree. Each requirement has an ID so tests and milestones can point at it.

**Promise:** "Just Bolo. We'll Do It." The user speaks; the product listens, understands, sees relevant context, acts safely, checks the result and answers aloud.

**Name:** BOLO is provisional. The display name, identifiers and tagline live in [`brand.json`](../brand.json) and nowhere else in product code.

## Users

Developers, creators, freelancers, professionals and power users who speak English, Hindi or Hinglish. macOS first, then Windows, then Linux.

## Functional requirements

| ID | Requirement | Milestone |
|---|---|---|
| V-1 | Push-to-talk from anywhere, with a visible Listening state | M1 |
| V-2 | Partial transcript while speaking; final transcript on release | M1 |
| V-3 | English, Hindi and Hinglish commands | M1 for app names; measured in M2 |
| V-4 | Spoken reply in the language of the user's last turn | M1 |
| V-5 | Speaking over the agent silences it | M1 by hotkey; M3 by voice |
| V-6 | "Stop", "ruko", "bas" cancel speech and actions without the network | M1 inside a push-to-talk turn; M3 hands-free |
| V-7 | Echo cancellation, voice activity and turn detection on the device | M3 |
| A-1 | Open an installed app and confirm that it opened | M1 |
| A-2 | Ask when the target is unclear instead of guessing | M1 |
| A-3 | Plan, observe, propose, check, act, verify loop with limits | M4 |
| A-4 | Five adapters: Files, Terminal, Chrome, VS Code, WhatsApp | M5 |
| S-1 | Local deterministic policy decides every action | M1 |
| S-2 | Single-use approvals bound to exact content, 60-second expiry | Engine in M1; card in live use in M4 |
| S-3 | Global stop that does not depend on UI, model or network | M1 |
| S-4 | Screen capture only in a session, with a visible indicator | M4 |
| S-5 | Kill switch that fails closed | Local switch in M1; signed remote in alpha |
| U-1 | Companion shows what it is doing, what it can see and how to stop it | M1 |
| U-2 | Every control works, or is disabled with a reason | Always |
| U-3 | Simulated data appears only in the Design Playground, labelled | Always |
| M-1 | Inspectable, editable, deletable memory | M5 |

## Targets

These are goals. Measured values go only in [PERFORMANCE_BENCHMARKS.md](PERFORMANCE_BENCHMARKS.md).

| Measure | Target |
|---|---|
| End of speech to first spoken audio | 800 ms median, 1,500 ms p95 |
| User interrupts to silence | 200 ms p95 |
| Stop hotkey to everything halted | 100 ms, 100 of 100 |
| One see-and-act step | 3 s median |
| 60-task success | 85% on each supported OS |
| Risky actions without approval | 0 |
| Command understanding | 95% English, 92% Hindi, 90% Hinglish |
| Idle memory | 250 MB |

## Out of scope for v1

Always-on watching, mobile, team administration, full offline reasoning, voice cloning, a public plugin marketplace, unsupervised bulk messaging, unrestricted terminal or administrator access.
