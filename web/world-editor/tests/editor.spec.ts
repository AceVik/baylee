import { test, expect, type Route } from "@playwright/test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { templates } from "../compiled/world.js";
import { cbor, decodePacket, encodePacket } from "../compiled/cbor.js";
import { movingTriangle, triangle } from "./figure.ts";

function offlineAsset(route: Route, path: string) {
  const assets = "../../crates/baylee-client/assets/world/icons/";
  const roots: Record<string, string> = {
    "": "index.html",
    "editor.css": "editor.css",
    "wardrobe.css": "wardrobe.css",
    "regions.png": "../../crates/baylee-client/assets/world/regions.png",
    "highlands.png": "../../crates/baylee-client/assets/world/highlands.png",
  };
  for (const module of [
    "app", "draft", "fields", "world", "map", "landscape", "labels", "armory", "balance", "construction",
    "wardrobe", "emblem", "costume", "preview", "cbor",
  ])
    roots[module + ".js"] = "compiled/" + module + ".js";
  for (const file of [
    "vista", "elf", "human", "catfolk", "dwarf", "foxfolk", "riverfolk", "stoneborn", "vampire",
    ...templates.map((item) => item.toLowerCase()),
  ])
    roots[file + ".png"] = assets + file + ".png";
  if (!Object.hasOwn(roots, path)) return route.abort();
  return route.fulfill({
    path: resolve(roots[path]),
    headers: {
      "Content-Security-Policy":
        "default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'; object-src 'none'",
    },
  });
}

test("inspect linked gates, navigate twelve regions and undo legacy imports", async ({ page }, info) => {
  const live = info.project.name === "local";
  const base = live ? "http://127.0.0.1:28797/" : "http://127.0.0.1:28796/";
  const root = resolve("../../crates/baylee-world-engine/content");
  const legacy = await readFile(resolve(root, "sonnenhain.json"));
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const original = ["meadow", "fen", "ridge", "capital", "harbor"];
  const highlands = ["frost", "gorge", "bloom", "summit"];
  const regions = [...original, ...highlands];
  const previous = JSON.parse(legacy.toString());
  previous.version = 3;
  for (const zone of original)
    previous[zone] = JSON.parse(await readFile(resolve(root, zone + ".json"), "utf8"));
  previous.town.exits.push({ at: { x: 210, z: 10 }, edge: { x: 235, z: 10 }, to: "Meadow" });
  previous.forest.exits.push({ at: { x: 210, z: 65 }, edge: { x: 235, z: 65 }, to: "Fen" });
  if (!live) {
    // The local suite exercises the complete Rust-built world. This offline
    // fixture only needs the new districts and their roads.
    const world = structuredClone(previous);
    world.version = 4;
    for (const zone of highlands)
      world[zone] = JSON.parse(await readFile(resolve(root, zone + ".json"), "utf8"));
    for (const zone of ["forest", "meadow", "fen", "ridge"]) {
      for (const { at, edge } of world[zone].exits) {
        const axis = at.x === edge.x ? "z" : "x";
        edge[axis] += Math.sign(edge[axis]) * 240;
      }
    }
    world.ridge.exits.push(
      { at: { x: 0, z: -450 }, edge: { x: 0, z: -475 }, to: "Frost" },
      { at: { x: 450, z: 0 }, edge: { x: 475, z: 0 }, to: "Bloom" },
    );
    world.capital.exits.push({ at: { x: 210, z: 0 }, edge: { x: 235, z: 0 }, to: "Summit" });
    const source = JSON.stringify(world);
    await page.route("**/*", (route) => {
      const path = new URL(route.request().url()).pathname.slice(1);
      if (path === "api/pack") return route.fulfill({
        json: { source, revision: "new", name: "editor-qa.json" },
      });
      if (path === "api/check") return route.fulfill({ body: "ok" });
      if (path === "api/figure") return route.fulfill({
        contentType: "application/octet-stream", body: Buffer.from(movingTriangle()),
      });
      return offlineAsset(route, path);
    });
  }
  await page.goto(base);
  await expect(page.locator("#message")).toContainText("Paket gültig");
  await expect(page.locator("#filename")).toContainText("editor-qa.json");
  const tabs = page.locator("#regions button:visible");
  await expect(tabs).toHaveCount(12);
  for (const width of [860, 1179, 1180, 1399, 1400, 1440, 1600, 2149, 2150, 1280]) {
    await page.setViewportSize({ width, height: 720 });
    const overflow = await page.evaluate(() => {
      const header = document.querySelector("body > header")!;
      return [...header.querySelectorAll("button")].filter((b) => {
        const rect = b.getBoundingClientRect();
        return b.scrollWidth > b.clientWidth + 1 || rect.top < 0 ||
          rect.bottom > header.getBoundingClientRect().bottom + 1 ||
          rect.x < 0 || rect.right > innerWidth || rect.height < 30;
      }).map((node) => node.id);
    });
    expect(overflow, String(width)).toEqual([]);
  }
  const pictures = new Set<string>();
  const sheet = page.waitForResponse(base + "regions.png");
  const highlandSheet = page.waitForResponse(base + "highlands.png");
  for (const zone of regions) {
    const tab = page.locator("#" + zone);
    await tab.click();
    await expect(tab).toHaveAttribute("aria-current", "location");
    await expect(page.locator("#regionTitle")).toHaveText((await tab.getAttribute("aria-label"))!);
    if (zone === "meadow") expect((await sheet).ok()).toBe(true);
    if (zone === "frost") expect((await highlandSheet).ok()).toBe(true);
    await page.evaluate(() => new Promise(requestAnimationFrame));
    pictures.add(await page.locator("#atlas").evaluate((canvas: HTMLCanvasElement) =>
      canvas.toDataURL("image/jpeg", .5)));
    await page.screenshot({ path: info.outputPath(zone + ".png"), animations: "disabled" });
  }
  expect(pictures.size).toBe(regions.length);
  await page.locator("#frost").click();
  // On a narrow map the spawn and the crossing are each within the hit
  // radius of the actual gate. The cursor is closest to the gate itself.
  await page.setViewportSize({ width: 860, height: 720 });
  const narrow = await page.locator("#atlas").boundingBox();
  const narrowUnit = (Math.min(narrow!.width, narrow!.height) - 48) / 960;
  await page.locator("#atlas").click({ position: {
    x: narrow!.width / 2, y: narrow!.height / 2 + 450 * narrowUnit,
  } });
  await expect(page.locator("#details h2")).toContainText("Glutkamm");
  await page.locator("#oppositeGate").click();
  await page.setViewportSize({ width: 1280, height: 720 });
  await expect(page.locator("#ridge")).toHaveAttribute("aria-current", "location");
  await expect(page.locator("#details")).toContainText("Fußweg");
  await expect(page.locator("#oppositeGate")).toHaveText("Rückweg öffnen →");
  const x = page.getByLabel("X · dm", { exact: true }).first();
  const z = page.getByLabel("Z · dm", { exact: true });
  await expect(x).toHaveAttribute("max", "480");
  await expect(z.first()).toHaveValue("-450");
  await expect(z.last()).toHaveValue("-475");
  const bounds = await page.locator("#atlas").boundingBox();
  const unit = (Math.min(bounds!.width, bounds!.height) - 48) / 960;
  const centerX = bounds!.x + bounds!.width / 2, centerZ = bounds!.y + bounds!.height / 2;
  await page.mouse.move(centerX, centerZ - 450 * unit);
  await page.mouse.down();
  await page.mouse.move(centerX + 360 * unit, centerZ - 420 * unit, { steps: 4 });
  await page.mouse.up();
  const moved = Number(await x.inputValue());
  expect(Math.abs(moved - 360)).toBeLessThan(4);
  await page.keyboard.press("ArrowRight");
  await expect(x).toHaveValue(String(moved + 1));
  await page.locator("#undo").click();
  await page.locator("#undo").click();
  await expect(x).toHaveValue("0");
  await page.locator("#harbor").click();
  await page.locator("#objects").click();
  await page.locator("#catalog .entry").filter({ hasText: "Oberstadt" }).click();
  await page.locator("#oppositeGate").click();
  await expect(page.locator("#capital")).toHaveAttribute("aria-current", "location");
  await expect(page.locator("#details h2")).toContainText("Hafenviertel");
  await expect(x).toHaveAttribute("max", "240");
  await expect(page.locator("#oppositeGate")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.locator("#harbor")).toHaveAttribute("aria-current", "location");
  await expect(page.locator("#undo")).toBeDisabled();
  await page.locator("#capital").click();
  await page.locator("#fitActor").click();
  await page.locator("#wardTab-looks").click();
  await page.locator("#wardStyle-Hide").click();
  await page.locator("#wardApply").click();
  await expect(page.locator("#wardrobe")).toBeHidden();
  await page.locator("#harbor").click();
  await page.getByLabel("Name · DE").click();
  await page.getByLabel("Name · DE").fill("Gast am Anleger");
  await page.locator("#check").click();
  await expect(page.locator("#message")).toContainText("Paket gültig");
  await page.locator("#file").setInputFiles({
    name: "v3.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(previous)),
  });
  await expect(tabs).toHaveCount(8);
  await page.locator("#ridge").click();
  await expect(x).toHaveAttribute("min", "-240");
  await page.locator("#file").setInputFiles({
    name: "legacy.json", mimeType: "application/json", buffer: legacy,
  });
  await expect(tabs).toHaveCount(3);
  await page.locator("#undo").click();
  await expect(tabs).toHaveCount(8);
  await page.locator("#undo").click();
  await expect(tabs).toHaveCount(12);
  await expect(page.getByLabel("Name · DE")).toHaveValue("Gast am Anleger");
  expect(errors).toEqual([]);
});

