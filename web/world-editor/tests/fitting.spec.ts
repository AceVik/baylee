import { expect, test } from "@playwright/test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";

// An actual Rust process and a real GPU or software renderer. Only the
// in-memory draft changes. This test never submits a pack to the save route.
test("inspect residents and fit every silhouette in the local wardrobe", async ({ page }, info) => {
  test.skip(info.project.name !== "local", "Needs the disposable local editor");
  test.setTimeout(180_000);
  const errors: string[] = [];
  let textures = 0;
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("response", (response) => {
    if (response.url().endsWith("/complexion.rgba")) textures++;
    if (/\/(api\/figure|homelands-\w\.png|complexion\.rgba)$/.test(response.url()) && !response.ok())
      errors.push("Vorschau " + response.status());
  });
  const click = (id: string) => page.locator("#" + id).click();
  const figure = page.locator("#figure");
  const ready = async () => {
    await expect(figure).toHaveAttribute("data-preview", /^(ready|fallback)$/);
    // Wait for the next presentation rather than capturing the old buffers.
    await page.evaluate(
      () =>
        new Promise<void>((done) =>
          requestAnimationFrame(() => requestAnimationFrame(() => done())),
        ),
    );
  };
  const capture = async (label: string) => {
    await ready();
    await page.mouse.move(1, 1);
    await page.screenshot({ path: info.outputPath(label + ".png") });
  };
  await page.goto("http://127.0.0.1:28797/");
  await expect(page.locator("#filename")).toContainText("editor-qa.json");
  await click("openWardrobe");
  await capture("mira");
  await click("wardTab-face");
  await capture("mira-face");
  const hardware = (await figure.getAttribute("data-preview")) === "ready";
  if (hardware) {
    const pose = page.locator("#wardPose");
    await expect(pose).toBeEnabled();
    const frame = () => figure.evaluate((node: HTMLCanvasElement) =>
      new Promise<string>((done) => requestAnimationFrame(() => done(node.toDataURL()))));
    await pose.selectOption("still");
    await click("wardIn");
    await click("wardIn");
    await capture("mira-complexion");
    await click("wardCamera");
    const neutral = await frame();
    await pose.selectOption("gesture");
    await expect.poll(async () => neutral === await frame()).toBe(false);
    await pose.selectOption("idle");
    const idle = await frame();
    await expect.poll(async () => idle === await frame()).toBe(false);
    await capture("mira-pose");
  }
  await click("wardTab-looks");
  await click("wardActor-4");
  await capture("sol");
  await click("wardTab-species");
  await click("wardActor-3");
  await page.locator("#wardHomeland summary").click();
  await capture("fen");
  await page.locator("#wardHomeland summary").click();
  await click("wardActor-5");
  await click("wardTab-clothing");
  await capture("arel");
  await page.setViewportSize({ width: 900, height: 680 });
  await capture("arel-compact");
  await page.setViewportSize({ width: 1440, height: 900 });
  await click("wardActor-12");
  await click("wardTab-body");
  const height = page.locator("#wardBody-height");
  const fullness = page.locator("#wardBody-fullness");
  await height.press("Home");
  await fullness.press("Home");
  await capture("bork-klein");
  await figure.screenshot({path: info.outputPath("bork-75.png")});
  await height.press("End");
  await ready();
  await figure.screenshot({path: info.outputPath("bork-125.png")});
  const box = (await fullness.boundingBox())!;
  const y = box.y + box.height / 2;
  await page.mouse.move(box.x + 7, y);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width - 1, y, {steps: 16});
  await page.mouse.up();
  await expect(fullness).toHaveValue("50");
  await capture("bork-gross");
  await figure.screenshot({path: info.outputPath("bork-125-full.png")});
  await click("wardUndo");
  await expect(fullness).toHaveValue("-50");
  await click("wardRedo");
  await expect(fullness).toHaveValue("50");
  await click("wardReset");
  await click("wardTab-colors");
  await capture("bork");
  await click("wardTab-looks");
  await click("wardActor-27");
  await capture("varo");
  const residents = page.locator('[id^="wardActor-"]');
  for (const id of await residents.evaluateAll((els) => els.map((el) => el.id))) {
    await click(id);
    await ready();
    await figure.screenshot({ path: info.outputPath(id + ".png") });
  }

  // Give one NPC a full set, then verify every editor species reaches
  // the mesh endpoint successfully even with a non-default headpiece.
  await click("wardActor-1");
  await click("wardStyle-Cathedral");
  await ready();
  await click("wardTab-species");
  const choices = page.locator('[id^="wardSpecies-"]');
  await expect(choices).toHaveCount(27);
  const seen = new Set<string>();
  for (const id of await choices.evaluateAll((els) => els.map((el) => el.id))) {
    await click(id);
    await ready();
    await expect(page.locator("#" + id)).toHaveAttribute("aria-pressed", "true");
    const species = id.replace("wardSpecies-", "");
    const bytes = await figure.screenshot({ path: info.outputPath(species + ".png") });
    seen.add(createHash("sha256").update(bytes).digest("hex"));
  }
  expect(seen.size).toBe(27);
  await click("wardSpecies-Angel");
  await click("wardTab-looks");
  await capture("sonnenwache");
  const styles = page.locator('[id^="wardStyle-"]');
  await expect(styles).toHaveCount(12);
  for (const id of await styles.evaluateAll((els) => els.map((el) => el.id))) {
    await click(id);
    await ready();
    await expect(page.locator("#" + id)).toHaveAttribute("aria-pressed", "true");
    await figure.screenshot({ path: info.outputPath(id + ".png") });
  }
  await click("wardTab-clothing");
  await page.locator("#wardSlot-head").selectOption("Circlet");
  await ready();
  await click("wardTab-colors");
  await click("ward-dye-Heather");
  await click("ward-trim-Jade");
  await ready();
  await click("wardTab-body");
  await height.press("End");
  await fullness.press("Home");
  await capture("engel-plate");
  await click("wardApply");
  await expect(page.locator("#wardrobe")).toBeHidden();
  const download = page.waitForEvent("download");
  await click("export");
  const file = await (await download).path();
  const pack = JSON.parse(await readFile(file, "utf8"));
  const dressed = pack.town.npcs.find((npc: { id: number }) => npc.id === 1);
  expect(dressed.costume).toMatchObject({
    species: "Angel",
    head: "Circlet",
    dye: "Heather",
    trim: "Jade",
  });
  expect(dressed.appearance).toMatchObject({people: "Human", height: 25, fullness: -50});
  await click("openWardrobe");
  await click("wardActor-1");
  await ready();
  await expect(page.locator("#wardOrigin")).toContainText("Engel");
  await click("wardTab-body");
  await expect(height).toHaveValue("25");
  await expect(fullness).toHaveValue("-50");
  await click("wardTab-clothing");
  await expect(page.locator("#wardSlot-head")).toHaveValue("Circlet");
  await click("wardCancel");
  await click("undo");
  expect(textures).toBe(hardware ? 1 : 0);
  expect(errors).toEqual([]);
});
