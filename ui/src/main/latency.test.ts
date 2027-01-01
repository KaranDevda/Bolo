import { expect, test } from "vitest";
import { percentile, stages, summarise } from "./latency.ts";

const turn = (from: number, to: number, synthetic = false) => ({
  turn: 1, stt: "", tts: "", synthetic, marks: { talk_up: from, playback_start: to },
});
const reply = stages.find((s) => s.to === "playback_start")!;

test("synthetic turns are never counted as measurements", () => {
  expect(summarise([turn(0, 700), turn(0, 5, true)], reply)).toEqual({ n: 1, median: 700, p95: 700 });
});
test("no data is shown as no data", () => {
  expect(summarise([], reply)).toEqual({ n: 0, median: null, p95: null });
});
test("percentiles use nearest rank", () => {
  const v = Array.from({ length: 20 }, (_, i) => i + 1);
  expect([percentile(v, 0.5), percentile(v, 0.95)]).toEqual([10, 19]);
});