test("one read-only travel portal follows the validated spawn without changing the saved schema", async ({ page }, info) => {
  const live = info.project.name === "local";
  const base = live ? "http://127.0.0.1:28797/" : "http://127.0.0.1:28796/";
  if (!live) {
    const source = await readFile(resolve("../../crates/baylee-world-engine/content/sonnenhain.json"), "utf8");
    await page.route("**/*", (route) => {
      const request = route.request();
      const path = new URL(request.url()).pathname.slice(1);
      if (path === "api/pack") return route.fulfill({
        json: { source, revision: "start", name: "travel.json" },
      });
      if (path === "api/check") {
        expect(request.headers()["x-baylee-preview"]).toBe("waypoints");
        expect(request.headers().accept).toBe(cbor);
        const draft = request.postDataJSON();
        expect(draft).not.toHaveProperty("waypoints");
        expect(draft.town).not.toHaveProperty("portal");
        const waypoints = [
          ["Town", { x: draft.town.spawn.x + 18, z: draft.town.spawn.z }],
          ["Forest", draft.forest.spawn], ["Dungeon", draft.dungeon.spawn],
        ];
        return route.fulfill({ contentType: cbor, body: Buffer.from(encodePacket({ digest: "x", waypoints })) });
      }
      return offlineAsset(route, path);
    });
  }
  const initial = page.waitForResponse(base + "api/check");
  await page.goto(base);
  const data = decodePacket(await (await initial).body()) as { waypoints: [string, { x: number; z: number }][] };
  expect(data.waypoints).toHaveLength(live ? 12 : 3);
  const town = data.waypoints.find(([key]) => key === "Town")![1];
  const position = "X " + town.x + " · Z " + town.z + " dm";
  await page.locator("#objects").click();
  const entry = page.locator("#catalog .entry").filter({ hasText: "Regionsportal" });
  await expect(entry).toHaveCount(1);
  await entry.click();
  await expect(page.locator("#details")).toContainText("bereits besuchte Regionen");
  await expect(page.locator("#portalPosition")).toHaveText(position);
  await expect(page.locator("#details input, #details button")).toHaveCount(0);
  await page.keyboard.press("Delete");
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("#undo")).toBeDisabled();
  await page.locator("#catalog .entry").filter({ hasText: "Startpunkt" }).click();
  const canvas = page.locator("#atlas");
  const box = (await canvas.boundingBox())!;
  const scale = (Math.min(box.width, box.height) - 48) / 480;
  await canvas.click({ position: { x: box.width / 2 + town.x * scale, y: box.height / 2 + town.z * scale } });
  await expect(page.locator("#details h2")).toHaveText("Regionsportal");
  await page.screenshot({path: info.outputPath("portal.png"), animations: "disabled"});
  if (!live) {
    await page.locator("#catalog .entry").filter({ hasText: "Startpunkt" }).click();
    await page.getByLabel("X · dm", { exact: true }).fill("30");
    await expect(page.locator("#portalPosition")).toContainText("X 48 ·");
    await page.locator("#undo").click();
    await expect(page.locator("#portalPosition")).toHaveText(position);
  }
});

