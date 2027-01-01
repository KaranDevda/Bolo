import type { Mark } from "../core/generated/Mark";
import type { TurnTiming } from "../core/generated/TurnTiming";

export interface Stage {
  name: string;
  from: Mark;
  to: Mark;
  /** Milliseconds, from docs/PRODUCT_REQUIREMENTS.md. Applies to the median unless p95 is named. */
  target?: string;
}

export const stages: Stage[] = [
  { name: "Microphone opens", from: "talk_down", to: "mic_first_frame" },
  { name: "First words appear", from: "talk_down", to: "first_partial" },
  { name: "You let go, text is final", from: "talk_up", to: "final_text" },
  { name: "App opens and is checked", from: "action_start", to: "verified" },
  { name: "Voice is prepared", from: "tts_request", to: "tts_first_audio" },
  { name: "You let go, you hear a reply", from: "talk_up", to: "playback_start", target: "800 ms" },
  { name: "You interrupt, it goes quiet", from: "interrupt", to: "quiet", target: "200 ms p95" },
];

/** Nearest-rank percentile, or null without data. */
export function percentile(values: number[], q: number): number | null {
  if (values.length === 0) return null;
  const sorted = values.toSorted((a, b) => a - b);
  return sorted[Math.max(0, Math.ceil(q * sorted.length) - 1)]!;
}

/** Synthetic turns are left out: they are not evidence about real use. */
export function summarise(timings: TurnTiming[], { from, to }: Stage) {
  const values = timings
    .filter((t) => !t.synthetic)
    .flatMap(({ marks }) => {
      const [a, b] = [marks[from], marks[to]];
      return a === undefined || b === undefined ? [] : [b - a];
    });
  return { n: values.length, median: percentile(values, 0.5), p95: percentile(values, 0.95) };
}
