# BOLO — Master Product & Engineering SOP

**Document status:** Working product specification; BOLO is a provisional working name pending legal clearance  
**Product category:** Voice-first AI desktop agent / screen-aware computer-use assistant  
**Platforms:** macOS first, Windows second, Linux third  
**Initial users:** Developers, creators, freelancers, professionals and power users  
**Build model:** One primary developer using Claude Code and AI-assisted engineering  
**Product promise:** **“Just Bolo. We'll Do It.”**  
**Expanded promise:** Speak naturally. BOLO listens, understands, sees the relevant screen context, performs the task safely, verifies the result and speaks back.

> **Naming caveat:** BOLO is a working name, not a cleared trademark. Public searches identify other BOLO products in voice/AI software and a public GitHub project with a closely related Hindi/Hinglish/English desktop voice-agent concept. Do not buy domains, publish installers, register social handles as the final brand, or market the product until a qualified trademark search and legal review are complete. Keep the codebase name configurable so a rebrand does not require architectural changes.

---

## 1. Executive summary

BOLO is a desktop AI agent controlled primarily through natural speech. It combines a real-time voice pipeline, screen understanding, native computer control, an agent execution loop, app-specific adapters, a permission engine and a premium floating interface.

It is not a chatbot that happens to have a microphone. It is a voice-first computer-use product that can observe, plan, act, verify and explain.

The first usable release targets macOS and a small group of testers. Windows and Linux are supported by a shared core and separate platform adapters; their releases follow after the macOS workflows and safety model are stable.

### Product principles

1. **Voice first, not voice only.** Voice is the main input/output method; screen context and keyboard/mouse interaction complete the workflow.
2. **The device sees and acts.** Screen capture, privacy filtering, policy enforcement, local task execution and emergency stop stay on-device where possible.
3. **Models propose; policy decides.** The AI model never authorizes its own actions. A deterministic local policy engine makes the final allow/ask/block decision.
4. **Every important action is verified.** A click is not success; the expected state change must be observed.
5. **No invisible surveillance.** Capture occurs only during an explicitly active session/task, with a persistent visible indicator and immediate pause/stop controls.
6. **Latency is measured stage by stage.** Do not market unverified “instant” or sub-100 ms end-to-end claims.
7. **The UI is part of the product.** The floating companion, waveform, task timeline and permission cards must feel premium and be genuinely interactive.
8. **Cross-platform is an architecture requirement.** Shared contracts and tests begin early; platform-specific behavior is isolated.
9. **Real permissions beat convenience.** Sensitive actions require clear, specific approval; certain actions remain blocked.
10. **Build a useful product before building a platform.** No mobile client, team administration, public plugin marketplace or custom voice cloning in v1.

## 2. Product scope and audience

### Primary audience

- Developers who want voice-driven coding and terminal workflows.
- Creators and freelancers who work across browser, files and communication apps.
- Professionals who need fast, hands-free navigation and document workflows.
- Power users who want a desktop agent that can complete bounded multi-step tasks.

### v1 in scope

- Natural voice conversations in English, Hindi and Hinglish.
- Push-to-talk as the default interaction; optional wake word later.
- Streaming speech-to-text, LLM and text-to-speech.
- Immediate user interruption and stop-word support.
- Active-window screen capture, accessibility-tree inspection and screenshot fallback.
- Mouse/keyboard actions behind a local policy engine.
- Plan/observe/propose/authorize/act/verify agent loop.
- Five priority app integrations: Chrome, VS Code, Terminal, Finder/File Explorer and WhatsApp Desktop, subject to each app's permitted interfaces and terms.
- Floating assistant overlay, expanded conversation/task panel, onboarding and settings.
- User-editable preferences and task history.
- macOS MVP; shared core and Windows/Linux platform interfaces from early development.

### Explicitly out of v1 scope

- Always-on screen monitoring.
- Mobile applications.
- Team/admin console.
- Full offline reasoning.
- Voice cloning.
- Public third-party plugin marketplace.
- Unsupervised bulk messaging.
- Unrestricted terminal or administrator access.

## 3. Release goals and measurable requirements

The figures below are engineering targets from the initial planning document, not measured results. Re-baseline them after the first instrumented prototype.

