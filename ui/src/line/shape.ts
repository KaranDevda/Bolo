import type { SessionState } from "../core/generated/SessionState";
import type { Step } from "../core/generated/Step";

/** Everything that defines the line at one instant. Any two shapes can be blended. */
export interface Shape {
  /** Share of the width that the headline covers. */
  length: number;
  /** Parting in the middle, in units of height. */
  gap: number;
  /** How far the right end has fallen, in units of height. */
  drop: number;
  /** How much the strokes follow the level, below and above the line. */
  below: number;
  above: number;
  /** Small, equal strokes. */
  ticks: number;
  /** Two upright bars in place of the line. */
  bars: number;
  /** The travelling knot. */
  knot: number;
  /** Progress along the line. */
  fill: number;
  /** Dimming of the part not yet filled. */
  track: number;
}

const still: Shape = {
  length: 1, gap: 0, drop: 0, below: 0, above: 0, ticks: 0, bars: 0, knot: 0, fill: 0, track: 0,
};

export function shapeOf(state: SessionState, steps: readonly Step[] = []): Shape {
  switch (state) {
    case "idle":
      return { ...still, length: 0.5 };
    case "listening":
      return { ...still, below: 1 };
    case "transcribing":
      return { ...still, ticks: 1 };
    case "thinking":
      return { ...still, knot: 1 };
    case "speaking":
      return { ...still, above: 1 };
    case "acting": {
      const done = steps.filter((s) => s.status === "done").length;
      const active = steps.some((s) => s.status === "active") ? 0.5 : 0;
      return { ...still, track: 1, fill: steps.length ? (done + active) / steps.length : 0 };
    }
    case "needs_approval":
      return { ...still, gap: 0.5 };
    case "paused":
      return { ...still, length: 0, bars: 1 };
    case "problem":
      return { ...still, gap: 0.16, drop: 0.3 };
  }
}

export function blend(a: Shape, b: Shape, t: number): Shape {
  const out = { ...b };
  for (const k of Object.keys(b) as (keyof Shape)[]) out[k] = a[k] + (b[k] - a[k]) * t;
  return out;
}

/** States that need a frame even when nothing is changing. Idle must never be one of them. */
export const isLive = (state: SessionState, reduced: boolean) =>
  state === "listening" || state === "speaking" || (state === "thinking" && !reduced);

/** Root-mean-square amplitude to 0..1. Ordinary speech lands between about 0.4 and 0.9. */
export function loudness(rms: number) {
  if (rms <= 0) return 0;
  return Math.min(1, Math.max(0, (20 * Math.log10(rms) + 55) / 45));
}

/** The line runs from the first colour to the second: blue for you, violet to pink for the reply. */
export const inkOf: Record<SessionState, readonly [string, string]> = {
  idle: ["--you-1", "--you-2"],
  listening: ["--you-1", "--you-2"],
  transcribing: ["--you-1", "--you-2"],
  thinking: ["--you-2", "--it-1"],
  acting: ["--you-1", "--you-2"],
  speaking: ["--it-1", "--it-2"],
  needs_approval: ["--coral-ink", "--coral-ink"],
  paused: ["--ink", "--ink"],
  problem: ["--coral-ink", "--coral-ink"],
};
