import { useEffect, useRef } from "react";
import { useClient } from "../core/react.tsx";
import type { SessionState } from "../core/generated/SessionState";
import type { Step } from "../core/generated/Step";
import { blend, inkOf, isLive, loudness, type Shape, shapeOf } from "./shape.ts";

const BLEND_MS = 180;
const KNOT_MS = 1400;

interface Props {
  state: SessionState;
  steps?: readonly Step[];
  reduced: boolean;
  width: number;
  height: number;
  strokes?: number;
  /** Rests on the words below it, as the headline rests on letters. */
  hero?: boolean;
}

/** The headline. Its strokes show measured sound and nothing else. */
export function Line({ state, steps, reduced, width, height, strokes = 15, hero = false }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const client = useClient();
  const shown = useRef<Shape>(shapeOf(state, steps));
  const target = shapeOf(state, steps);
  const key = JSON.stringify(target);

  useEffect(() => {
    const element = canvas.current!;
    const pen = element.getContext("2d")!;
    const ratio = Math.max(2, devicePixelRatio);
    element.width = width * ratio;
    element.height = height * ratio;

    const goal = JSON.parse(key) as Shape;
    const from = shown.current;
    const began = performance.now();
    // Newest level in the middle, older ones moving outwards.
    const heard: number[] = Array(Math.ceil(strokes / 2)).fill(0);
    let level = 0;
    let frame = 0;
    let lastShift = 0;

    const draw = (now: number) => {
      const t = reduced ? 1 : Math.min(1, (now - began) / BLEND_MS);
      shown.current = blend(from, goal, 1 - (1 - t) ** 3);
      if (now - lastShift > 45) {
        lastShift = now;
        heard.pop();
        heard.unshift(level);
      } else {
        heard[0] = Math.max(heard[0]!, level);
      }
      level *= 0.8;
      const style = getComputedStyle(element);
      const colour = pen.createLinearGradient(0, 0, width, 0);
      inkOf[state].forEach((ink, stop) => colour.addColorStop(stop, style.getPropertyValue(ink)));
      pen.setTransform(ratio, 0, 0, ratio, 0, 0);
      pen.clearRect(0, 0, width, height);
      // Reduced motion: every stroke the same coarse height.
      const at = (i: number) =>
        reduced
          ? Math.round(Math.max(...heard) * 4) / 4
          : (heard[Math.abs(i - (strokes - 1) / 2) | 0] ?? 0);
      const phase = reduced ? 0.5 : ((now - began) % KNOT_MS) / KNOT_MS;
      paint(pen, shown.current, { width, height, strokes, hero, colour, at, phase });
      if (t < 1 || isLive(state, reduced)) frame = requestAnimationFrame(draw);
    };
    frame = requestAnimationFrame(draw);

    const wanted = state === "listening" ? "user" : "agent";
    const off = isLive(state, reduced)
      ? client.onLevel((source, rms) => {
          if (source === wanted) level = Math.max(level, loudness(rms));
        })
      : undefined;
    // A theme change must repaint a line that is otherwise still.
    const theme = new MutationObserver(() => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(draw);
    });
    theme.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    return () => {
      cancelAnimationFrame(frame);
      off?.();
      theme.disconnect();
    };
  }, [state, key, reduced, width, height, strokes, hero, client]);

  // The state is always written in words beside the line.
  return <canvas ref={canvas} style={{ width, height }} aria-hidden="true" />;
}

interface Paint {
  width: number;
  height: number;
  strokes: number;
  hero: boolean;
  colour: CanvasGradient;
  at: (i: number) => number;
  phase: number;
}

function paint(pen: CanvasRenderingContext2D, s: Shape, p: Paint) {
  const thick = Math.max(2.5, p.height * 0.075);
  const pad = thick;
  // Hanging strokes need room below the line, rising ones above it.
  const hang = Math.max(s.below, s.ticks);
  const y = p.hero
    ? p.height * (1 - s.drop) - thick - (p.height * 0.8 - p.height * s.drop) * hang
    : p.height * (0.5 - 0.3 * hang + 0.3 * s.above);
  const half = (p.width / 2 - pad) * s.length;
  const mid = p.width / 2;
  const gap = (s.gap * p.height) / 2;
  const reach = p.height * 0.62;
  pen.strokeStyle = pen.fillStyle = p.colour;
  pen.lineCap = "round";
  pen.lineWidth = thick;

  const stroke = (x1: number, y1: number, x2: number, y2: number, alpha = 1) => {
    if (alpha <= 0.01) return;
    pen.globalAlpha = alpha;
    pen.beginPath();
    pen.moveTo(x1, y1);
    pen.lineTo(x2, y2);
    pen.stroke();
  };

  if (half > 1) {
    const base = 1 - 0.78 * s.track;
    stroke(mid - half, y, mid - gap, y, base);
    stroke(mid + gap, y, mid + half, y + s.drop * p.height, base);
    if (s.fill > 0.01 && s.track > 0) stroke(mid - half, y, mid - half + 2 * half * s.fill, y, s.track);
  }
  for (let i = 0; i < p.strokes; i++) {
    const x = mid - half + ((i + 0.5) / p.strokes) * 2 * half;
    // Letters have uneven stems; a fixed rhythm keeps the strokes from looking like a meter.
    const stem = 0.72 + 0.28 * Math.sin(i * 2.4 + 1);
    const down = reach * p.at(i) * stem * s.below + p.height * 0.16 * s.ticks;
    const up = reach * p.at(i) * stem * s.above;
    if (down > 0.5) stroke(x, y, x, y + down);
    if (up > 0.5) stroke(x, y, x, y - up);
  }
  if (s.bars > 0.01) {
    for (const x of [mid - thick * 1.5, mid + thick * 1.5])
      stroke(x, p.height * 0.28, x, p.height * 0.72, s.bars);
  }
  if (s.knot > 0.01) {
    const sweep = (1 - Math.cos(p.phase * 2 * Math.PI)) / 2;
    pen.globalAlpha = 1;
    pen.beginPath();
    pen.arc(mid - half * 0.9 + sweep * half * 1.8, y, thick * 1.7 * s.knot, 0, 2 * Math.PI);
    pen.fill();
  }
  pen.globalAlpha = 1;
}