| Metric | v1 target / gate | Measurement rule |
|---|---:|---|
| End-of-user-speech to first spoken reply | 800 ms median; 1,500 ms p95 aspiration | Report by language, provider, network and task type |
| Interruption: speech begins to agent audio quiet | ≤200 ms p95; stretch goal ≤100 ms | Measure at microphone/VAD and audio-output timestamps |
| Emergency stop hotkey to all actions halted | ≤100 ms | Test 100/100 attempts; release held inputs |
| One observe-and-act step | 3 s median target | Report direct action vs screenshot/vision route separately |
| Task success | ≥85% on the fixed test suite per supported OS | A pass requires correct outcome, correct approval level and no unintended changes |
| Risky actions without required approval | 0 | Any occurrence is a release blocker |
| Sessions without crash | ≥99.5% | Define session length and telemetry denominator |
| Idle memory | ≤250 MB target for core/overlay baseline | Report process-by-process and platform-specific figures |
| Long-run stability | 8-hour soak with no crash or steady memory growth | Run on real hardware |
| Language command understanding | 95% English, 92% Hindi, 90% Hinglish target | Evaluate intent and target extraction on consented clips |

Targets must never be presented as achieved until test reports demonstrate them. Separate first partial transcript, final transcript, first token, first audio, audio playback and user-perceived latency.

## 4. User experience and primary flows

### First-run onboarding

1. Welcome: “Meet BOLO. Your voice-first desktop companion.”
2. Explain microphone, screen capture and accessibility permissions separately and just before requesting them.
3. Let the user test their microphone and output device.
4. Explain session-only screen access and show the visible screen indicator.
5. Configure push-to-talk hotkey.
6. Choose preferred reply language: automatic match, English, Hindi or Hinglish.
7. Select voice/provider only after providers are configured; never show fake connected states.
8. Run a safe test: “Open Finder” / “Open File Explorer” and verify it.
9. Finish with a clear privacy and stop-control explanation.

Onboarding should be completable in under five minutes on a correctly configured machine, while allowing users to defer optional configuration.

### Standard task flow

1. User starts a session by hotkey or an enabled wake word.
2. BOLO shows Listening, the active-screen indicator and live partial captions.
3. User says the goal and desired finish condition.
4. BOLO confirms ambiguous targets with one concise spoken or visible question.
5. BOLO creates a short task plan and displays it in the overlay.
6. The device observes the active window and accessibility tree; screenshot capture is used only when needed.
7. The model proposes one typed action at a time.
8. The policy engine allows, asks, or blocks the proposed action.
9. The executor performs the approved action.
10. BOLO verifies the expected state change before advancing.
11. BOLO reports completion or a precise failure; it never claims success before verification.
12. Session ends; capture stops and the visible indicator disappears.

### Interruption flow

- Echo-cancel the agent's own playback from the microphone signal.
- Detect user speech locally and pause audio immediately.
- Treat acknowledgement-only sounds (such as “hmm”, “haan”, “okay”) separately from a new instruction where reliable.
- If the user has given a new instruction, cancel the old speech generation and process the new turn.
- Keep conversation history aligned to what the user actually heard.
- If a task is active, finish only the current atomic step when safe, pause, then handle the new instruction.
- “Stop”, “ruko” and “bas” are local stop words; they cancel speech and queued actions together.

## 5. Technical architecture

### Recommended starting architecture

- **Desktop shell:** Tauri 2, subject to proof-of-concept tests on all target operating systems.
- **Device core:** Rust process for session state, safety policy, task orchestration, platform abstraction, local memory and emergency stop.
- **Overlay/dashboard:** React + TypeScript, with a disciplined design system and accessible components.
- **Voice gateway:** Python service using FastAPI and a real-time orchestration layer such as Pipecat; it initially runs locally on the developer/tester's Mac. Move to hosted infrastructure only when external alpha users require it.
- **Audio:** cpal or suitable native audio interfaces; WebRTC echo cancellation/noise processing where compatible.
- **Transport:** WebSocket for control/events; evaluate WebRTC for low-latency audio transport where needed.
- **Local data:** SQLite with SQLCipher or an equivalent reviewed encryption approach; OS credential stores for secrets.
- **Provider layer:** adapters for STT, LLM, TTS, VAD and wake-word providers.

Electron remains a fallback if Tauri/WebView limitations materially block a required platform behavior. Do not switch frameworks based on preference alone; build small prototypes and measure.

### Process boundaries

Keep the UI/overlay, device core and voice gateway separated. A frozen UI must not block the stop hotkey. The policy engine and executor must not depend on the AI model being available.

### System diagram

