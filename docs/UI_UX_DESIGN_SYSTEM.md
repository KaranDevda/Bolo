# UI and UX design system

Source of truth for tokens: [`ui/src/design/tokens.css`](../ui/src/design/tokens.css). Brand idea: [BRAND_GUIDELINES.md](BRAND_GUIDELINES.md).

## Principles

1. **One glance answers three questions:** what is it doing, what can it see, how do I stop it.
2. **The line is the only flourish.** Everything around it stays quiet.
3. **Motion carries state.** If an animation does not say what changed, remove it.
4. **Nothing pretends.** Live surfaces draw only from core events.

## Colour

| Token | Light | Dark | Use |
|---|---|---|---|
| `canvas` | `#F7F8FA` Porcelain | `#13151B` | Window |
| `surface` | `#FFFFFF` | `#1B1E27` | Raised panels |
| `ink` | `#171A22` | `#F1F2F6` | Text |
| `ink-2` | `#565C6B` | `#A9AEBC` | Secondary text |
| `line` | `#E6E8EE` | `#2B2F3B` | Dividers |
| `signal` | `#5A52E5` | `#9A95FF` | Primary accent, the user's voice |
| `mint` | `#CFF5E8` / ink `#0B6B4E` | `#123B30` / `#7FE3C1` | The product's voice, verified results |
| `coral` | `#FF806A` / ink `#B23A22` | `#4A221B` / `#FF9C8A` | Needs you, problem, stop |

Signal is darker than the suggested `#625BEE` so that small text and white-on-signal labels clear 4.5:1. Coral and mint are fills; text on them uses the paired ink. The contrast test in `ui/src/design/contrast.test.ts` enforces every pair.

Colour never carries a state alone: each state also has its own line shape and a word.

## Type

**Anek** (Ek Type, OFL) in Latin and Devanagari, so Hindi and English share proportions within one sentence. Numerals are tabular wherever they update.

| Role | Size / line | Weight |
|---|---|---|
| Display | 40 / 44 | 700 |
| Title | 24 / 30 | 650 |
| Body | 15 / 23 | 420 |
| Label | 13 / 18 | 550 |
| Caption (companion) | 16 / 22 | 500 |

## Space, shape, depth

4 px base: 4, 8, 12, 16, 24, 32, 48, 64. Radius 8 for controls, 14 for panels, full for the companion only. Two elevations: flat with a divider, and floating for the companion and menus. Translucency on the companion only.

On Home the line starts at the left and rests on the words below it. It slides up when you talk, so that the strokes can hang.

## Companion states

| State | The line | Word | Controls |
|---|---|---|---|
| Idle | Short, still | Ready | Talk, open |
| Listening | Strokes hang below, following mic level | Listening | Cancel, stop |
| Transcribing | Strokes gather into even ticks | Writing that down | Stop |
| Thinking | One knot travels along the line | Names the step | Stop |
| Speaking | Strokes rise above, following output level | Caption | Interrupt, stop |
| Acting | Line fills in segments, one per step | Names the step | Pause*, stop |
| Needs approval | Line parts, leaving a gap | The exact action | Approve, decline |
| Paused | Two short bars | You have control | Resume*, stop |
| Problem | Line breaks and one end drops | What failed and a fix | Retry, dismiss |

\* Arrives with multi-step tasks in M4. Until then the control is not shown in live sessions.

## Motion

| Token | Value | Use |
|---|---|---|
| `fast` | 120 ms | Hover, press |
| `state` | 180 ms | Line shape changes |
| `panel` | 240 ms | Expand, collapse |
| Ease | `cubic-bezier(.2,.8,.2,1)` | All |

Level-driven strokes render on canvas and only while there is a level to show; **idle schedules no frames**. Reduced motion swaps movement for an instant shape change and a static level bar. Stop never waits for an animation.

## Screen map

```mermaid
flowchart TB
  C[Companion: collapsed] <--> E[Companion: expanded]
  E --> H
  subgraph Main window
    H[Home] --- V[Voice] --- S[Settings] --- P[Design Playground, dev only]
    T[Task detail, M4] -.- I[Applications, M5] -.- R[Screen and privacy, M4] -.- M[Memory, M5]
  end
  O[Onboarding, M4] -.-> H
```

Dotted surfaces are not built and do not appear in navigation.

## Interactive prototype plan

The prototype is the real UI, not a separate mock. The Design Playground renders the same companion component from a labelled simulated source, so every state can be reviewed before its backend exists.

1. Line component with all nine states, both themes, reduced motion.
2. Companion, collapsed and expanded, over light and dark backdrops.
3. Approval card with expiry, simulated only until M4.
4. Live wiring of the states M1 supports.

## Accessibility

Full keyboard path, visible focus, state changes announced through a polite live region (problems and approvals assertive), captions always available, 200% text without loss, reduced motion and increased contrast honoured.

## Quality gate

Each UI milestone captures the Playground states and live screens in both themes with Playwright, and a person reviews them before the milestone closes.
