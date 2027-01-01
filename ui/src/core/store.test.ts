import { expect, test } from "vitest";
import type { CoreEvent } from "./generated/CoreEvent";
import { apply, fromSnapshot, initial } from "./store.ts";

const play = (...events: CoreEvent[]) => events.reduce(apply, initial);
const turn = (n: number, said: string, reply: string): CoreEvent[] => [
  { type: "state", state: "listening", turn: n },
  { type: "transcript", turn: n, text: said, settled: true },
  { type: "reply", turn: n, text: reply },
  { type: "state", state: "idle", turn: n },
];

test("a new turn clears the last one, which stays in the history", () => {
  const v = play(...turn(1, "open finder", "Finder is open."), { type: "state", state: "listening", turn: 2 });
  expect(v).toMatchObject({ transcript: null, reply: null, task: null });
  expect(v.history).toMatchObject([{ turn: 1, transcript: "open finder", reply: "Finder is open." }]);
});

test("a turn with no words leaves no history, and a half-heard one is not a record", () => {
  const v = play(
    { type: "state", state: "listening", turn: 1 },
    { type: "transcript", turn: 1, text: "op", settled: false },
    { type: "state", state: "idle", turn: 1 },
  );
  expect(v.history).toEqual([]);
});

test("history is bounded", () => {
  const v = play(...Array.from({ length: 40 }, (_, i) => turn(i + 1, "x", "y")).flat());
  expect(v.history).toHaveLength(30);
  expect(v.history.at(-1)?.turn).toBe(40);
});

test("a problem lasts until the state moves on", () => {
  const problem = { code: "mic_silent", message: "m", fix: "f" } as const;
  const v = play({ type: "state", state: "problem", turn: 1 }, { type: "problem", problem });
  expect(v.problem).toEqual(problem);
  expect(apply(v, { type: "state", state: "idle", turn: 1 }).problem).toBeNull();
});

test("a window opened mid-session starts with the current turn", () => {
  const v = fromSnapshot({ ...initial, turn: 3, transcript: "open notes", reply: "Notes is open." });
  expect(v.history).toHaveLength(1);
});