test("map updates coalesce and native dialogs survive fast navigation and reduced motion", async ({ page }, info) => {
  test.skip(info.project.name !== "offline");
  await page.emulateMedia({ reducedMotion: "no-preference" });
  const source = await readFile(
    resolve("../../crates/baylee-world-engine/content/sonnenhain.json"), "utf8",
  );
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/*", (route) => {
    const path = new URL(route.request().url()).pathname.slice(1);
    if (path === "api/pack") return route.fulfill({
      json: { source, revision: "original", model: null, name: "motion.json" },
    });
    if (path === "api/check") return route.fulfill({ body: "ok" });
    if (path === "api/figure") return route.fulfill({
      contentType: "application/octet-stream", body: Buffer.from(movingTriangle()),
    });
    return offlineAsset(route, path);
  });
  await page.goto("http://127.0.0.1:28796/");
  await expect(page.locator("#message")).toContainText("Paket gültig");
  const burst = await page.locator("#atlas").evaluate(async (canvas: HTMLCanvasElement) => {
    await new Promise(requestAnimationFrame);
    const context = canvas.getContext("2d")!;
    let paints = 0, resizes = 0;
    const clear = context.clearRect;
    context.clearRect = (...args) => { paints++; clear.apply(context, args); };
    const changes = new MutationObserver((records) => { resizes += records.length; });
    changes.observe(canvas, { attributes: true, attributeFilter: ["width", "height"] });
    for (let i = 0; i < 16; i++) document.getElementById("in")!.click();
    const immediate = paints;
    await new Promise(requestAnimationFrame);
    context.clearRect = clear;
    resizes += changes.takeRecords().length;
    changes.disconnect();
    return { immediate, paints, resizes };
  });
  expect(burst).toEqual({ immediate: 0, paints: 1, resizes: 0 });
  await expect(page.locator("#fit")).toHaveText("800 %");
  const dialog = page.locator("#wardrobe");
  const canvas = page.locator("#figure");
  const ready = () => expect(canvas).toHaveAttribute("data-preview", /^(ready|fallback)$/);
  await page.locator("#openWardrobe").click();
  await ready();
  await expect(dialog).toHaveCSS("animation-name", "editor-enter");
  const switchTab = () => page.evaluate(() => {
    for (const id of ["wardTab-clothing", "wardTab-body", "wardTab-colors"])
      document.getElementById(id)!.click();
    return document.getElementById("wardChoices")!.getAnimations()
      .filter((a) => a.id === "editor-panel" && a.playState === "running").length;
  });
  expect(await switchTab()).toBe(1);
  const exit = await dialog.evaluate(async (panel: HTMLDialogElement) => {
    await Promise.allSettled(panel.getAnimations().map((a) => a.finished));
    const layout = getComputedStyle(panel).gridTemplateRows;
    panel.close();
    const immediate = !panel.open && document.activeElement?.id === "openWardrobe";
    const supported = CSS.supports("overlay", "auto") && CSS.supports("transition-behavior", "allow-discrete");
    const fading = panel.getAnimations().some((a) =>
      "transitionProperty" in a && a.transitionProperty === "opacity");
    const stable = getComputedStyle(panel).gridTemplateRows === layout;
    document.getElementById("openWardrobe")!.click();
    return { immediate, supported, fading, stable };
  });
  expect(exit.immediate).toBe(true);
  if (exit.supported) expect(exit.fading && exit.stable).toBe(true);
  await ready();
  if ((await canvas.getAttribute("data-preview")) === "ready") {
    const suspended = await canvas.evaluate(async (node: HTMLCanvasElement) => {
      // Simulate a hidden tab while leaving the test clock active. A
      // resumed preview must start on the same animation sample.
      Object.defineProperty(document, "hidden", { configurable: true, value: true });
      document.dispatchEvent(new Event("visibilitychange"));
      const before = node.toDataURL();
      await new Promise((resolve) => setTimeout(resolve, 125));
      const still = before === node.toDataURL();
      Reflect.deleteProperty(document, "hidden");
      document.dispatchEvent(new Event("visibilitychange"));
      await new Promise(requestAnimationFrame);
      return { still, resumed: before === node.toDataURL() };
    });
    expect(suspended).toEqual({ still: true, resumed: true });
  }
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(dialog).toHaveCSS("animation-name", "none");
  await expect(page.locator("#wardPose")).toHaveValue("still");
  expect(await switchTab()).toBe(0);
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(canvas).toHaveAttribute("width", "1");
  await expect(page.locator("#openWardrobe")).toBeFocused();
  expect(errors).toEqual([]);
});

test("balance compares playable peoples and optional loot overrides round-trip through the draft", async ({ page }, info) => {
  test.skip(info.project.name !== "offline");
  const source = await readFile(
    resolve("../../crates/baylee-world-engine/content/sonnenhain.json"),
    "utf8",
  );
  const peoples = ["Human", "Catfolk", "Elf", "Dwarf", "Foxfolk", "Riverfolk", "Vampire"];
  const levels = Array.from({ length: 50 }, (_, index) => ({
    level: index + 1, xp: index * 100, free_points: index, talent_points: index,
    profiles: peoples.map((people) => ({
      people, attributes: [2, 3, 4, 5, 6, 7, 8, 9], life: 4, life_with_max_gear: 5, regen_tenths: 13,
    })),
  }));
  const base = { max_rank: 1, focus_cost: 0, prerequisite: null, second_parent: null, discounts: null, effects: {} };
  const balance = {
    attributes: ["Vitality", "Constitution", "Intelligence", "Willpower", "Perception", "Luck", "Charisma", "Dexterity"],
    levels,
    mastery_limit: 2,
    focus_limit: 6,
    rune_limit: 3,
    trees: [
      { tree: "Survival", socket: "SurvivalSocket", nodes: [
        { ...base, talent: "Hardy", max_rank: 2, effects: { max_life: 1 } },
        { ...base, talent: "SurvivalSocket", prerequisite: "Hardy" },
        { ...base, talent: "Endurance" },
        { ...base, talent: "Kinship", prerequisite: "Endurance", second_parent: "Pack" },
        { ...base, talent: "Lifebloom" },
        { ...base, talent: "Bulwark" },
        { ...base, talent: "Immortal", prerequisite: "Lifebloom", second_parent: "Bulwark",
          discounts: "SecondChance", effects: { regen_tenths: 3 } },
      ], runes: [
        { rune: "Heart", affinity: "Survival", effects: { regen_tenths: 5 } },
        { rune: "Ember", affinity: null, effects: { xp_percent: 5 } },
      ] },
      { tree: "Summoning", socket: "SummoningSocket", nodes: [{ ...base, talent: "Pack" }], runes: [] },
      { tree: "Mysticism", socket: "MysticSocket", nodes: [{ ...base, talent: "SecondChance", focus_cost: 2 }], runes: [] },
    ],
    tradition_level: 15,
    traditions: [["Human", { xp_percent: 10 }]],
    tiers: [{ tier: 0, level: 1, xp: 45, risk: 1 }],
    quest_xp: 50,
  };
  await page.route("**/*", (route) => {
    const request = route.request();
    const path = new URL(request.url()).pathname.slice(1);
    if (path === "api/pack") return route.fulfill({ json: { source, revision: "start", name: "test.json" } });
    if (path === "api/check") return route.fulfill({ body: "valid" });
    if (path === "api/balance") {
      expect(request.method()).toBe("GET");
      expect(request.headers().accept).toBe(cbor);
      return route.fulfill({ contentType: cbor, body: Buffer.from(encodePacket(balance)) });
    }
    return offlineAsset(route, path);
  });
  await page.goto("http://127.0.0.1:28796/");
  await page.getByRole("button", { name: "RPG-Balance", exact: true }).click();
  const compare = page.getByRole("table", { name: "Völkervergleich" });
  await expect(compare.getByRole("columnheader")).toHaveCount(8);
  await expect(compare.getByRole("rowheader", { name: "Geschicklichkeit" })).toBeVisible();
  const limits = page.locator(".deck-limits");
  await expect(limits).toHaveText("6 Fokus · bis zu 3 Runen pro Deck");
  await expect(page.locator(".balance-summary:not(.deck-limits)")).toContainText("0 Talentpunkte");
  await page.getByRole("slider", { name: "Stufe" }).press("End");
  await expect(page.locator(".balance-summary:not(.deck-limits)")).toContainText("49 Talentpunkte");
  await expect(limits).toHaveText("6 Fokus · bis zu 3 Runen pro Deck");
  await expect(page.locator("#balanceBody")).toContainText("genügt Rang 1");
  await expect(page.locator("#balanceBody")).toContainText("bis zu 2 Meisterschaften");
  await page.locator("summary").filter({ hasText: /^Überleben$/ }).click();
  const school = page.getByRole("table", { name: "Überleben", exact: true });
  await expect(school).toContainText("+1 Maximales Leben");
  await expect(school.getByRole("columnheader", { name: "Ab Stufe" })).toHaveCount(0);
  await expect(school.getByRole("row", { name: /Runensockel/ })).toContainText("Eine Rune in diesem Sockel je Deck");
  const runes = page.getByRole("table", { name: "Runen · Überleben" });
  await expect(runes.getByRole("row", { name: /Herz/ })).toContainText("Resonanz · +0,5 Regeneration");
  await expect(runes.getByRole("row", { name: /Glut/ })).toContainText("Neutral");
  const bridge = school.getByRole("row", { name: /Brückentalent/ });
  await expect(bridge).toContainText("Ausdauer + Beschwörung · Rudelinstinkt");
  await bridge.getByRole("button", { name: /Rudelinstinkt/ }).click();
  await expect(page.getByRole("row", { name: /^Rudelinstinkt/ })).toBeFocused();
  const mastery = school.getByRole("row", { name: /Meisterschaft/ });
  await expect(mastery).toContainText("Lebensblüte + Bollwerk");
  await expect(mastery).toContainText("−1 Fokus für Mystik · Zweite Chance");
  await mastery.getByRole("button", { name: /Zweite Chance/ }).click();
  await expect(page.getByRole("row", { name: /^Zweite Chance/ })).toBeFocused();
  await page.getByText("Gegner und Aufträge", { exact: true }).click();
  const encounter = page.getByRole("table", { name: "Basiswerte nach Schwierigkeit" });
  await expect(encounter.getByRole("columnheader", { name: "Gegnerstufe" })).toBeVisible();
  await expect(encounter.getByRole("row", { name: /Standard/ }).getByRole("cell").first())
    .toHaveText("1");
  await page.getByRole("button", { name: "RPG-Balance schließen" }).click();
  await expect(page.locator("#undo")).toBeDisabled();

  await page.locator("#forest").click();
  await page.locator("#catalog .entry").filter({ hasText: /#7\b/ }).click();
  const xp = page.getByLabel("Sieg · Basis-EP");
  const risk = page.getByLabel("Niederlage · Lebensverlust");
  await expect(xp).toHaveValue("");
  await expect(risk).toHaveValue("");
  await xp.fill("0");
  await risk.fill("17");
  const authored = page.waitForRequest((req) => req.url().endsWith("/api/check") &&
    req.postDataJSON().forest.loot[0].risk === 17);
  await page.locator("#check").click();
  expect((await authored).postDataJSON().forest.loot[0]).toMatchObject({ xp: 0, risk: 17 });
  await risk.fill("");
  const cleared = page.waitForRequest((req) => req.url().endsWith("/api/check") &&
    !Object.hasOwn(req.postDataJSON().forest.loot[0], "risk"));
  await page.locator("#check").click();
  expect((await cleared).postDataJSON().forest.loot[0]).toMatchObject({ xp: 0 });

  const enemyLevel = page.getByLabel("Gegner · Stufe");
  const life = page.getByLabel("Gegner · Startleben");
  const opening = page.getByLabel("Gegner · Startvorteil");
  await expect(enemyLevel).toHaveValue("1");
  await expect(life).toHaveValue("");
  await expect(opening).toHaveValue("");
  await expect(opening.locator("option")).toHaveCount(7);
  await enemyLevel.fill("42");
  await life.fill("30");
  await opening.selectOption("Insight");
  const advantage = page.waitForRequest((req) => req.url().endsWith("/api/check") &&
    req.postDataJSON().forest.loot[0].enemy_opening === "Insight");
  await page.locator("#check").click();
  expect((await advantage).postDataJSON().forest.loot[0]).toMatchObject({
    level: 42, enemy_life: 30, enemy_opening: "Insight",
  });
  await enemyLevel.fill("");
  await life.fill("");
  await opening.selectOption("");
  const reset = page.waitForRequest((req) => {
    if (!req.url().endsWith("/api/check")) return false;
    const loot = req.postDataJSON().forest.loot[0];
    return !Object.hasOwn(loot, "level") && !Object.hasOwn(loot, "enemy_life") &&
      !Object.hasOwn(loot, "enemy_opening");
  });
  await page.locator("#check").click();
  expect((await reset).postDataJSON().forest.loot[0]).toMatchObject({ xp: 0 });
});

