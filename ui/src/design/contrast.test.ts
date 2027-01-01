import { readFileSync } from "node:fs";
import { expect, test } from "vitest";

const css = readFileSync(new URL("./tokens.css", import.meta.url), "utf8");
const block = (selector: string) => {
  const body = css.split(`${selector} {`)[1]!.split("}")[0]!;
  return Object.fromEntries([...body.matchAll(/--([\w-]+): (#[0-9a-f]{6});/g)].map((m) => [m[1], m[2]]));
};
const themes = { light: block(":root"), dark: block(':root[data-theme="dark"]') };

function luminance(hex: string) {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
}
function ratio(a: string, b: string) {
  const [hi, lo] = [luminance(a), luminance(b)].toSorted((x, y) => y - x);
  return (hi! + 0.05) / (lo! + 0.05);
}

const text = [
  ["ink", "canvas"], ["ink", "surface"], ["ink", "line"], ["ink", "coral-soft"],
  ["ink-2", "canvas"], ["ink-2", "surface"], ["ink-2", "tint"], ["ink-2", "line"],
  ["ink", "sky-1"], ["ink-2", "sky-1"], ["ink-2", "sky-2"], ["ink-2", "blush"], ["ink", "lilac"],
  ["lilac-ink", "lilac"], ["on-signal", "signal-hi"],
  ["signal", "canvas"], ["signal", "surface"], ["on-signal", "signal"],
  ["mint-ink", "mint"], ["mint-ink", "surface"], ["mint-ink", "canvas"],
  ["coral-ink", "coral-soft"], ["coral-ink", "surface"], ["coral-ink", "canvas"],
] as const;
/** Borders that are the only sign of a control, and the strokes of the line. */
const shapes = [["edge", "canvas"], ["edge", "surface"], ["you-1", "tint"], ["you-2", "tint"], ["it-1", "tint"], ["it-2", "tint"]] as const;

for (const [name, theme] of Object.entries(themes)) {
  test.each(text)(`${name}: %s on %s is readable`, (a, b) => {
    expect(ratio(theme[a]!, theme[b]!)).toBeGreaterThanOrEqual(4.5);
  });
  test.each(shapes)(`${name}: %s on %s is visible`, (a, b) => {
    expect(ratio(theme[a]!, theme[b]!)).toBeGreaterThanOrEqual(3);
  });
}