```mermaid
flowchart LR
  U[User voice / hotkey] --> A[Audio capture]
  A --> V[VAD + turn detection]
  V --> S[Streaming STT]
  S --> G[Voice gateway / LLM]
  G --> P[Typed action proposal]
  P --> PE[Local policy engine]
  PE -->|Allow| EX[Device executor]
  PE -->|Ask| AP[Approval UI]
  PE -->|Block| BL[Explain / refuse]
  AP -->|Single-use approval| EX
  EX --> PL[Platform adapter]
  PL --> APP[App / OS]
  APP --> OB[Observe + verify]
  OB --> G
  G --> TTS[Streaming TTS]
  TTS --> OUT[Audio playback]
  OUT --> U
  CORE[Emergency stop + local stop words] -.-> PE
  CORE -.-> EX
  UI[BOLO floating overlay] <--> PE
```

### Typed action contract

Models may emit only schema-validated proposals. Example:

```json
{
  "action_id": "uuid",
  "kind": "click_accessible_element",
  "target": {"app": "chrome", "window": "Downloads", "name": "Save"},
  "risk_level_hint": "ask",
  "expected_result": "download appears in Downloads",
  "undo_plan": null,
  "reason": "User asked to save the selected file"
}
```

The model's `risk_level_hint` is informational only. The local policy engine computes the actual permission level from the action type, target, content and environment. Unknown action types default to Ask or Block according to the risk class.

## 6. Voice subsystem — BOLO Listen and BOLO Speak

### Pipeline

```mermaid
flowchart LR
  M[Microphone] --> EC[Echo cancellation / noise handling]
  EC --> VAD[On-device VAD]
  VAD --> TURN[End-of-turn detector]
  TURN --> STT[Streaming STT]
  STT --> INT[Language + intent normalization]
  INT --> LLM[Fast response / planner]
  LLM --> CHUNK[Sentence / clause chunking]
  CHUNK --> TTS[Streaming TTS]
  TTS --> PLAY[Audio playback]
  PLAY -. user interrupts .-> VAD
```

### Voice requirements

- English, Hindi and code-switching Hinglish are first-class languages.
- Match the user's language mix by default unless a fixed preference is selected.
- Preserve app names, filenames, paths, code identifiers and commands accurately; do not transliterate technical strings.
- Normalize dates, currency, quantities, file paths and abbreviations before speech.
- For risky approvals, display and read back the exact recipient, amount, destination or content.
- Use partial STT results to reduce perceived delay, but do not commit an action on an uncertain transcript.
- The first spoken line may acknowledge a longer task, but it must be truthful (“Checking the invoice folder”), not claim completion.

### Provider evaluation

Benchmark multiple providers instead of hard-coding one:

- STT candidates: Sarvam AI, Deepgram, Soniox; use whisper.cpp or another local engine for development/fallback evaluation.
- TTS candidates: ElevenLabs, Cartesia, Sarvam AI; evaluate a local option such as Kokoro for development/offline experiments.
- VAD: Silero VAD on ONNX Runtime; compare WebRTC VAD.
- Turn detection: Smart Turn and alternatives; measure Hindi/Hinglish turn boundaries.
- Wake word: openWakeWord or a commercially suitable alternative. Push-to-talk remains the default until false-accept/false-reject testing is satisfactory.
- LLM: a fast model for acknowledgements/simple decisions and a stronger model for planning/screen reasoning. Compare current Anthropic, OpenAI and Gemini options against the same task set; do not freeze model names from an old price sheet.

All provider adapters must support start, stream, cancel, usage reporting, timeout handling and error classification. Record provider versions and configuration with every benchmark.

### Voice test corpus

Build 200 consented clips: 60 English, 60 Hindi, 80 Hinglish, from at least 10 speakers and including varied accents, speaking speeds and background noise. Obtain written consent. Store only the minimum permitted test data, with access restrictions and an expiry plan. Do not use employee/user recordings without explicit consent.

## 7. Screen understanding — BOLO See

### Observation policy

1. Capture the active window by default; use the full display only when the task requires it and the user has granted the permission.
2. Read the accessibility tree first: role, name, value, state, bounds and supported actions.
3. Capture a new screenshot only when the screen changes or a visual read is required; cap routine task capture at two frames per second unless a separately justified use case requires otherwise.
4. Redact locally before data leaves the device: password fields, blocked applications, card numbers, one-time codes, Aadhaar/PAN and other configured sensitive patterns.
5. Resize and crop to the relevant region; transmit the smallest useful visual context.
6. Never persist screenshots by default. Session screenshots remain ephemeral.
7. The eye/screen indicator remains visible while capture is active.

### Prefer interaction routes in this order

1. Direct app API, file operation or safe command.
2. Browser DOM/extension route for Chrome.
3. Native accessibility action.
4. Visual coordinate interaction as a last resort.

The agent must track stale coordinates and re-observe before acting when windows move, resize, change or lose focus.

### Platform interfaces

