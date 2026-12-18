import { defineConfig } from "@playwright/test";
import { existsSync } from "node:fs";
const channel = existsSync("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
  ? "chrome"
  : undefined;
// A local validation rebuilds the navigation graph for all twelve regions.
// Allow for a busy development machine when exercising the actual worker.
const workerChecks = { timeout: 120_000, expect: { timeout: 20_000 } };
export default defineConfig({
  testDir: "./tests",
  testMatch: "**/*.spec.ts",
  workers: 1,
  projects: [
    { name: "offline", outputDir: "./test-results/offline" },
    { name: "local", ...workerChecks },
    { name: "portrait", testMatch: "**/portrait.live.ts", ...workerChecks },
    { name: "story", testMatch: "**/proposal.live.ts" },
  ],
  use: { browserName: "chromium", channel, viewport: { width: 1440, height: 900 } },
});
