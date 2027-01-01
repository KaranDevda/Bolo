import type { ProblemCode } from "../core/generated/ProblemCode";
import type { SessionState } from "../core/generated/SessionState";
import { busy, type View } from "../core/store.ts";

/** The state in a word or two. */
export const word: Record<SessionState, string> = {
  idle: "Ready",
  listening: "Listening",
  transcribing: "Writing that down",
  thinking: "Working it out",
  speaking: "Speaking",
  acting: "Working",
  needs_approval: "Needs your OK",
  paused: "You have control",
  problem: "Problem",
};

/** Problems in a few words. The full message and the fix are shown beside them. */
const trouble: Record<ProblemCode, string> = {
  speech_starting: "Speech is starting",
  speech_lost: "Speech disconnected",
  speech_failed: "Couldn't write that down",
  speech_timeout: "That took too long",
  mic_unavailable: "Can't open the microphone",
  mic_silent: "The microphone is silent",
};

export const activeStep = (v: View) => v.task?.steps.find((s) => s.status === "active")?.label;
export const dictating = (v: View) => v.settings.mode === "dictation";
/** Every step was seen to work. */
export const verified = (v: View) => !!v.task?.steps.length && v.task.steps.every((s) => s.status === "done");

/** The one line of text beside the headline. */
export function caption(v: View, talkKey: string): string {
  switch (v.state) {
    case "listening":
      return v.transcript ?? (dictating(v) ? "Say what to write" : "Go ahead");
    case "transcribing":
    case "thinking":
      return v.transcript ?? word[v.state];
    case "acting":
      return activeStep(v) ?? word.acting;
    case "speaking":
      return v.reply ?? word.speaking;
    case "needs_approval":
      return "Check the details first";
    case "paused":
      return "Nothing moves until you resume";
    case "problem":
      return v.problem?.message ?? "Something stopped";
    case "idle":
      if (v.speech.phase === "starting") return "Getting speech ready";
      if (v.speech.phase === "lost") return v.speech.detail;
      return v.notice ?? v.reply ?? `Hold ${talkKey} and speak`;
  }
}

/** The word above the caption. Before speech is ready, "Ready" would be untrue. */
export function heading(v: View): string {
  if (v.state === "problem" && v.problem) return trouble[v.problem.code];
  if (v.state === "listening" && dictating(v)) return "Taking dictation";
  if (v.state !== "idle") return word[v.state];
  return { starting: "Starting", ready: word.idle, lost: "Not connected" }[v.speech.phase];
}

export const canTalk = (v: View) => v.speech.phase === "ready";
export const canStop = (v: View) => busy(v.state);