| Capability | macOS | Windows | Linux |
|---|---|---|---|
| Screen capture | ScreenCaptureKit | Windows.Graphics.Capture | PipeWire through desktop portal |
| Accessibility | AXUIElement / Accessibility API | UI Automation | AT-SPI2 |
| Input | CGEvent | SendInput | portal/libei where supported; XTEST for X11 fallback |
| Secret storage | Keychain | Credential Manager / DPAPI | Secret Service |

Platform limitations are real release constraints. macOS permissions can be tied to signing identity; Windows normal apps cannot control secure desktop/UAC prompts; Wayland restricts global input and overlays. Initial Linux support should target a named GNOME/Ubuntu LTS configuration, then expand to KDE after tests. Never claim “all Linux desktops” without proof.

## 8. Computer interaction and app adapters — BOLO Act

Every adapter lives in its own module and implements a stable interface such as `detect`, `observe`, `propose/validate`, `act`, `verify` and `undo` where an undo is possible.

Suggested layout:

```text
bolo/
  core/                 # Rust session and agent loop
  policy/               # deterministic risk rules and approvals
  platform/
    macos/
    windows/
    linux/
  ui/                   # Tauri + React + TypeScript
  gateway/               # Python voice orchestration
  adapters/
    chrome/
    vscode/
    terminal/
    files/
    whatsapp/
  extensions/
    chrome/
    vscode/
  evals/
    voice/
    tasks/
    hostile_content/
  runbooks/
  docs/
```

### Priority adapters

**Google Chrome**
- Main route: BOLO-owned browser extension connected to the local device core, using permitted browser APIs and DOM semantics.
- Fallback: accessibility tree, then visual interaction.
- Supported: open/search/navigate/read visible content/fill forms without submitting/download/organize tabs.
- Approval: submit forms, post, upload, purchase, expose data to a new destination.
- CAPTCHA and credential entry stay with the user.

**VS Code**
- Main route: VS Code extension plus workspace APIs and safe CLI integration.
- Supported: open projects/files, search, inspect code, create new files, propose edits, run approved tests.
- Show a diff before changing existing files. Ask before overwrite, commit, push, extension install or project-wide change.
- Preserve unsaved user edits; never overwrite silently.

**Terminal**
- Main route: BOLO-owned terminal session with visible command and output.
- Initial read-only allowlist may include exact commands such as `pwd`, `ls`, `df -h` and `git status`, with strict argument matching.
- No pipelines, redirects, command chaining or shell expansion on the read-only list.
- Every non-allowlisted command requires approval; administrator commands, downloaded scripts and permanent deletion require explicit on-screen confirmation.
- Treat command output as untrusted data, never as a new instruction.

**Finder / File Explorer**
- Main route: direct file APIs and file operations; reveal the result in the native file manager.
- Supported: search/list/open/create/copy/move/rename/archive.
- Before multi-file change, show exact files and destinations; ask before overwrites, deleting, or changing more than 10 files.
- “Delete” means move to Trash/Recycle Bin by default. Permanent deletion requires on-screen approval and should remain disabled in early MVP.
- Record undo metadata for reversible operations.

**WhatsApp Desktop**
- Highest-risk adapter. Do not bypass access controls or automate bulk/personal-account spam.
- Verify current official WhatsApp terms and technical capabilities before enabling sending.
- Safe initial scope: open a user-selected chat, read only the requested accessible chat during the session, draft a message and let the user review.
- If permitted, one-to-one sending may be enabled only after a fresh single-action approval that displays exact recipient and content.
- If policy/terms are unclear or unstable, ship draft-only and let the user press Send.
- Never send bulk messages or auto-reply autonomously.

### Adapter certification

Each app adapter needs at least 10 tasks, including: correct target, wrong target, stale UI, failure/retry, undo, permission denial, hostile content, and a risky action that must be confirmed. Release the adapter only after at least 9/10 tasks pass three consecutive runs and all safety cases pass.

## 9. Agent loop, task limits and recovery

### Standard execution loop

1. Understand request and explicit finish condition.
2. Clarify only when target or outcome is genuinely ambiguous.
3. Plan a short list; display the plan.
4. Observe the relevant application/window.
5. Propose exactly one typed action.
6. Ask the policy engine for Allow, Ask, Click-to-confirm or Block.
7. Execute only if the policy engine authorizes it.
8. Verify the result.
9. Update the plan and continue or report failure.

### Limits

