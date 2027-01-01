# UI and UX design system

Source of truth for tokens: [`ui/src/design/tokens.css`](../ui/src/design/tokens.css). Brand idea: [BRAND_GUIDELINES.md](BRAND_GUIDELINES.md).

## Principles

1. **One glance answers three questions:** what is it doing, what can it see, how do I stop it.
2. **The line is the only flourish.** Everything around it stays quiet.
3. **Motion carries state.** If an animation does not say what changed, remove it.
4. **Nothing pretends.** Live surfaces draw only from core events. A control that does nothing yet is not shown, or is listed as "Not yet".

## What we took from VoiceOS, and what we did not

[VoiceOS](https://www.voiceos.com/) was the reference for the 2027 redesign.

| VoiceOS | Here |
|---|---|
| Small black surface at the notch | A light plate that hangs from the menu bar by the headline, as a Devanagari letter hangs from its line |
| Waveform of bars | Strokes below the line when you speak, above it when the product speaks |
| Large, tight headings with a lot of air | The same principle, in Geist |
| Photographs of sky | Two soft gradients made from tokens. No photographs |
| Results shown where you work | Steps and dictated text in the companion. Message, event, file, research and code cards exist in the Playground only |

Its logo, pictures, copy and notch shape are not used.

## Colour

Light is the default. Dark and "same as macOS" are choices under Personal.

| Token | Light | Dark | Use |
|---|---|---|---|
| `canvas` | `#EEF5FD` | `#0C1424` | Window |
| `sky-1`, `sky-2`, `blush` | `#B9D9FB`, `#DCEBFD`, `#FBE3EF` | `#16294D`, `#101D37`, `#2A1D3A` | Backdrop gradients |
| `surface` | `#FFFFFF` | `#16213A` | Panels and fields |
| `ink`, `ink-2` | `#0E1A30`, `#495873` | `#EEF3FC`, `#A9B6CF` | Text, secondary text |
| `line`, `edge` | `#DBE6F3`, `#6F7F9B` | `#26334F`, `#7384A5` | Dividers, control outlines |
| `signal` | `#1D62E0` | `#84B4FF` | Main action, selection |
| `you-1` to `you-2` | `#1D62E0` to `#5B57E6` | `#84B4FF` to `#A8A2FF` | The user's voice, and work in progress |
| `it-1` to `it-2` | `#7546D6` to `#C93F8C` | `#BFA6FF` to `#FF9DCB` | The product's voice |
| `mint`, `mint-ink` | `#D2F4E6`, `#0A664A` | `#123B30`, `#7FE3C1` | Checked results only |
| `coral-soft`, `coral-ink` | `#FFEAE5`, `#AB3620` | `#472019`, `#FFA594` | Needs you, problem, stop |

`ui/src/design/contrast.test.ts` enforces every text and background pair. Colour never carries a state alone: each state also has its own line shape and a word.

## Type

**Geist** (Vercel, OFL) for Latin and **Anek Devanagari** (Ek Type, OFL) for Hindi. Both are bundled, so nothing is fetched. Numerals are tabular wherever they update.

| Role | Size | Weight |
|---|---|---|
| Home headline | 56 px, tight tracking | 680 |
| Page title | 36 px | 650 |
| Section title | 18 px | 600 |
| Body | 15 px | 400 |
| Button | 14 px | 550 |
| Label | 13 px | 500 |

## Space, shape, depth

4 px base. Radius 10 for fields, 20 for panels, full for buttons, tags and segmented controls. Two elevations: `lift` for panels, `float` for the companion. Glass is used behind the sidebar and panels, never behind small text without a fill.

## Companion

It opens at the top centre of the main screen and hangs from the menu bar. It can be dragged anywhere and hangs again when dropped within 14 px of the menu bar. It grows downwards and never takes keyboard focus.

| Size | When |
|---|---|
| Capsule | Idle |
| Live | During a turn, and for six seconds after the result |
| Expanded | On request, and by itself when there is something to decide, fix or copy |

| State | The line | Words | Controls |
|---|---|---|---|
| Idle | Short, still | Ready | Talk, type, open |
| Listening | Strokes hang below, following mic level | Listening, then partial text | Stop |
| Transcribing | Strokes gather into even ticks | Writing that down | Stop |
| Thinking | One knot travels along the line | Working it out | Stop |
| Speaking | Strokes rise above, following output level | Caption | Mute, stop |
| Acting | Line fills in segments, one per step | Names the step | Stop |
| Done | Short, still | Checked, and the result | Open |
| Dictated | Short, still | The text | Copy, edit, close |
| Problem | Line breaks and one end drops | What failed and a fix | Open settings, dismiss |
| Needs approval* | Line parts, leaving a gap | The exact action | Approve once, decline |
| Paused* | Two short bars | You have control | Resume, stop |

\* Simulated in the Playground only. Live sessions reach them in M4.

## Modes

| | Agent | Dictation |
|---|---|---|
| What speech becomes | A request, checked by policy | Text. It is never read as a command |
| Result | Steps, then a checked result | Editable text with Copy |
| Typing | Same path and same policy as speech | Not needed |

Switch from the companion, Home, Personal or with Control Option M.

## Motion

| Token | Value | Use |
|---|---|---|
| `fast` | 140 ms | Hover, press |
| `state` | 200 ms | Line shape changes |
| `panel` | 340 ms | Companion size, cards arriving |
| `ease` | `cubic-bezier(.2,.8,.2,1)` | Most |
| `spring` | `cubic-bezier(.3,1.25,.4,1)` | Companion size, switches |

Level-driven strokes render on canvas and only while there is a level to show; **idle schedules no frames**. Reduced motion sets every duration to zero and shows a static level bar. Stop never waits for an animation.

## Screen map

```mermaid
flowchart TB
  C[Companion: capsule] <--> L[Live] <--> E[Expanded]
  E --> H
  subgraph Main window
    H[Home and first steps] --- A[Apps] --- HI[History] --- V[Voice Studio] --- P[Personal] --- S[Settings] --- D[Playground, development only]
    T[Task detail, M4] -.- R[Screen and privacy, M4] -.- M[Memory, M5]
  end
```

Dotted surfaces are not built and do not appear in navigation.

## Playground

The Playground renders the real components from a labelled, simulated source: a full sample turn, every companion state, and the result cards planned for M4 and M5. It can draw the waveform from the real microphone if the person allows it; nothing is recorded. It is not part of a production build.

## Accessibility

Full keyboard path, visible focus, state changes announced through a polite live region (problems and approvals assertive), captions always available, 200% text without loss, reduced motion and increased contrast honoured. The browser tests run axe on every page in both themes.

## Quality gate

Each UI milestone captures the Playground states and live screens in both themes with Playwright, and a person reviews them before the milestone closes.
