import { test, expect } from "@playwright/test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

import { movingTriangle } from "./figure.ts";

test("wardrobe keeps clothing, anatomy and NPC data separate", async ({ page }, info) => {
  test.skip(info.project.name !== "offline", "This test supplies only local UI fixtures.");
  test.setTimeout(60_000);
  const errors: string[] = [];
  await page.emulateMedia({ reducedMotion: "reduce" });
  page.on("pageerror", (error) => errors.push(error.message));
  const starter = await readFile(
    resolve("../../crates/baylee-world-engine/content/sonnenhain.json"),
    "utf8",
  );
  const original = JSON.parse(starter);
  let stored = starter,
    rendered = 0;
  const source = original.town.npcs[0];
  let observedFace: number[] | undefined;
  let observedAge: number | undefined;
  await page.route("**/*", (route) => {
    const request = route.request();
    const name = new URL(request.url()).pathname.slice(1);
    if (name === "api/pack") {
      if (request.method() === "POST") {
        stored = request.postData()!;
        return route.fulfill({ body: "stored" });
      }
      return route.fulfill({
        json: { source: starter, revision: "original", model: null, name: "tailor.json" },
      });
    }
    if (name === "api/check") return route.fulfill({ body: "checked" });
    if (name === "api/figure") {
      const body = request.postDataJSON();
      expect(request.headers()["x-baylee-editor"]).toBe("1");
      expect(
        Object.keys(body).filter((k) => !["appearance", "costume", "role", "equipped"].includes(k)),
      ).toEqual([]);
      expect(body.role).toBeTruthy();
      expect(body.appearance).toBeTruthy();
      observedFace = body.appearance.sculpt;
      observedAge = body.appearance.age;
      if (body.costume?.species && body.costume.species !== "Base")
        expect(body.appearance.people).toBe("Human");
      rendered++;
      return route.fulfill({ contentType: "application/octet-stream", body: Buffer.from(movingTriangle()) });
    }
    const roots: Record<string, string> = {
      "": "index.html",
      "editor.css": "editor.css",
      "wardrobe.css": "wardrobe.css",
      "homelands-a.png": "../../crates/baylee-client/assets/world/homelands-a.png",
      "homelands-b.png": "../../crates/baylee-client/assets/world/homelands-b.png",
      "homelands-c.png": "homelands-c.png",
      "homelands-d.png": "homelands-d.png",
      "homelands-e.png": "homelands-e.png",
      "AlegreyaSans-Medium.woff2": "../site/fonts/AlegreyaSans-Medium.woff2",
    };
    for (const module of [
      "app",
      "draft",
      "fields",
      "world",
      "map",
      "landscape",
      "labels",
      "armory",
      "balance",
      "construction",
      "wardrobe",
      "emblem",
      "costume",
      "preview",
      "cbor",
    ])
      roots[module + ".js"] = "compiled/" + module + ".js";
    for (const asset of ["vista", "elf", "human", "catfolk", "dwarf", "foxfolk", "riverfolk", "stoneborn", "vampire"])
      roots[asset + ".png"] = "../../crates/baylee-client/assets/world/icons/" + asset + ".png";
    if (!Object.hasOwn(roots, name)) return route.abort();
    return route.fulfill({
      path: resolve(roots[name]),
      headers: {
        "Content-Security-Policy":
          "default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'; object-src 'none'",
      },
    });
  });
  await page.goto("http://127.0.0.1:28796/");
  const click = (id: string) => page.locator("#" + id).click();
  const canvas = page.locator("#figure");
  const ready = async () => expect(canvas).toHaveAttribute("data-preview", /^(ready|fallback)$/);
  const details = page.locator("#details");
  await expect(details.getByLabel("Gesicht").locator("option")).toHaveCount(8);
  await expect(details.getByLabel("Frisur").locator("option")).toHaveCount(10);
  await details.getByLabel("Geschlecht").selectOption("Masculine");
  await details.getByLabel("Bart").selectOption("7");
  await expect(details.getByLabel("Bart")).toHaveValue("7");
  await click("undo");
  await click("undo");
  await expect(details.getByLabel("Bart")).toHaveCount(0);
  await click("fitActor");
  await expect(page.locator("#wardName")).toHaveText(source.name.de);
  await ready();
  await expect(page.locator("#wardPose")).toHaveValue("still");
  await expect(page.locator("#wardStage")).toHaveAttribute("data-sheet", "a");
  const firstView = rendered;
  const homeland = page.locator("#wardHomeland summary");
  await expect(page.locator("#wardStory")).toBeHidden();
  await homeland.click();
  await expect(page.locator("#wardStory")).toBeVisible();
  await expect(page.locator("#wardApply")).toBeDisabled();
  await homeland.click();
  await click("wardLibrary");
  await expect(page.locator("#wardCast")).toBeHidden();
  await click("wardLibrary");
  await click("wardStudio");
  await expect(page.locator("#wardStage")).toHaveAttribute("data-sheet", "studio");
  await click("wardStudio");
  if ((await canvas.getAttribute("data-preview")) === "ready") {
    // Sample the WebGL layer itself. The landscape behind the transparent
    // canvas may still be decoding after a switch out of studio lighting.
    await page.evaluate(async () => { await document.fonts.ready; });
    const frame = () => canvas.evaluate((node: HTMLCanvasElement) =>
      new Promise<string>((done) => requestAnimationFrame(() => done(node.toDataURL()))));
    const still = await frame();
    await page.locator("#wardPose").selectOption("idle");
    await expect.poll(async () => still === await frame()).toBe(false);
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await page.evaluate(() => new Promise(requestAnimationFrame));
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect(page.locator("#wardPose")).toHaveValue("still");
    await expect.poll(async () => still === await frame()).toBe(true);
  }
  expect(rendered).toBe(firstView);
  await page.locator("#wardActor-" + source.id).press("ArrowDown");
  await expect(page.locator("#wardStage")).toHaveAttribute("data-column", "end");
  await expect(page.locator("#wardStage")).toHaveAttribute("data-row", "end");
  await page.locator("#wardActor-2").press("ArrowUp");
  await expect(page.locator("#wardName")).toHaveText(source.name.de);
  await expect(page.locator("#wardTab-body")).toHaveAttribute("aria-pressed", "true");
  const gender = page.locator("#wardBody-gender");
  await expect(gender.locator("option")).toHaveText(["Männlich", "Weiblich"]);
  const initialGender = source.appearance.gender === "Feminine" ? "1" : "0";
  const alternate = initialGender === "1" ? "0" : "1";
  await expect(gender).toHaveValue(initialGender);
  await gender.selectOption(alternate);
  await expect(gender).toHaveValue(alternate);
  const beard = page.locator("#wardBody-beard");
  await expect(beard.locator("option")).toHaveCount(8);
  await beard.selectOption("6");
  await gender.selectOption(initialGender);
  await expect(beard).toHaveCount(0);
  await click("wardUndo");
  await expect(beard).toHaveValue("6");
  await click("wardUndo");
  await click("wardUndo");
  await expect(gender).toHaveValue(initialGender);
  const height = page.locator("#wardBody-height");
  const fullness = page.locator("#wardBody-fullness");
  await height.press("Home");
  await expect(height).toHaveAttribute("aria-valuetext", "75 %");
  await fullness.press("End");
  await expect(fullness).toHaveValue("50");
  await click("wardDefault-fullness");
  await expect(fullness).toHaveValue("0");
  await click("wardUndo");
  await expect(fullness).toHaveValue("50");
  await click("wardTab-face");
  await expect(page.locator("#wardBare")).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator('[data-frame="head"]')).toHaveAttribute("aria-pressed", "true");
  const age = page.getByRole("slider", { name: "Alter", exact: true });
  await expect(age).toHaveAttribute("aria-valuetext", (source.appearance.age ?? 30) + " Jahre");
  await age.press("Home");
  await expect(age).toHaveValue("18");
  await age.press("End");
  await expect.poll(() => observedAge).toBe(80);
  await click("wardDefault-age");
  await expect(age).toHaveValue("30");
  await expect.poll(() => observedAge).toBeUndefined();
  await click("wardUndo");
  await expect(age).toHaveValue("80");
  const width = page.locator("#wardSculpt-0");
  await expect(page.locator(".face-sliders input")).toHaveCount(4);
  await width.press("End");
  await expect(width).toHaveAttribute("aria-valuetext", "+50");
  await click("wardFace-eyes");
  const tilt = page.locator("#wardSculpt-6");
  await tilt.press("Home");
  await expect(tilt).toHaveValue("-50");
  await expect.poll(() => observedFace?.[6]).toBe(-50);
  await click("wardDefault-6");
  await expect(tilt).toHaveValue("0");
  await click("wardUndo");
  await expect(tilt).toHaveValue("-50");
  await click("wardFace-profile");
  await page.locator("#wardSculpt-11").press("ArrowRight");
  const adjusted = [50, 0, 0, 0, 0, 0, -50, 0, 0, 0, 0, 1];
  await expect.poll(() => observedFace).toEqual(adjusted);
  await click("wardFaceReset");
  await expect.poll(() => observedFace).toBeUndefined();
  await expect(age).toHaveValue("30");
  await click("wardUndo");
  await expect(age).toHaveValue("80");
  await expect.poll(() => observedFace).toEqual(adjusted);
  await page.screenshot({ path: info.outputPath("face-detail.png") });
  await page.setViewportSize({ width: 900, height: 680 });
  await page.screenshot({ path: info.outputPath("face-compact.png") });
  for (const id of ["wardTabs", "wardChoices"]) {
    const overflow = await page.locator("#" + id).evaluate((panel) => [
      panel.scrollWidth - panel.clientWidth, panel.scrollHeight - panel.clientHeight,
    ]);
    expect(overflow, id).toEqual([0, 0]);
  }
  await page.setViewportSize({ width: 1440, height: 900 });
  await click("wardTab-species");
  await click("wardSpecies-Owl");
  await click("wardTab-face");
  await expect(page.locator(".face-sliders")).toHaveCount(0);
  await expect(age).toHaveValue("80");
  await expect(page.locator("#wardChoices")).toContainText("gespeichert");
  await click("wardUndo");
  await expect(page.locator("#wardSculpt-11")).toHaveValue("1");
  await click("wardTab-looks");
  await ready();
  console.log("Preview mode", await canvas.getAttribute("data-preview"));
  const before = await canvas.screenshot();
  expect(before.length).toBeGreaterThan(2000);
  await click("wardRight");
  expect(await canvas.screenshot()).not.toEqual(before);
  await page.screenshot({ path: info.outputPath("wardrobe.png") });
  await expect(page.locator(".look-grid button")).toHaveCount(12);
  await click("wardStyle-Cathedral");
  await click("wardChanged");
  await expect(page.locator("#wardRoster button")).toHaveCount(1);
  await click("wardChanged");
  await click("wardTab-species");
  await expect(page.locator(".species-grid button")).toHaveCount(27);
  await expect(page.locator("#wardSpecies-Foxfolk")).toHaveText("Kitsune");
  await expect(page.locator("#wardSpecies-Riverfolk")).toHaveText("Meervolk");
  await expect(page.locator("#wardSpecies-Stoneborn")).toHaveText("Elementar");
  await expect(page.locator("#wardSpecies-Fox")).toHaveText("Fuchs");
  await click("wardSpecies-Angel");
  await expect(page.locator("#wardStage")).toHaveAttribute("data-sheet", "e");
  await expect(homeland).toContainText("Morgenpforte");
  await homeland.click();
  await expect(page.locator("#wardStory")).toContainText("Flügel");
  await homeland.click();
  await ready();
  await page.screenshot({ path: info.outputPath("species.png") });
  await click("wardTab-colors");
  await click("ward-dye-Heather");
  await click("ward-trim-Jade");
  await ready();
  await page.screenshot({ path: info.outputPath("dyes.png") });
  await click("wardTab-clothing");
  await expect(page.locator("#wardBare")).toHaveAttribute("aria-pressed", "false");
  const oldHead = await page.locator("#wardSlot-head").inputValue();
  await click("wardSlot-head-next");
  await expect(page.locator("#wardSlot-head")).not.toHaveValue(oldHead);
  await click("wardSlot-head-prev");
  await expect(page.locator("#wardSlot-head")).toHaveValue(oldHead);
  await page.locator("#wardSlot-head").selectOption("Cowl");
  await click("wardBare");
  await click("wardTab-face");
  await click("wardTab-clothing");
  await expect(page.locator("#wardBare")).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("#wardSlot-head")).toHaveValue("Cowl");
  await click("wardBare");
  await click("wardTab-body");
  await page.locator("#wardBody-face").selectOption({ label: "Sommersprossen" });
  await page.locator("#wardBody-style").selectOption({ label: "Flechtkrone" });
  await click("ward-hair-4");
  await click("wardCopy");
  await page.locator("#wardSearch").fill("#24");
  await click("wardActor-24");
  await click("wardPaste");
  await click("wardTab-clothing");
  await expect(page.locator("#wardSlot-head")).toHaveValue("Cowl");
  await expect(page.locator("#wardStatus")).toContainText("2 Figuren");
  await click("wardReset");
  await expect(page.locator("#wardStatus")).toContainText("1 Figur");
  await click("wardUndo");
  await expect(page.locator("#wardStatus")).toContainText("2 Figuren");
  await click("wardRedo");
  await click("wardUndo");
  await click("wardCompare");
  await expect(page.locator("#wardCompare")).toHaveText("Zum Entwurf");
  await click("wardCompare");
  await page.setViewportSize({ width: 1024, height: 690 });
  await ready();
  await page.screenshot({ path: info.outputPath("tailor-compact.png") });
  await page.route("**/api/check", (route) => route.fulfill({ status: 422, body: "Testfehler" }), {
    times: 1,
  });
  await click("wardApply");
  await expect(page.locator("#wardStatus")).toContainText("Keine Übernahme");
  await expect(page.locator("#undo")).toBeDisabled();
  await click("wardApply");
  await expect(page.locator("#wardrobe")).toBeHidden();
  await expect(page.locator("#details .identity")).toContainText("Engel");
  await click("undo");
  await expect(page.locator("#details .identity")).not.toContainText("Engel");
  await click("redo");
  await click("save");
  await expect(page.locator("#message")).toContainText("Gespeichert");
  const changed = JSON.parse(stored);
  const bell = original.dungeon.npcs.find((n) => n.id === 24);
  const next = changed.dungeon.npcs.find((n) => n.id === 24);
  expect(next.costume).toEqual({ ...changed.town.npcs[0].costume, species: bell.costume.species });
  expect(next.appearance).toEqual(bell.appearance);
  expect(next.equipped).toEqual(bell.equipped);
  expect(changed.town.npcs[0].costume).toMatchObject({
    species: "Angel",
    coat: "Cathedral",
    head: "Cowl",
    dye: "Heather",
    trim: "Jade",
  });
  expect(changed.town.npcs[0].appearance).toMatchObject({
    face: 7, style: 9, hair: 4, height: -25, fullness: 50, sculpt: adjusted, age: 80,
  });
  expect(changed.forest).toEqual(original.forest);
  expect(changed.quests).toEqual(original.quests);
  await click("openWardrobe");
  await click("wardStyle-Hide");
  await page.keyboard.press("Escape");
  await expect(page.locator("#wardrobe")).toBeHidden();
  await expect(page.locator("#filename")).toHaveText("tailor.json");
  expect(rendered).toBeGreaterThan(2);
  expect(errors).toEqual([]);
});