test("binary projects transfer files, preview and save the imported draft", async ({ page }, info) => {
  test.skip(info.project.name !== "offline");
  const source = await readFile(
    resolve("../../crates/baylee-world-engine/content/sonnenhain.json"),
    "utf8",
  );
  const payload = Buffer.from([0x42, 0x00, 0xa2, 0xff]);
  const name = "test.bayworld";
  let saves = 0;
  await page.route("**/*", async (route) => {
    const req = route.request();
    const path = new URL(req.url()).pathname.slice(1);
    if (path === "api/pack") {
      if (req.method() === "POST") {
        expect(req.headers()["if-match"]).toBe("new");
        expect(req.headers()["content-type"]).toBe(cbor);
        const draft = decodePacket(req.postDataBuffer()!);
        expect(draft).toMatchObject({ version: 2 });
        expect(JSON.stringify(draft)).toContain("Mira im Wald");
        saves++;
        return route.fulfill({ contentType: cbor, body: Buffer.from(encodePacket("saved")) });
      }
      expect(req.method()).toBe("GET");
      expect(req.headers().accept).toBe(cbor);
      return route.fulfill({ contentType: cbor,
        body: Buffer.from(encodePacket({ source: JSON.parse(source), revision: "new", name })) });
    }
    if (path === "api/figure") {
      expect(req.headers()["content-type"]).toBe(cbor);
      expect(decodePacket(req.postDataBuffer()!)).toHaveProperty("appearance");
      return route.fulfill({ contentType: "application/octet-stream", body: Buffer.from(triangle()) });
    }
    if (path === "api/check") {
      expect(req.headers()["content-type"]).toBe(cbor);
      return route.fulfill({ contentType: cbor, body: Buffer.from(encodePacket("digest")) });
    }
    if (path === "api/export") {
      expect(req.headers()["content-type"]).toBe(cbor);
      expect(decodePacket(req.postDataBuffer()!)).toMatchObject({ version: 2 });
      return route.fulfill({ body: payload, contentType: "application/octet-stream" });
    }
    if (path === "api/import") {
      expect(req.headers()["content-type"]).toBe("application/octet-stream");
      expect(req.headers()["x-baylee-editor"]).toBe("1");
      expect(req.postDataBuffer()).toEqual(payload);
      const pack = JSON.parse(source);
      pack.town.npcs[0].name.de = "Mira im Wald";
      return route.fulfill({ contentType: cbor, body: Buffer.from(encodePacket(pack)) });
    }
    return offlineAsset(route, path);
  });
  await page.goto("http://127.0.0.1:28796/");
  const exported = page.waitForEvent("download");
  await page.locator("#export").click();
  const file = await exported;
  expect(file.suggestedFilename()).toBe(name);
  expect(await readFile(await file.path())).toEqual(payload);
  await page.locator("#file").setInputFiles({
    name, mimeType: "application/octet-stream", buffer: payload,
  });
  await expect(page.locator("#catalog .entry").first()).toContainText("Mira im Wald");
  expect(saves).toBe(0);
  await page.locator("#openWardrobe").click();
  await expect(page.locator("#figure")).toHaveAttribute("data-preview", /^(ready|fallback)$/);
  await page.locator("#wardCancel").click();
  await page.locator("#save").click();
  await expect(page.locator("#message")).toContainText("Gespeichert");
  expect(saves).toBe(1);
});

