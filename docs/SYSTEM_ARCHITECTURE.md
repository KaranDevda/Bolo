# System architecture

## Shape

```mermaid
flowchart LR
  subgraph Device
    subgraph App process
      HK[Global hotkeys] --> STOP[Stop controller]
      HK --> ENG[Engine: one turn at a time]
      MIC[Mic] --> ENG
      ENG --> INT[Intent parser] --> POL[Policy engine]
      POL -->|Authorization| EXE[Executor] --> PLAT[Platform adapter]
      PLAT --> OS[macOS]
      OS --> VER[Verify] --> ENG
      STOP -.->|epoch + gate| OUT[Speaker]
      STOP -.-> EXE
      STOP -.-> ENG
    end
    subgraph WebKit processes
      UI[Companion and main window]
    end
    subgraph Gateway process
      STT[STT adapter]
      TTS[TTS adapter]
    end
  end
  ENG <-->|events, commands| UI
  ENG <-->|loopback WebSocket, per-launch token| STT
  TTS --> OUT
```

| Part | Language | Owns | Must not |
|---|---|---|---|
| [`policy/`](../policy) | Rust | Action types, levels, approvals, kill switch | Do I/O or know about models |
| [`core/`](../core) | Rust | Session state, audio, intent, executor, stop, timings | Name an app in code |
| [`platform/`](../platform) | Rust | OS calls behind one trait | Decide whether something is allowed |
| [`ui/`](../ui) | React, Tauri | Showing state, taking input | Invent state |
| [`gateway/`](../gateway) | Python | Provider adapters | Execute anything on the computer |
| [`adapters/`](../adapters) | Data, later Rust | App names, aliases, actions | Loosen a permission level |

## One turn

```mermaid
sequenceDiagram
  participant U as User
  participant C as Core
  participant G as Gateway
  participant P as Policy
  participant O as macOS
  U->>C: Hold hotkey
  C->>C: Listening, open mic
  C->>G: PCM frames
  G-->>C: Partial transcripts
  U->>C: Release
  G-->>C: Final readings (English and Hindi)
  C->>C: Choose the reading that is a command
  C->>P: Proposal: open app
  P-->>C: Allow, with single-use authorization
  C->>O: Open
  C->>O: Is it running and in front?
  C->>G: Speak the verified result
  G-->>U: Audio
  Note over U,C: The stop hotkey cuts in at any point
```

A typed request joins at "Choose the reading" and passes the same policy. In Dictation mode the turn ends with the final text: it is shown, and never reaches the intent parser.

## Session states

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> Listening: talk
  Idle --> Thinking: typed request
  Listening --> Transcribing: release
  Transcribing --> Thinking: final text
  Transcribing --> Idle: dictated text is ready
  Thinking --> Acting: authorized
  Thinking --> NeedsApproval: ask
  Thinking --> Speaking: answer or question
  NeedsApproval --> Acting: approved
  NeedsApproval --> Speaking: declined or expired
  Acting --> Speaking: verified or failed
  Acting --> Paused: user takes over
  Paused --> Acting: resume
  Speaking --> Idle: finished
  Speaking --> Listening: user interrupts
  Problem --> Listening: try again
  note right of Problem: Any state can reach Problem, and stop returns any state to Idle
```

The table in `core/src/state.rs` is the implementation; a test walks every pair.

## Rules that keep it safe

1. **Stop does not queue.** The hotkey handler bumps an atomic epoch and closes the audio gate on its own thread, then tells the engine. Work started under an older epoch refuses to act.
2. **The executor takes only an `Authorization`.** Its constructor is private to the policy crate, so unapproved execution does not compile.
3. **The gateway is untrusted.** It supplies text and audio. It cannot name an action.
4. **Every gateway message carries its turn number.** Late results for an old turn are dropped.
5. **Events flow one way.** The UI renders core events, and TypeScript types are generated from the Rust ones.

## Decisions

| ADR | Decision |
|---|---|
| [0001](adr/0001-stack.md) | Tauri 2, Rust, React, Python gateway |
| [0002](adr/0002-processes.md) | Gateway and renderer separate now; core daemon and executor split in M4 |
| [0003](adr/0003-local-speech-first.md) | Local speech for M1, providers after the benchmark |
| [0004](adr/0004-intent-grammar.md) | A grammar, not a model, for the first command |