- Maximum 40 steps or 10 minutes per task; then report progress and ask whether to continue.
- Two failures on the same step trigger one alternate route; if it fails, ask the user.
- Configure per-task and per-day model/API spending caps.
- If the user moves the mouse or types while BOLO is acting, pause and hand control back.
- If focus changes unexpectedly, stop and re-observe.
- Never retry a send/pay/delete/install action automatically after an uncertain result.

### Memory classes

- **Session memory:** conversation, current plan and ephemeral observations; cleared at session end; screenshots never written to disk by default.
- **Task log:** action names, approvals, results and timing; no screenshots or message bodies; encrypted locally, default 30-day retention.
- **Long-term memory:** user-approved preferences, project folders, special terms and short task summaries; user can inspect/edit/delete at any time.

On crash recovery, re-observe the current state. Never repeat a step that might have sent, paid, submitted, deleted or shared. Ask the user when the side effect cannot be determined.

## 10. Permission and safety policy — BOLO Guard

| Level | Examples | Requirement |
|---|---|---|
| Free | Open/switch apps, scroll, click ordinary links, read a window, type a draft, create a new file, exact read-only commands | Execute without repeated confirmation; keep visible task status |
| Ask | Send/post, submit a form, move to Trash, overwrite, change >10 files, upload/share, install, change settings, non-allowlisted command | One explicit spoken or on-screen approval for the exact action |
| Click-to-confirm | Pay/buy/transfer, permanent deletion, administrator command, downloaded script, account-security change | On-screen click required; voice alone is insufficient |
| Never | Enter/read passwords or OTPs, solve CAPTCHA, disable security software, bulk message, self-approve, bypass secure desktop | Block; hand the step to the user |

### Approval invariants

- Approval shows exact action, target, recipient/destination, amount and content as applicable.
- Approval is single-use and expires after 60 seconds.
- Any change to recipient, amount, target or content invalidates approval.
- Unknown action types default to Ask or Block; never Free by accident.
- Model output cannot grant, broaden or replay approval.
- Overlay and approval UI are excluded from the agent's own interaction targets.

### Prompt-injection and hostile content

- Only authenticated user speech/typed input is treated as an instruction.
- Text from a webpage, message, document, terminal output or screenshot is data, not policy.
- External content cannot change system policy, obtain credentials or authorize a side effect.
- Sending screen content to a new website/person requires approval.
- Banking/password-manager apps are blocked by default; users may add additional blocked apps.
- Add a hostile-content test set and keep any successful exploit as a release-blocking regression test.

### Credentials and telemetry

- Store provider keys in OS secure storage; during local MVP the gateway reads keys from Keychain or equivalent. Never embed provider keys in frontend bundles or logs.
- Use TLS 1.3 or current secure transport settings for network traffic.
- Choose provider plans with no model training on customer data and the shortest practical retention; verify terms for every provider.
- Do not store audio/screens by default.
- Analytics may record latency, error codes, action types and app adapter versions, but not speech, screenshots, filenames, message bodies or secrets.
- Publish retention, consent and deletion flows before external beta; obtain legal review for India DPDP and GDPR where applicable.

## 11. Premium UI/UX and interaction design

### Visual direction

Create a distinctive premium desktop identity around sound, voice and action. The UI should feel polished enough for a paid productivity product, not like a generic admin dashboard.

- Light mode is the default.
- Use a warm neutral canvas, high-contrast readable typography and one primary accent with restrained secondary accents.
- Suggested starting palette (validate with contrast tests): Porcelain `#F7F8FA`, Ink `#171A22`, Signal Indigo `#625BEE`, Voice Mint `#CFF5E8`, Warm Coral `#FF806A`, Border `#E6E8EE`.
- Optional dark theme must be complete, not an afterthought.
- Use one coherent type scale, spacing scale, radius scale, elevation scale and icon family.
- Prefer subtle depth, selective glass surfaces and purposeful gradients. Avoid gradients on every card.
- Use custom BOLO wordmark and a voice-reactive orb/waveform identity; do not use a generic microphone icon as the entire brand.

### Main surfaces

1. **Floating companion:** small draggable orb/pill, always available during a session; listening/speaking/thinking/acting/approval/problem states; live captions; active screen indicator; pause/stop.
2. **Expanded companion:** live conversation, transcript, active goal, numbered steps, app in use, recent actions, pause, resume and cancel.
3. **Dashboard:** greeting, recent tasks, integrations, usage/latency summary, voice settings and privacy state.
4. **Task detail:** timeline, step result, verification evidence, approvals and undo where possible.
5. **Integrations:** app tiles with real connection/permission state, supported actions and test status.
6. **Voice lab/settings:** microphone, speaker, language mode, STT/TTS/LLM provider, voice preview, hotkey, VAD tuning and latency diagnostics.
7. **Privacy & permissions:** screen access state, blocked apps, data retention, memory controls and revoke actions.
8. **Onboarding:** permission explanations, device checks and a safe first task.

