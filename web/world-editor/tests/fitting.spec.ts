import { expect, test } from "@playwright/test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";

// An actual Rust process and a real GPU or software renderer. Only the
// in-memory draft changes. This test never submits a pack to the save route.
test("inspect residents and fit every silhouette in the local wardrobe", async ({ page }, info) => {
  test.skip(info.project.name !== "local", "Needs the disposable local editor");
  test.setTimeout(120_000);
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("response", (response) => {
    if (response.url().endsWith("/api/figure") && !response.ok())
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
  await ready();
  await click("wardActor-4");
  await capture("sol");
  await click("wardTab-species");
  await click("wardActor-3");
  await capture("fen");
  await click("wardActor-5");
  await click("wardTab-clothing");
  await capture("arel");
  await click("wardActor-12");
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
  await expect(choices).toHaveCount(23);
  const seen = new Set<string>();
  for (const id of await choices.evaluateAll((els) => els.map((el) => el.id))) {
    await click(id);
    await ready();
    await expect(page.locator("#" + id)).toHaveAttribute("aria-pressed", "true");
    const species = id.replace("wardSpecies-", "");
    const bytes = await figure.screenshot({ path: info.outputPath(species + ".png") });
    seen.add(createHash("sha256").update(bytes).digest("hex"));
  }
  expect(seen.size).toBe(23);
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
  expect(dressed.appearance.people).toBe("Human");
  await click("openWardrobe");
  await click("wardActor-1");
  await ready();
  await expect(page.locator("#wardOrigin")).toContainText("Engel");
  await click("wardTab-clothing");
  await expect(page.locator("#wardSlot-head")).toHaveValue("Circlet");
  await click("wardCancel");
  await click("undo");
  expect(errors).toEqual([]);
});
