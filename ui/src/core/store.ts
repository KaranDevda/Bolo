import type { CoreEvent } from "./generated/CoreEvent";
import type { SessionState } from "./generated/SessionState";
import type { Settings } from "./generated/Settings";
import type { Snapshot } from "./generated/Snapshot";
import type { Task } from "./generated/Task";

/** One finished or current exchange. Kept in memory for this session only. */
export interface Turn {
  turn: number;
  transcript: string | null;
  task: Task | null;
  reply: string | null;
  dictation: string | null;
  /** When it was first recorded, in milliseconds. */
  at: number;
}

export interface View extends Snapshot {
  /** Oldest first. The last one is the current turn. */
  history: Turn[];
  /** The latest remark, until the next turn starts. */
  notice: string | null;
  settled: boolean;
}

const KEEP = 30;
const defaults: Settings = {
  theme: "light",
  motion: "system",
  reply_language: "match",
  mode: "agent",
  dictation_language: "english",
  mute_replies: false,
  blocked_apps: [],
  welcomed: false,
  input_device: null,
  output_device: null,
};

export const initial: View = {
  state: "idle",
  turn: 0,
  speech: { phase: "starting" },
  transcript: null,
  task: null,
  reply: null,
  dictation: null,
  problem: null,
  timings: [],
  settings: defaults,
  history: [],
  notice: null,
  settled: true,
};

const current = (v: View): Turn => ({
  turn: v.turn,
  transcript: v.transcript,
  task: v.task,
  reply: v.reply,
  dictation: v.dictation,
  at: v.history.find((t) => t.turn === v.turn)?.at ?? Date.now(),
});

/** Rewrites the current turn's entry. Turns in which nothing was heard leave no entry. */
function record(v: View): View {
  const earlier = v.history.filter((t) => t.turn !== v.turn);
  return v.transcript ? { ...v, history: [...earlier, current(v)].slice(-KEEP) } : v;
}

export const fromSnapshot = (s: Snapshot): View =>
  record({ ...initial, ...s });

/** Mirrors `Snapshot::apply` in core/src/contract.rs. */
export function apply(v: View, e: CoreEvent): View {
  switch (e.type) {
    case "state": {
      const fresh = e.turn !== v.turn;
      return {
        ...v,
        state: e.state,
        turn: e.turn,
        problem: e.state === "problem" ? v.problem : null,
        ...(fresh && { transcript: null, task: null, reply: null, dictation: null, settled: false }),
        notice: e.state === "listening" ? null : v.notice,
      };
    }
    case "speech":
      return { ...v, speech: e.status };
    case "transcript":
      return e.settled
        ? record({ ...v, transcript: e.text, settled: true })
        : { ...v, transcript: e.text, settled: false };
    case "task":
      return record({ ...v, task: e.task });
    case "reply":
      return record({ ...v, reply: e.text });
    case "dictation":
      return record({ ...v, dictation: e.text });
    case "notice":
      return { ...v, notice: e.text };
    case "problem":
      return { ...v, problem: e.problem };
    case "timing":
      return { ...v, timings: [...v.timings, e.timing].slice(-50) };
    case "settings":
      return { ...v, settings: e.settings };
    case "level":
      return v;
  }
}

export const busy = (s: SessionState) => s !== "idle" && s !== "problem";
