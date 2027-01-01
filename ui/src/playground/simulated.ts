import listed from "../../../adapters/apps.json";
import { Client } from "../core/client.ts";
import type { SessionState } from "../core/generated/SessionState";
import type { Step } from "../core/generated/Step";
import { initial, type View } from "../core/store.ts";

const local = (provider: string) => ({ provider, model: "simulated", local: true });
const step = (label: string, status: Step["status"], evidence: string | null = null): Step => ({ label, status, evidence });

/** The states of the core, and two ways a turn ends well. */
export type Scene = SessionState | "done" | "dictated";

const AT = Date.UTC(2027, 0, 1, 9, 30);

/** A plausible view for each state, built from nothing real. */
export function scene(name: Scene, base: View = initial): View {
  const state = name === "done" || name === "dictated" ? "idle" : name;
  const open = "Open Notes";
  const finished = [step(open, "done"), step("Check that it's in front", "done", "Notes is in front")];
  const steps: Partial<Record<Scene, Step[]>> = {
    acting: [step(open, "done"), step("Check that it's in front", "active")],
    paused: [step(open, "done"), step("Check that it's in front", "waiting")],
    speaking: finished,
    done: finished,
  };
  const said = name !== "idle" && name !== "problem";
  const dictation = name === "dictated" ? "The build is ready, so we can deliver it tomorrow morning." : null;
  const transcript = said ? (dictation ?? "Notes kholo") : null;
  const task = steps[name] ? { turn: 2, title: open, steps: steps[name] } : null;
  const reply = name === "speaking" || name === "done" ? "Notes khul gaya." : null;
  const first = { turn: 1, transcript: "Open Nodes", task: null, reply: "Did you mean Notes?", dictation: null, at: AT };
  return {
    ...initial,
    settings: name === "dictated" ? { ...base.settings, mode: "dictation" } : base.settings,
    state,
    turn: 2,
    speech: { phase: "ready", stt: local("Simulated listener"), tts: local("Simulated voice") },
    transcript,
    settled: state !== "listening",
    task,
    reply,
    dictation,
    problem:
      state === "problem"
        ? {
            code: "mic_silent",
            message: "The microphone sent complete silence.",
            fix: "Allow it in System Settings, Privacy & Security, Microphone. If it's allowed, check its mute switch.",
          }
        : null,
    history: said ? [first, { turn: 2, transcript, task, reply, dictation, at: AT + 60_000 }] : [],
  };
}

export function simulatedClient(start: Scene): Client {
  let timer = 0;
  const show = (name: Scene) => client.set(scene(name, client.get()));
  /** Plays the rest of a made-up turn. */
  const play = (...rest: [Scene, number][]) => {
    clearTimeout(timer);
    const [now, ...later] = rest;
    if (!now) return;
    show(now[0]);
    timer = window.setTimeout(() => play(...later), now[1]);
  };
  const act: [Scene, number][] = [["thinking", 1100], ["acting", 1400], ["speaking", 2000], ["done", 0]];
  const client: Client = new Client(
    {
      talk: () => play(["listening", 0]),
      release: () =>
        client.get().settings.mode === "dictation"
          ? play(["transcribing", 1100], ["dictated", 0])
          : play(["transcribing", 1100], ...act),
      stop: () => play(["idle", 0]),
      dismiss: () => play(["idle", 0]),
      ask: () => play(...act),
      sampleVoice: () => play(["speaking", 1500], ["idle", 0]),
      copyText: (text) => navigator.clipboard.writeText(text),
      apps: async () =>
        listed.map(({ bundleId }, i) => ({ bundleId, installed: i !== 4, running: i % 2 === 1, icon: null })),
      changeSettings: (settings) => client.receive({ type: "settings", settings }),
      devices: async () => ({
        inputs: [{ id: "sim-in", name: "Simulated microphone", is_default: true }],
        outputs: [{ id: "sim-out", name: "Simulated speaker", is_default: true }],
      }),
      openMicrophoneSettings: () => {},
      showMain: () => {},
      resizeCompanion: () => {},
      watchDocked: () => () => {},
    },
    {
      talkKey: "Control Option Space",
      stopKey: "Control Option Esc",
      modeKey: "Control Option M",
      unavailableKeys: [],
      version: "simulated",
    },
    true,
  );
  client.set(scene(start));
  return client;
}