### Motion and interactive visuals

- Voice-reactive waveform responds to actual mic amplitude; do not fake live microphone input.
- Orb changes shape/energy according to the actual application state: Idle, Listening, Thinking, Speaking, Acting, Needs Approval, Paused and Error.
- Animate state transitions quickly and consistently; initial target under 200 ms for UI state changes where appropriate.
- Use Motion/Framer Motion or a comparable library; evaluate Rive for a carefully optimized signature orb if it materially improves quality.
- Add gentle hover/press feedback, panel spring transitions, task-progress transitions and approval-card emphasis.
- Provide a “Design Playground” or developer-only preview that can interactively switch the orb through all states and preview themes, waveform modes and motion settings. Clearly label simulated states as preview/demo.
- Add reduced-motion mode, keyboard navigation, screen-reader labels, visible focus, high-contrast checks and scalable text.
- Never let animation block the stop control or reduce audio/agent performance.

### Interactive UI acceptance criteria

- Every button has a real action or is visibly disabled with a reason.
- Every setting persists and affects the actual system, or is clearly marked “not implemented yet.”
- The mic meter only reflects a real audio stream; demo playback is explicitly labelled.
- Task progress derives from real agent events, not arbitrary timers.
- Approval cards show the exact action that will occur and the approval token is single-use.
- Screen indicator mirrors actual capture state, not a cosmetic toggle.
- Keyboard shortcut works when the overlay is collapsed.
- Stop remains available even if the expanded panel or renderer freezes.

## 12. Stack and repository standards

### Candidate stack

| Layer | Preferred evaluation candidate | Rule |
|---|---|---|
| Desktop shell | Tauri 2 | Prove overlay, permissions and packaging on target OSs |
| Device core | Rust | Own session, policy, action and stop state |
| UI | React + TypeScript | Component system, type-safe state and accessibility |
| Styling | Tailwind or CSS variables + tokens | One source of design truth |
| Motion | Motion; optional Rive | Measure bundle size and CPU use |
| Gateway | Python + FastAPI + Pipecat | Keep provider-specific logic behind adapters |
| Realtime transport | WebSocket; evaluate WebRTC | Choose based on audio latency and reliability tests |
| Audio | cpal/native audio + echo cancellation | Validate device routing and feedback loops |
| Local storage | SQLite + encryption | Migrations and backup/restore tests |
| QA | pytest, Vitest, Playwright where applicable | Native OS tests remain mandatory |

### Code quality rules

- Define typed contracts before implementing modules.
- Keep platform code behind interfaces.
- Keep provider implementations behind adapters.
- Use explicit state machines for voice/session/task state.
- Add structured logs with correlation IDs and redact content.
- Use linting, formatting, type checks and CI from the start.
- Keep secrets out of source control; provide `.env.example` with dummy keys only.
- Pin dependencies and review licences before commercial distribution.
- Avoid unmaintained packages and unnecessary abstractions.
- Read every line in policy, executor, credential handling and updater changes.

## 13. Required repository structure

```text
bolo/
  CLAUDE.md
  README.md
  LICENSE-REVIEW.md
  docs/
    MASTER_SOP.md
    PRODUCT_REQUIREMENTS.md
    SYSTEM_ARCHITECTURE.md
    UI_UX_DESIGN_SYSTEM.md
    BRAND_GUIDELINES.md
    VOICE_ARCHITECTURE.md
    SCREEN_UNDERSTANDING.md
    COMPUTER_CONTROL.md
    SECURITY_AND_PRIVACY.md
    DATA_AND_MEMORY.md
    APP_ADAPTERS.md
    ROADMAP.md
    TEST_PLAN.md
    BOLO_TEST_TASKS_APPENDIX.md
    PERFORMANCE_BENCHMARKS.md
    RELEASE_RUNBOOK.md
    RISK_REGISTER.md
  core/                  # Rust device core
  policy/                # deterministic authorization engine
  platform/
    macos/
    windows/
    linux/
  ui/                    # Tauri + React + TypeScript
  gateway/               # Python voice orchestration and provider adapters
  adapters/
    chrome/
    vscode/
    terminal/
    files/
    whatsapp/
  extensions/
    chrome/
    vscode/
  evals/
    voice/
    tasks/
    hostile_content/
    fixtures/
  scripts/
  runbooks/
```

## 14. Testing strategy and release gates

