import { expect, test } from "@playwright/test";

test.use({ launchOptions: { args: ["--disable-webgl"] } });

test("turn and frame a resident without WebGL", async ({ page }, info) => {
  test.skip(info.project.name !== "local", "Needs the disposable local editor");
  await page.goto("http://127.0.0.1:28797/");
  await expect(page.locator("#filename")).toContainText("editor-qa.json");
  await page.locator("#openWardrobe").click();
  await page.locator("#wardActor-5").click();
  const canvas = page.locator("#figure");
  await expect(canvas).toHaveAttribute("data-preview", "fallback");
  const full = await canvas.screenshot({ path: info.outputPath("arel.png") });
  await page.locator("#wardRight").click();
  await page.locator('[data-frame="head"]').click();
  await expect.poll(async () => full.equals(await canvas.screenshot())).toBe(false);
  await page.locator("#wardCancel").click();
  await expect(page.locator("#wardrobe")).toBeHidden();
});
