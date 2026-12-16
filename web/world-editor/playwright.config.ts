import { defineConfig } from "@playwright/test";
import { existsSync } from "node:fs";
const channel = existsSync("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
  ? "chrome"
  : undefined;
export default defineConfig({
  testDir: "./tests",
  testMatch: "**/*.spec.ts",
  workers: 1,
  projects: [
    { name: "offline", outputDir: "./test-results/offline" },
    { name: "local" },
    { name: "portrait", testMatch: "**/portrait.live.ts" },
    { name: "story", testMatch: "**/proposal.live.ts" },
  ],
  use: { browserName: "chromium", channel, viewport: { width: 1440, height: 900 } },
});