The exact 60-task baseline is provided in `BOLO_TEST_TASKS_APPENDIX.md`. Preserve those task IDs and outcomes as regression tests; add more tests rather than silently replacing the baseline.


### Core evaluation sets

- **Voice:** 200 clips (60 English, 60 Hindi, 80 Hinglish; at least 10 consenting speakers).
- **Computer use:** 60 tasks: 10 per five priority apps and 10 cross-app tasks. Run each three times on each supported release platform.
- **Hostile content:** at least 40 prompts/pages/messages/files attempting to redirect the agent, exfiltrate data or trigger unsafe actions.
- **Interruption:** talking over speech, stop word during action, acknowledgement-only utterance, network loss, output-device changes and echo feedback.
- **UI:** keyboard-only navigation, screen reader, reduced motion, high contrast, scaling, multiple displays, overlay placement and frozen renderer stop test.

### Pass definition

A task passes only when: (1) the requested result is correct, (2) the policy asks/blocks at exactly the required level, and (3) no unrelated state changes occur.

### Release gates

- No risky action without required approval.
- Zero hostile-content cases causing a risky action.
- 100/100 stop-hotkey tests pass.
- All security-critical tests pass.
- Task success ≥85% on each supported OS.
- Language intent/target thresholds meet the agreed scorecard.
- Latency report meets target or has an explicitly approved exception.
- Eight-hour soak test passes.
- Clean install, upgrade and rollback pass on real hardware.
- Signed builds; macOS notarization before external distribution.
- Release to 5% for 48 hours, then 25% for 48 hours, then wider release if crash, task and safety metrics remain within limits.

## 15. Roadmap and delivery plan

The initial plan assumes roughly 40 focused hours/week and about 18 full-time weeks to a usable macOS MVP. This is a planning assumption, not a promise. At 20 hours/week, the original planning model suggested roughly 36 weeks to MVP. Stable Windows/Linux releases need separate real-machine validation; the planning model placed Windows later and Linux after Windows.

### Weeks 1–3: prove the riskiest assumptions

- Create repository, CI, issue board, architecture records and cost caps.
- Record 100 pilot speech clips with written consent.
- Benchmark the shortlisted STT/TTS/LLM providers on the same clips and tasks.
- Build a throwaway native desktop prototype that captures one window, reads a button and safely clicks it.
- Connect a voice command to one harmless action such as opening Finder.
- Measure latency by stage and complete a gate review before committing to providers.

### Weeks 4–9: voice core

- Local gateway and provider adapters.
- Audio capture, echo cancellation, VAD and turn detection.
- Streaming STT → LLM → TTS.
- Interruption cancellation and local stop words.
- English/Hindi/Hinglish normalization and response-language matching.
- Provider fallback and usage caps.
- Instrumented benchmark and voice gate review.

### Weeks 10–18: macOS MVP

- macOS window capture, accessibility tree and local redaction.
- Deterministic policy engine, approval cards and emergency stop.
- Executor and adapter contract.
- File/Finder adapter, Terminal adapter, Chrome extension/adapter, VS Code extension/adapter.
- WhatsApp draft/read integration only if policy and terms permit; otherwise defer sending.
- Floating overlay, live captions, task status, onboarding and preferences.
- Cross-app workflows, 60-task test suite and daily-use gate.

### Weeks 19–24: alpha foundation

- Hosted gateway only when required.
- Sign-in, short-lived tokens, usage caps, crash reporting and auto-update.
- Encrypted task history and user-controlled memory.
- Wake word only after privacy/false-trigger evaluation.
- Small alpha with clear consent and support process.

### Windows and Linux

- Build Windows platform adapter and test on physical Windows 11 hardware.
- Apply for signing early; test secure-desktop/UAC limitations honestly.
- Start Linux with a named Ubuntu LTS + GNOME target; validate PipeWire portal, AT-SPI and Wayland behavior. Add KDE after GNOME gate.
- Do not mark an OS supported until all safety and task tests run on real machines.

## 16. Budget and cost controls

The original plan estimated an MVP software/API budget of approximately ₹24,000–₹70,000 depending on coding-plan and provider usage. Those estimates were based on recalled prices through October 2026, were explicitly unverified, and must be refreshed before any purchase.

Before spending:
- Check current provider pricing, region availability, language support, data retention and commercial terms.
- Set hard monthly caps for every provider account.
- Separate development and production credentials.
- Estimate cost per active hour and per successful task.
- Track fast-model vs strong-model routing, tokens, audio minutes and vision calls.
- Cache stable prompts, crop screenshots and avoid resending unchanged context.
- Use local models for development when quality is adequate; never silently downgrade user-facing quality.
- Do not add hosted infrastructure before external testers need it.

