import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const visit = async (page: Page, query: Record<string, string>) => {
  await page.goto(`/?${new URLSearchParams({ motion: "reduced", ...query })}`);
  await page.evaluate(() => document.fonts.ready);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
};

for (const theme of ["light", "dark"]) {
  for (const name of ["Home", "Voice", "Settings"]) {
    test(`${name} in ${theme}`, async ({ page }) => {
      await visit(page, { page: name, theme });
      await expect(page).toHaveScreenshot(`${name}-${theme}.png`.toLowerCase());
      expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
    });
  }
  for (const open of [false, true]) {
    test(`companion states in ${theme}, ${open ? "expanded" : "collapsed"}`, async ({ page }) => {
      await visit(page, { page: "Playground", theme });
      // Level zero: a moving level would make every picture different.
      await page.getByLabel("Simulated sound level").fill("0");
      if (open) await page.getByRole("button", { name: "Expand all" }).click();
      await page.setViewportSize({ width: 1400, height: open ? 2700 : 1500 });
      await page.waitForTimeout(400);
      const states = page.locator(".states");
      await expect(states).toHaveScreenshot(`companion-${theme}-${open ? "open" : "closed"}.png`, {
        mask: [page.locator(".approval .quiet")],
      });
      expect((await new AxeBuilder({ page }).include(".states").disableRules(["landmark-unique", "duplicate-id", "duplicate-id-aria"]).analyze()).violations).toEqual([]);
    });
  }
}

test("a turn in progress and a problem on Home", async ({ page }) => {
  for (const state of ["listening", "acting", "speaking", "problem"]) {
    await visit(page, { page: "Home", state });
    await page.waitForTimeout(250);
    await expect(page).toHaveScreenshot(`home-${state}.png`);
  }
});

test("simulated screens always say so", async ({ page }) => {
  for (const name of ["Home", "Voice", "Settings", "Playground"]) {
    await visit(page, { page: name });
    await expect(page.getByRole("note").first()).toContainText(/simulated/i);
  }
});

test("the talk button works by keyboard alone, and letting go ends the turn", async ({ page }) => {
  await visit(page, { page: "Home" });
  const talk = page.getByRole("button", { name: "Hold to talk" });
  for (let i = 0; i < 12 && !(await talk.evaluate((b) => b === document.activeElement)); i++)
    await page.keyboard.press("Tab");
  await expect(talk).toBeFocused();
  await page.keyboard.down("Space");
  await expect(page.getByText("Listening", { exact: true })).toBeVisible();
  await page.keyboard.up("Space");
  await expect(page.getByText("Writing that down", { exact: true })).toBeVisible();
});

test("leaving the window while holding lets go of the microphone", async ({ page }) => {
  await visit(page, { page: "Home" });
  await page.getByRole("button", { name: "Hold to talk" }).focus();
  await page.keyboard.down("Space");
  await expect(page.getByText("Listening", { exact: true })).toBeVisible();
  await page.evaluate(() => window.dispatchEvent(new Event("blur")));
  await expect(page.getByText("Writing that down", { exact: true })).toBeVisible();
});

test("an idle line asks for no frames, even with full motion", async ({ page }) => {
  await page.addInitScript(() => {
    const real = window.requestAnimationFrame.bind(window);
    (window as unknown as { frames: number }).frames = 0;
    window.requestAnimationFrame = (fn) => {
      (window as unknown as { frames: number }).frames++;
      return real(fn);
    };
  });
  await visit(page, { page: "Home", motion: "full" });
  await page.waitForTimeout(600);
  const count = () => page.evaluate(() => (window as unknown as { frames: number }).frames);
  const before = await count();
  await page.waitForTimeout(1000);
  expect((await count()) - before).toBe(0);
});

test("the theme choice repaints everything", async ({ page }) => {
  await visit(page, { page: "Settings" });
  await page.getByLabel("Dark", { exact: true }).check();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await expect(page.locator("body")).toHaveCSS("background-color", "rgb(19, 21, 27)");
});

test("nothing is cut off in a small window or with text twice the size", async ({ page }) => {
  await page.setViewportSize({ width: 640, height: 480 });
  for (const name of ["Home", "Voice", "Settings"]) {
    for (const size of ["100%", "200%"]) {
      await visit(page, { page: name });
      await page.evaluate((s) => void (document.documentElement.style.fontSize = s), size);
      const spill = await page.evaluate(() => {
        const main = document.querySelector("main")!;
        return main.scrollWidth - main.clientWidth;
      });
      expect(spill, `${name} at ${size}`).toBeLessThanOrEqual(0);
    }
  }
});
