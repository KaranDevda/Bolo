import { expect, test } from "vitest";
import { word } from "../companion/words.ts";
import type { SessionState } from "../core/generated/SessionState";
import { blend, isLive, loudness, shapeOf } from "./shape.ts";

const states = Object.keys(word) as SessionState[];

test("every state has its own shape, so colour is never the only sign", () => {
  expect(new Set(states.map((s) => JSON.stringify(shapeOf(s)))).size).toBe(states.length);
});

test("only live sound and thinking need continuous frames", () => {
  expect(states.filter((s) => isLive(s, false))).toEqual(["listening", "thinking", "speaking"]);
  expect(states.filter((s) => isLive(s, true))).toEqual(["listening", "speaking"]);
});

test("the line fills as steps finish", () => {
  const step = (status: "done" | "active" | "waiting") => ({ label: status, status, evidence: null });
  const fill = (...s: Parameters<typeof step>[0][]) => shapeOf("acting", s.map(step)).fill;
  expect([fill("active", "waiting"), fill("done", "active"), fill("done", "done")]).toEqual([0.25, 0.75, 1]);
});

test("silence is flat and speech is not", () => {
  expect(loudness(0)).toBe(0);
  expect(loudness(0.001)).toBe(0);
  expect(loudness(0.05)).toBeGreaterThan(0.5);
  expect(loudness(1)).toBe(1);
});

test("blending ends exactly on the target", () => {
  expect(blend(shapeOf("idle"), shapeOf("problem"), 1)).toEqual(shapeOf("problem"));
});