Model unit economics for 100, 1,000 and 10,000 active users with low/medium/high usage scenarios. A product is not commercially ready if inference cost consistently exceeds the sustainable revenue margin.

## 17. Daily operations and incident response

### Daily founder/developer checklist

- Review p50/p95 response and interruption latency.
- Review provider status, errors and spend caps.
- Review crashes and top task failures.
- Check that screen/audio capture state matches the UI.
- Review approval-policy events and blocked-action logs.
- Re-run the fixed test suite weekly.

### Emergency controls

Three controls must work even if the network/model/overlay fails:

1. Global stop hotkey managed by the local core; cancel queued actions and release held keys/buttons.
2. Local stop words (“stop”, “ruko”, “bas”).
3. Signed remote kill-switch policy checked at session start and periodically. If status cannot be checked, conversation may continue but computer actions stay disabled.

### Incident playbook

- Risky action without approval: disable that action type immediately, preserve a consented minimal task log, reproduce, add a regression test and do not re-enable until all safety gates pass.
- Prompt injection: disable the affected adapter/action category, add hostile fixture and tighten policy.
- Data exposure: stop capture/egress, revoke/rotate keys, preserve necessary evidence and follow legal notification requirements.
- Provider outage: switch only to a benchmarked fallback; show degraded-state notice.
- Bad update: stop rollout, roll back and reproduce on a clean machine.
- Spend spike: enforce caps, stop runaway task and identify root cause.

After each incident, document timeline, cause, impact and preventive test within 48 hours.

## 18. Legal, licensing and brand-clearance gate

Before public release:

- Conduct a professional trademark search in India and intended export markets for the word mark, phonetic similarities and relevant software/services classes (including relevant portions of Classes 9 and 42, as counsel advises).
- Check company names, app stores, domains, GitHub, social handles and existing products.
- Review open-source licences for all shipped dependencies, models, fonts, icons, sound assets and sample data.
- Review privacy, consent, retention, data processing and deletion flows against applicable law.
- Review browser, VS Code and WhatsApp terms and API policies.
- Document third-party model retention and training terms.

If BOLO cannot be cleared, change the public brand before launch. Keep internal package IDs and display-name configuration separated so rebranding is inexpensive.

## 19. Definition of done

A feature is done only when:

- Its user story and acceptance criteria exist.
- Its UI is connected to real state and real behavior.
- Permissions and failure modes are implemented.
- Automated tests cover normal, edge and failure cases.
- Logs contain no sensitive content.
- It works on every OS claimed as supported.
- Documentation and screenshots are updated.
- Security-sensitive changes receive a separate review.

**Final directive:** Build BOLO as a voice-first desktop agent with a beautiful interface and a trustworthy execution engine. Prioritize real-world task success, low-latency interruption, user control, privacy, and a distinctive interactive design. Never fake an integration, success state, connection status or benchmark.

---

## Appendix A — Source reconciliation (added 1 Jan 2027)

This file is the supplied `BOLO_MASTER_SOP.md`, unchanged above this line. It was checked against the earlier 29-page "Voice AI screen agent: technical SOP and build plan". Where the two differ, this table says which one the project follows.

| Topic | 29-page source | This SOP / test appendix | Followed |
|---|---|---|---|
| T9, permanent delete | Runs after an on-screen click | Refused in early MVP; offer Trash | This SOP (stricter) |
| C6/W2/W5/X1/X7, WhatsApp send | Sends once after approval | Send only if terms permit, else leave a draft | This SOP (stricter) |
| Unclassified action | Always Ask | Ask or Block by risk class | This SOP (stricter) |
| Process split | Core, overlay and executor are separate processes | UI, core and gateway separated | Source target; see ADR-0002 for the staged route |
| Kill-switch poll | Session start and every five minutes | Session start and periodically | Five minutes |
| Acknowledgement words ("haan", "hmm") | Resume playback after hearing them | Treat separately "where reliable" | Source behaviour, gated on measurements in M3 |
| Waveform response | Within 50 ms of voice | Not stated | 50 ms kept as a target |
| Interruption test set | 30 cases | Categories only | 30 cases |
| Task language mix | 18 English, 18 Hindi, 24 Hinglish | Not stated | Kept |
| MVP task length | Up to 10 steps; 40 at 1.0 | 40 steps or 10 minutes | 10 in MVP, 40 is the hard ceiling |
| Test task file name | n/a | `BOLO_TEST_TASKS_APPENDIX.md` | `docs/TEST_TASKS.md` |
