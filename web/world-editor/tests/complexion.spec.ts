import { expect, test } from "@playwright/test";
import { resolve } from "node:path";
import { movingTriangle, skinTriangle } from "./figure.ts";

test("skin follows only mapped surfaces and fades at a distance", async ({ page }, info) => {
  test.skip(info.project.name !== "offline", "Local mesh fixture only");
  let fetches = 0;
  await page.route("**/*", (route) => {
    const path = new URL(route.request().url()).pathname;
    if (path === "/") return route.fulfill({
      contentType: "text/html", body: '<canvas style="width:480px;height:480px"></canvas>',
    });
    if (path === "/preview.js" || path === "/cbor.js")
      return route.fulfill({ path: resolve("compiled" + path) });
    if (path === "/complexion.rgba") {
      fetches++;
      // Exaggerated pigment to catch even a faint leak into non-skin surfaces.
      return route.fulfill({
        contentType: "application/octet-stream",
        body: Buffer.alloc(512 * 512 * 4, Buffer.from([36, 241, 97, 180])),
      });
    }
    if (path !== "/api/figure") return route.abort();
    const face = route.request().postDataJSON().appearance.face;
    const mesh = face === 0 ? movingTriangle() : skinTriangle(face === 1 ? 3 : 0);
    return route.fulfill({ contentType: "application/octet-stream", body: Buffer.from(mesh) });
  });
  await page.goto("http://127.0.0.1:28796/");
  const preview = await page.evaluateHandle(async () => {
    const module = "/preview.js";
    const { Preview } = await import(module);
    return new Preview(document.querySelector("canvas"), () => {});
  });
  const canvas = page.locator("canvas");
  const render = async (face: number) => {
    await preview.evaluate((model, value) =>
      model.update({ role: "Villager", appearance: { face: value } }), face);
    await expect(canvas).toHaveAttribute("data-preview", /^(ready|fallback)$/);
    return canvas.evaluate((node: HTMLCanvasElement) => node.toDataURL());
  };
  const plain = await render(0);
  expect(fetches).toBe(0);
  const tinted = await render(1);
  const hardware = await canvas.getAttribute("data-preview") === "ready";
  expect(plain === tinted).toBe(!hardware);
  expect(await render(2) === plain).toBe(true);
  expect(await render(1) === tinted).toBe(true);
  await canvas.evaluate((node) => {
    node.style.width = "48px";
    node.style.height = "48px";
  });
  const distant = await render(2);
  expect(await render(1) === distant).toBe(true);
  expect(fetches).toBe(hardware ? 1 : 0);
  await preview.evaluate((model) => model.dispose());
});
