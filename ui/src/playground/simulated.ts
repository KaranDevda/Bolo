import { Client } from "../core/client.ts";
import type { SessionState } from "../core/generated/SessionState";
import type { Step } from "../core/generated/Step";
import { initial, type View } from "../core/store.ts";

const local = (provider: string) => ({ provider, model: "simulated", local: true });
const step = (label: string, status: Step["status"], evidence: string | null = null): Step => ({ label, status, evidence });

/** A plausible view for each state, built from nothing real. */
export function scene(state: SessionState): View {
  const open = "Open Notes";
  const steps: Record<string, Step[]> = {
    acting: [step(open, "done"), step("Check that it's in front", "active")],
    paused: [step(open, "done"), step("Check that it's in front", "waiting")],
    speaking: [step(open, "done"), step("Check that it's in front", "done", "Notes is in front")],
  };
  const said = state !== "idle" && state !== "problem";
  const history = [
    { turn: 1, transcript: "Open Nodes", task: null, reply: "Did you mean Notes?" },
  ];
  return {
    ...initial,
    state,
    turn: 2,
    speech: { phase: "ready", stt: local("Simulated listener"), tts: local("Simulated voice") },
    transcript: said ? "Notes kholo" : null,
    settled: state !== "listening",
    task: steps[state] ? { turn: 2, title: open, steps: steps[state] } : null,
    reply: state === "speaking" ? "Notes khul gaya." : null,
    problem:
      state === "problem"
        ? {
            code: "mic_silent",
            message: "The microphone sent complete silence.",
            fix: "Allow it in System Settings, Privacy & Security, Microphone. If it's allowed, check its mute switch.",
          }
        : null,
    history: said ? history : [],
  };
}

export function simulatedClient(state: SessionState): Client {
  const client: Client = new Client(
    {
      talk: () => client.set({ ...scene("listening"), settings: client.get().settings }),
      release: () => client.set({ ...scene("transcribing"), settings: client.get().settings }),
      stop: () => client.set({ ...scene("idle"), settings: client.get().settings }),
      dismiss: () => client.set({ ...scene("idle"), settings: client.get().settings }),
      changeSettings: (settings) => client.receive({ type: "settings", settings }),
      devices: async () => ({
        inputs: [{ id: "sim-in", name: "Simulated microphone", is_default: true }],
        outputs: [{ id: "sim-out", name: "Simulated speaker", is_default: true }],
      }),
      openMicrophoneSettings: () => {},
      showMain: () => {},
      resizeCompanion: () => {},
    },
    { talkKey: "Control Option Space", stopKey: "Control Option Esc", unavailableKeys: [], version: "simulated" },
    true,
  );
  client.set(scene(state));
  return client;
}
