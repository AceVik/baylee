import { expect, test } from "@playwright/test";
import { resolve } from "node:path";
import { triangle } from "./figure.ts";

test.use({ launchOptions: { args: ["--disable-webgl"] } });

test("the software preview recovers after truncated data and renders 32-bit indices", async ({ page }, info) => {
  test.skip(info.project.name !== "offline", "Local mesh fixture only");
  let requests = 0;
  await page.route("**/*", (route) => {
    const path = new URL(route.request().url()).pathname;
    if (path === "/") return route.fulfill({
      contentType: "text/html", body: '<canvas style="width:280px;height:340px"></canvas>',
    });
    if (path === "/preview.js") return route.fulfill({ path: resolve("compiled/preview.js") });
    if (path === "/cbor.js") return route.fulfill({ path: resolve("compiled/cbor.js") });
    if (path !== "/api/figure") return route.abort();
    const bytes = ++requests === 1 ? triangle().slice(0, -1) : triangle(65536);
    return route.fulfill({ contentType: "application/octet-stream", body: Buffer.from(bytes) });
  });
  await page.goto("http://127.0.0.1:28796/");
  const preview = await page.evaluateHandle(async () => {
    const module = "/preview.js";
    const { Preview } = await import(module);
    return new Preview(document.querySelector("canvas"), () => {});
  });
  const canvas = page.locator("canvas");
  await preview.evaluate((p) => p.update({ role: "Villager", appearance: {} }));
  await expect(canvas).toHaveAttribute("data-preview", "error");
  await preview.evaluate((p) => p.update({ role: "Villager", appearance: {} }));
  await expect(canvas).toHaveAttribute("data-preview", "fallback");
  const before = await canvas.screenshot();
  await preview.evaluate((p) => p.rotate(60));
  await expect.poll(async () => before.equals(await canvas.screenshot())).toBe(false);
  expect(requests).toBe(2);
  await preview.evaluate((p) => p.dispose());
});

test("turn and frame a resident without WebGL", async ({ page }, info) => {
  test.skip(info.project.name !== "local", "Needs the disposable local editor");
  await page.goto("http://127.0.0.1:28797/");
  await expect(page.locator("#filename")).toContainText("editor-qa.json");
  await page.locator("#openWardrobe").click();
  await page.locator("#wardActor-5").click();
  const canvas = page.locator("#figure");
  await expect(canvas).toHaveAttribute("data-preview", "fallback");
  await expect(page.locator("#wardPose")).toBeDisabled();
  const full = await canvas.screenshot({ path: info.outputPath("arel.png") });
  await page.locator("#wardRight").click();
  await page.locator('[data-frame="head"]').click();
  await expect.poll(async () => full.equals(await canvas.screenshot())).toBe(false);
  await page.locator("#wardCancel").click();
  await expect(page.locator("#wardrobe")).toBeHidden();
});
