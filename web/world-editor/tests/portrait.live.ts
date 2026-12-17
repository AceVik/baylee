import { expect, test } from "@playwright/test";
import { readFile } from "node:fs/promises";
import { decodePacket } from "../compiled/cbor.js";

test("the binary editor retains a sculpted face and harbour edits across export, import and reload", async ({page}, info) => {
  const url = "http://127.0.0.1:28798/";
  const opened = page.waitForResponse(url + "api/pack");
  await page.goto(url);
  expect((await opened).headers()["content-type"]).toBe("application/cbor");
  await expect(page.locator("#filename")).toHaveText("portrait-qa.bayworld · Kopie");
  const click = (id: string) => page.locator("#" + id).click();
  await click("fitActor");
  await click("wardTab-species");
  await click("wardSpecies-Stoneborn");
  await click("wardTab-face");
  await click("wardFace-eyes");
  const age = page.getByRole("slider", {name: "Alter", exact: true});
  await age.press("End");
  const size = page.locator("#wardSculpt-4");
  await expect(size).toHaveValue("0");
  await size.press("PageUp");
  const value = await size.inputValue();
  expect(Number(value)).toBeGreaterThan(0);
  await expect(page.locator("#figure")).toHaveAttribute("data-preview", /^(ready|fallback)$/);
  await page.screenshot({path: info.outputPath("portrait.png")});
  await click("wardApply");
  await expect(page.locator("#wardrobe")).toBeHidden();
  const name = page.getByLabel("Name · DE");
  await click("frost");
  await name.fill("Gletscherwacht");
  await click("harbor");
  const original = await name.inputValue();
  await name.click();
  await expect(name).toBeFocused();
  await name.fill("Hafenmeisterin am Weststeg");
  await expect(name).toHaveValue("Hafenmeisterin am Weststeg");
  await expect(page.locator("#details h2")).toHaveText("Hafenmeisterin am Weststeg");
  const saved = page.waitForRequest(url + "api/pack");
  await click("save");
  expect((await saved).headers()["content-type"]).toBe("application/cbor");
  const world = decodePacket((await saved).postDataBuffer()!) as Record<string, unknown>;
  expect(world).toHaveProperty("harbor.npcs.0.name.de", "Hafenmeisterin am Weststeg");
  expect(world).toHaveProperty("frost.npcs.0.name.de", "Gletscherwacht");
  expect(world).toHaveProperty("summit.exits.0.edge.z", -475);
  await expect(page.locator("#message")).toContainText("Gespeichert");
  await page.locator("#file").setInputFiles({
    name: "unvollstaendig.json", mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify({ ...world, harbor: undefined })),
  });
  await expect(page.locator("#message")).toContainText(
    "Sternhafen · Hafenviertel · Diese Region fehlt im Weltpaket.",
  );
  await expect(name).toHaveValue("Hafenmeisterin am Weststeg");
  const download = page.waitForEvent("download");
  await click("export");
  const bytes = await readFile(await (await download).path());
  expect(bytes.subarray(0, 9)).toEqual(Buffer.from("BAYWORLD\x01"));
  await click("undo");
  await expect(name).toHaveValue(original);
  const imported = page.waitForResponse(url + "api/import");
  await page.locator("#file").setInputFiles({
    name: "districts.bayworld", mimeType: "application/octet-stream", buffer: bytes,
  });
  expect((await imported).headers()["content-type"]).toBe("application/cbor");
  await expect(page.locator("#town")).toHaveAttribute("aria-current", "location");
  await click("harbor");
  await expect(name).toHaveValue("Hafenmeisterin am Weststeg");
  await page.reload();
  await click("frost");
  await expect(name).toHaveValue("Gletscherwacht");
  await click("harbor");
  await expect(name).toHaveValue("Hafenmeisterin am Weststeg");
  await click("town");
  await click("fitActor");
  await click("wardTab-species");
  await expect(page.locator("#wardSpecies-Stoneborn")).toHaveAttribute("aria-pressed", "true");
  await click("wardTab-face");
  await click("wardFace-eyes");
  await expect(size).toHaveValue(value);
  await expect(age).toHaveValue("80");
});