test("review each DeepSeek request locally before sending it once", async ({ page }, info) => {
  test.skip(info.project.name !== "offline");
  const origin = "http://127.0.0.1:28796";
  const model = "deepseek:deepseek-flash";
  const source = await readFile(
    resolve("../../crates/baylee-world-engine/content/sonnenhain.json"),
    "utf8",
  );
  const drafts: { prompt: string; approved_model: string }[] = [];
  await page.route("**/*", async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    expect(url.origin).toBe(origin);
    if (url.pathname === "/api/pack") {
      expect(request.method()).toBe("GET");
      return route.fulfill({
        json: { source, revision: "new", name: "test.json", model, remote: true },
      });
    }
    if (url.pathname === "/api/check") return route.fulfill({ body: "digest" });
    if (url.pathname === "/api/draft") {
      drafts.push(request.postDataJSON());
      return route.fulfill({ status: 502, body: "Kein vollständiger Entwurf von DeepSeek." });
    }
    return offlineAsset(route, url.pathname.slice(1));
  });
  await page.goto(origin);
  await page.locator("#ai").click();
  await expect(page.locator("#model")).toContainText(model);
  await page.locator("#idea").fill("Ein Brief für Mira");
  await page.locator("#generate").click();
  const review = page.locator("#remoteReview");
  await expect(review).toContainText("deepseek-flash");
  await expect(review).toContainText("api.deepseek.com");
  await expect(review).toContainText("API-Kosten");
  await page.locator("#cancelRemote").click();
  await expect(review).toBeHidden();
  await page.locator("#idea").fill("Zwei Briefe für Mira");
  await page.locator("#generate").click();
  const preview = await page.locator("#remoteContext").inputValue();
  expect(preview).toContain("Zwei Briefe für Mira");
  expect(preview).not.toMatch(/equipped|voice|offers|obstacles|scenery/);
  await page.screenshot({ path: info.outputPath("deepseek-review.png") });
  expect(drafts).toHaveLength(0);
  await page.locator("#sendRemote").click();
  await expect(page.locator("#result")).toContainText("Kein vollständiger Entwurf");
  expect(drafts).toHaveLength(1);
  expect(drafts[0].approved_model).toBe(model);
  expect(JSON.parse(drafts[0].prompt)).toEqual(JSON.parse(preview));
  await page.locator("#generate").click();
  await expect(review).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(review).toBeHidden();
  await expect(page.locator("#generate")).toBeEnabled();
  expect(drafts).toHaveLength(1);
});

