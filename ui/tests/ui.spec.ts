import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const visit = async (page: Page, query: Record<string, string>) => {
  await page.goto(`/?${new URLSearchParams({ motion: "reduced", ...query })}`);
  await page.evaluate(() => document.fonts.ready);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
};

for (const theme of ["light", "dark"]) {
  for (const name of ["Home", "Apps", "History", "Voice Studio", "Personal", "Settings"]) {
    test(`${name} in ${theme}`, async ({ page }) => {
      await visit(page, { page: name, theme });
      await expect(page).toHaveScreenshot(`${name}-${theme}.png`.toLowerCase().replace(" ", "-"));
      expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
    });
  }
  for (const open of [false, true]) {
    test(`companion states in ${theme}, ${open ? "expanded" : "collapsed"}`, async ({ page }) => {
      await visit(page, { page: "Playground", theme });
      // Level zero: a moving level would make every picture different.
      await page.getByLabel("Simulated sound level").fill("0");
      if (open) await page.getByRole("button", { name: "Expand all" }).click();
      await page.setViewportSize({ width: 1400, height: open ? 4200 : 2800 });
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
  for (const name of ["Home", "Apps", "History", "Voice Studio", "Personal", "Settings", "Playground"]) {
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
  await visit(page, { page: "Personal" });
  await page.getByLabel("Dark", { exact: true }).check();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await expect(page.locator("body")).toHaveCSS("background-color", "rgb(12, 20, 36)");
});

test("nothing is cut off in a small window or with text twice the size", async ({ page }) => {
  await page.setViewportSize({ width: 640, height: 480 });
  for (const name of ["Home", "Apps", "History", "Voice Studio", "Personal", "Settings"]) {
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

test("the first steps, and a dictation ready to copy", async ({ page }) => {
  await visit(page, { page: "Home", welcome: "1" });
  await expect(page).toHaveScreenshot("home-welcome.png");
  await page.getByRole("button", { name: "Skip" }).click();
  await expect(page.getByText("First steps")).toHaveCount(0);
  await visit(page, { page: "Home", mode: "dictation", state: "dictated" });
  await expect(page).toHaveScreenshot("home-dictated.png");
});

test("dictation is written down, can be edited, and copies what is shown", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await visit(page, { page: "Home" });
  await page.getByRole("radio", { name: "Dictation" }).check();
  await page.getByRole("button", { name: "Hold to talk" }).focus();
  await page.keyboard.down("Space");
  await expect(page.getByText("Taking dictation", { exact: true })).toBeVisible();
  await page.keyboard.up("Space");
  await page.getByLabel("Dictated text").fill("नमस्ते, Maya");
  await page.getByRole("button", { name: "Copy" }).click();
  await expect(page.getByRole("button", { name: "Copied" })).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe("नमस्ते, Maya");
});

test("a typed request is sent once and shows what came of it", async ({ page }) => {
  await visit(page, { page: "Home" });
  await expect(page.getByRole("button", { name: "Send" })).toBeDisabled();
  await page.getByLabel("Type a request").fill("open Notes");
  await page.keyboard.press("Enter");
  await expect(page.getByLabel("Type a request")).toHaveValue("");
  await expect(page.getByText("Notes is in front")).toBeVisible();
});

test("an app can be refused, and one that is missing cannot be tested", async ({ page }) => {
  await visit(page, { page: "Apps" });
  const allowed = page.getByRole("listitem").filter({ hasText: "Google Chrome" }).getByRole("switch");
  await expect(allowed).toBeChecked();
  await allowed.click();
  await expect(allowed).not.toBeChecked();
  const missing = page.getByRole("listitem").filter({ hasText: "Not installed" });
  await expect(missing.getByRole("button", { name: "Test it" })).toBeDisabled();
});

test("history can be searched", async ({ page }) => {
  await visit(page, { page: "History", state: "done" });
  await page.getByLabel("Search history").fill("nodes");
  await expect(page.locator(".log > li")).toHaveCount(1);
  await page.getByLabel("Search history").fill("zzz");
  await expect(page.getByText("Nothing matches")).toBeVisible();
});

test("the live sample runs a whole turn and then shrinks", async ({ page }) => {
  await visit(page, { page: "Playground" });
  const sample = page.getByLabel("Try it").getByLabel("Companion");
  await sample.getByRole("button", { name: "Show less" }).click();
  await expect(sample).toHaveAttribute("data-small", "true");
  await sample.getByRole("button", { name: "Show more" }).click();
  await sample.getByRole("button", { name: "Hold to talk" }).focus();
  await page.keyboard.down("Space");
  await expect(sample).toHaveAttribute("data-state", "listening");
  await page.keyboard.up("Space");
  await expect(sample).toHaveAttribute("data-state", "speaking", { timeout: 8000 });
  await sample.getByRole("button", { name: "Stop" }).click();
  await expect(sample).toHaveAttribute("data-state", "idle");
});

test("result cards send only what is on show, never mid-edit", async ({ page }) => {
  await visit(page, { page: "Playground", motion: "reduced" });
  const card = page.getByRole("region", { name: "To Asha Rao" });
  await card.getByRole("button", { name: "Edit" }).click();
  await expect(card.getByRole("button", { name: "Approve and send" })).toBeDisabled();
  await card.getByLabel("Message").fill("On my way");
  await card.getByRole("button", { name: "Done" }).click();
  await card.getByRole("button", { name: "Approve and send" }).click();
  await expect(page.getByText("send “On my way” to Asha Rao. Nothing was sent.")).toBeVisible();
  await expect(page.locator(".gallery")).toHaveScreenshot("cards.png");
  expect((await new AxeBuilder({ page }).include(".gallery").analyze()).violations).toEqual([]);
});
