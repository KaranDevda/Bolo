import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "tests",
  snapshotPathTemplate: "tests/shots/{arg}{ext}",
  fullyParallel: true,
  workers: 4,
  // A pinned browser, so that pictures change only when the design does. The app itself runs in
  // WebKit, so a person still checks the real window.
  use: { actionTimeout: 5_000, baseURL: "http://localhost:1420", viewport: { width: 1280, height: 860 } },
  expect: { toHaveScreenshot: { maxDiffPixelRatio: 0.01 } },
  webServer: { command: "pnpm dev", url: "http://localhost:1420", reuseExistingServer: true },
});