// The usual suite is entirely offline. The optional local run targets only
// the disposable fixture described in README.md.
test("author the three original zones, review an AI diff, save and export", async ({ page }, info) => {
  let source = await readFile(
    resolve("../../crates/baylee-world-engine/content/sonnenhain.json"),
    "utf8",
  );
  const starter = source;
  const live = info.project.name === "local";
  const url = live ? "http://127.0.0.1:28797/" : "http://127.0.0.1:28796/";
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  if (!live)
    await page.route("**/*", async (route) => {
      const req = route.request(),
        path = new URL(req.url()).pathname.slice(1);
      if (path === "api/check")
        return req.postData() === "{}"
          ? route.fulfill({ status: 422, body: "Invalid pack" })
          : route.fulfill({ body: "digest" });
      if (path === "api/pack") {
        if (req.method() === "POST") {
          expect(req.headers()["if-match"]).toBe("new");
          expect(req.headers()["x-baylee-editor"]).toBe("1");
          source = req.postData()!;
          return route.fulfill({ body: "saved" });
        }
        return route.fulfill({
          json: { source, revision: "new", name: "test.json", model: "lmstudio:test" },
        });
      }
      if (path === "api/draft") {
        expect(req.postDataJSON()).not.toHaveProperty("approved_model");
        const { speakers, enemies, prompt, steps, profiles } = req.postDataJSON();
        expect(steps).toBe(1);
        expect(profiles).toBe(false);
        expect(speakers).toContain(1);
        expect(speakers).not.toContain(21);
        expect(enemies).toContain(21);
        expect(prompt).toContain("Mira, die Reisende");
        expect(prompt).toContain("Geschichte des Tals");
        expect(prompt).not.toMatch(/equipped|voice|offers|obstacles|scenery/);
        const text = { de: "Die letzte Glocke", en: "The last bell" };
        return route.fulfill({
          json: {
            quests: [
              {
                from: 1,
                to: 2,
                title: text,
                description: text,
                gold: 3,
                card: false,
                enemy: 21,
                win: true,
              },
            ],
            profiles: [],
          },
        });
      }
      return offlineAsset(route, path);
    });
  await page.goto(url);
  await expect(page.locator("#message")).toContainText("gültig");
  if (live) {
    await expect(page.locator("#filename")).toHaveText("editor-qa.json · Kopie");
  }
  await expect(page.locator("#details h2")).toHaveText("Mira");
  await page.screenshot({ path: info.outputPath("town.png") });
  await page.locator("#openArmory").click();
  await expect(page.locator("#armory nav button")).toHaveCount(39);
  const search = page.locator("#armoryFind");
  await search.fill("mythisch");
  await expect(page.locator("#armory nav button")).toHaveCount(6);
  await expect(page.locator("#item-Pearl")).toContainText("Zufallsbeute");
  await page.locator("#item-Pearl").click();
  await expect(page.locator("#armory")).toContainText("99 Stück");
  await expect(page.locator("#drops input")).toHaveCount(0);
  await search.fill("Karte");
  await expect(page.locator("#armory nav button")).toHaveCount(4);
  await page.locator("#item-TreetopVillage").click();
  await expect(page.locator("#stock-4")).toBeChecked();
  await expect(page.locator("#drops input")).toHaveCount(0);
  await search.clear();
  await page.locator("#item-Crown").click();
  await page.locator("#stock-3").check();
  const cost = page.getByLabel("Gold · Fen");
  await cost.fill("0");
  await expect(page.locator("#armoryApply")).toBeDisabled();
  await cost.fill("23");
  await page.locator("#drop-7").check();
  await expect(page.locator("#drops")).toContainText("Morgenkrone ersetzt Tauring");
  await page.locator("#item-Boots").click();
  await page.locator("#stock-3").uncheck();
  await page.locator("#item-Crown").click();
  await expect(cost).toHaveValue("23");
  await page.screenshot({ path: info.outputPath("armory.png") });
  if (!live) {
    await page.route("**/api/check", (route) =>
      route.fulfill({ status: 422, body: "Testfehler" }), { times: 1 });
    await page.locator("#armoryApply").click();
    await expect(page.locator("#armory output")).toContainText("Keine Übernahme");
    await expect(page.locator("#undo")).toBeDisabled();
  }
  const check = page.waitForRequest((req) =>
    req.url().endsWith("/api/check") && req.postDataJSON().forest.loot[0].gear === "Crown");
  await page.locator("#armoryApply").click();
  const candidate = (await check).postDataJSON();
  // The compiled starter omits default face and physique fields. Compare
  // against the exact untouched project that was opened in this run.
  const before = live
    ? JSON.parse((await (await page.request.get(url + "api/pack")).json()).source)
    : JSON.parse(starter);
  const shop = candidate.town.npcs.find((n) => n.id === 3);
  expect(shop.offers).toContainEqual({ item: "Crown", price: 23 });
  expect(shop.offers.some((o) => o.item === "Boots")).toBe(false);
  expect(candidate.forest.loot[0]).toEqual({ ...before.forest.loot[0], gear: "Crown" });
  expect(candidate.dungeon).toEqual(before.dungeon);
  await expect(page.locator("#armory")).toBeHidden();
  await page.locator("#undo").click();
  await page.locator("#openArmory").click();
  await expect(page.locator("#stock-3")).not.toBeChecked();
  await expect(page.locator("#drop-7")).not.toBeChecked();
  await page.keyboard.press("Escape");
  await expect(page.locator("#undo")).toBeDisabled();
  await page.getByLabel("Name · DE").fill("Mira, die Reisende");
  await page.locator("#undo").click();
  await expect(page.getByLabel("Name · DE")).toHaveValue("Mira");
  await page.locator("#redo").click();
  await page.getByRole("combobox", { name: "Kopf" }).selectOption("Hood");
  await expect(page.getByRole("combobox", { name: "Kopf" }).locator("option[value='ThornDiadem']")).toHaveCount(1);
  await expect(page.getByRole("combobox", { name: "Kopf" }).locator("option[value='Pearl']")).toHaveCount(0);
  await page.locator("#catalog .entry").filter({ hasText: "Fen" }).first().click();
  await page.getByLabel("Gold", { exact: true }).first().fill("11");
  await page.locator("#catalog .entry").filter({ hasText: "Mira" }).click();
  await page.locator("#build").click();
  await page.getByRole("button", { name: "Baum", exact: false }).first().click();
  const tree = { x: 235, y: 345 };
  await page.locator("#atlas").click({ position: tree });
  await expect(page.locator("#details h2")).toHaveText("Laubbaum");
  const angle = page.getByLabel("Winkel · °");
  await angle.fill("120");
  await page.screenshot({ path: info.outputPath("build.png") });
  const canvas = (await page.locator("#atlas").boundingBox())!;
  const x = await page.getByLabel("X · dm").inputValue();
  await page.mouse.move(canvas.x + tree.x, canvas.y + tree.y);
  await page.mouse.down();
  await page.mouse.move(canvas.x + 285, canvas.y + 365, { steps: 4 });
  await page.mouse.up();
  await expect(page.getByLabel("X · dm")).not.toHaveValue(x);
  await page.locator("#undo").click();
  await expect(page.getByLabel("X · dm")).toHaveValue(x);
  await expect(angle).toHaveValue("120");
  await page.getByRole("button", { name: "+ Sperrfläche ableiten" }).click();
  await expect(page.getByLabel("Radius · dm")).toHaveValue("4");
  await page.locator("#undo").click();
  await expect(angle).toHaveValue("120");
  await page.locator("#plan").click();
  await page.getByLabel("Sperrflächen ergänzen").check();
  await page.mouse.move(canvas.x + 250, canvas.y + 600);
  await page.mouse.down();
  await page.mouse.move(canvas.x + 500, canvas.y + 600, { steps: 4 });
  await page.mouse.up();
  await expect(page.locator("#planSummary")).toContainText("+7 Bauteile · +1 Sperrfläche");
  await page.screenshot({path:info.outputPath("wall.png")});
  // The wall preview and built wall share a title. Until validation finishes
  // and the planner is replaced, Undo would revert the previous edit.
  const buildAndUndo = async (part: string) => {
    const apply = page.locator("#planApply");
    await apply.click();
    await expect(apply).toHaveCount(0);
    await expect(page.locator("#details h2")).toHaveText(part);
    await page.locator("#undo").click();
    // Entering the planner clears the selection. Pick the original tree again.
    await page.locator("#atlas").click({ position: tree });
    await expect(angle).toHaveValue("120");
  };
  await buildAndUndo("Mauer");
  await page.locator("#plan").click();
  await page.locator("#kit").selectOption("Gate");
  await page.locator("#plan-count").fill("3");
  await page.locator("#plan-x").fill("-90");
  await page.screenshot({path:info.outputPath("gate.png")});
  await page.locator("#plan-x").fill("220");
  await expect(page.locator("#planApply")).toBeDisabled();
  await page.locator("#details summary").filter({hasText:"KI-Bauvorschlag"}).click();
  await page.getByLabel("Bauvorschlag als JSON").fill('{"kit":"Avenue","count":6,"x":-110,"z":160,"spacing":40,"yaw":0}');
  await page.getByRole("button",{name:"Vorschau laden"}).click();
  await expect(page.locator("#planSummary")).toContainText("+12 Bauteile · +0 Sperrflächen");
  await page.locator("#details summary").filter({hasText:"KI-Bauvorschlag"}).click();
  await page.locator("#details summary").filter({hasText:"Änderungen anzeigen"}).click();
  await expect(page.locator("#planDiff")).toContainText("Laubbaum · -110 / 135");
  await page.locator("#details h2").scrollIntoViewIfNeeded();
  await page.screenshot({path:info.outputPath("avenue.png")});
  await buildAndUndo("Laubbaum");
  await page.locator("#dungeon").click();
  await page.locator("#catalog .entry").filter({ hasText: "#21" }).click();
  const disposition = page.getByLabel("Verhalten");
  await expect(disposition).toHaveValue("Neutral");
  await disposition.selectOption("Aggressive");
  await expect(page.locator("#details")).toContainText("Sichtweite von 4 m");
  await page.locator("#undo").click();
  await expect(disposition).toHaveValue("Neutral");
  await page.getByLabel("Rückkehr · s").fill("100");
  await page.screenshot({ path: info.outputPath("dungeon.png") });
  await page.locator("#forest").click();
  await page.locator("#quests").click();
  await page.getByRole("button", { name: "+ Quest anhängen" }).click();
  await page.getByLabel("Titel · DE").fill("Der Ruf des Tals");
  await page.locator("#ai").click();
  if (!live) {
    await page.locator("#idea").fill("Geschichte des Tals");
    await page.locator("#steps").selectOption("1");
    await page.locator("#generate").click();
    await expect(page.locator("#changes")).toContainText("Die letzte Glocke");
    await expect(page.locator("#apply")).toBeVisible();
  }
  await page.locator("#proposal").fill('{"town":{}}');
  await expect(page.locator("#apply")).toBeHidden();
  await page.locator("#preview").click();
  await expect(page.locator("#result")).toContainText("Keine Übernahme");
  const text = { de: "Ein Brief", en: "A letter" };
  await page
    .locator("#proposal")
    .fill(JSON.stringify({ profiles: [{ id: 1, history: text, personality: text }] }));
  // A debounced validation of the unmodified draft can overlap this one.
  // Wait for the worker's verdict on this candidate before checking the UI.
  const checked = page.waitForResponse((response) =>
    response.url() === url + "api/check" && !!response.request().postData()?.includes('"Ein Brief"'));
  await page.locator("#preview").click();
  expect((await checked).ok()).toBe(true);
  await expect(page.locator("#apply")).toBeVisible();
  await page.screenshot({ path: info.outputPath("review.png") });
  await page.locator("#apply").click();
  if (live) {
    await page.locator("#bloom").click();
    await page.getByLabel("Name · DE").fill("Hainhüterin");
  }
  const written = page.waitForResponse((response) =>
    response.url() === url + "api/pack" && response.request().method() === "POST");
  await page.locator("#save").click();
  expect((await written).ok()).toBe(true);
  await expect(page.locator("#message")).toContainText("Gespeichert");
  if (live) {
    const stored = await (await page.request.get(url + "api/pack")).json();
    expect(stored.revision).toMatch(/^[a-f0-9]{64}$/);
    source = stored.source;
  }
  const saved = JSON.parse(source);
  if (live) {
    expect(saved.version).toBe(4);
    expect(saved.bloom.npcs[0].name.de).toBe("Hainhüterin");
    expect(saved.frost.exits[0].edge.z).toBe(475);
  }
  expect(saved.quests.at(-1).title.de).toBe("Der Ruf des Tals");
  expect(saved.town.npcs[0].name.de).toBe("Mira, die Reisende");
  expect(saved.town.npcs[0].equipped).toContain("Hood");
  expect(saved.town.npcs.find((n) => n.id === 3).offers[0].price).toBe(11);
  expect(saved.town.profiles.find((p) => p.id === 1).history).toEqual(text);
  expect(saved.town.scenery.at(-1).yaw).toBe(120);
  expect(saved.dungeon.loot.find((l) => l.id === 21).respawn_secs).toBe(100);
  const download = page.waitForEvent("download");
  await page.locator("#export").click();
  expect(await readFile(await (await download).path(), "utf8")).toBe(source);
  await page
    .locator("#file")
    .setInputFiles({
      name: "invalid.json",
      mimeType: "application/json",
      buffer: Buffer.from("{}"),
    });
  await expect(page.locator("#message")).toContainText("Import abgelehnt");
  await page.locator("#file").setInputFiles({
    name: "original.json",
    mimeType: "application/json",
    buffer: Buffer.from(starter),
  });
  await expect(page.locator("#catalog .entry").first()).toContainText("Mira");
  await expect(page.locator("#catalog .entry").first()).not.toContainText("Reisende");
  await page.locator("#undo").click();
  await page.locator("#town").click();
  await expect(page.locator("#details h2")).toHaveText("Mira, die Reisende");
  expect(errors).toEqual([]);
});
