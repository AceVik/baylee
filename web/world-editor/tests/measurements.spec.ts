import { expect, test } from "@playwright/test";

// Exercise the real wardrobe combinations without retaining hundreds of
// meshes or loading a renderer per outfit. No project edits or save calls.
test("costumed meshes stay grounded and follow the sliders for every ancestry", async ({ page }, info) => {
  test.skip(info.project.name !== "local", "Needs the disposable local editor");
  test.setTimeout(180_000);
  await page.goto("http://127.0.0.1:28797/");
  await expect(page.locator("#filename")).toContainText("editor-qa.json");
  const count = await page.evaluate(async () => {
    const catalogue = "/costume.js";
    const { ancestry, assignOrigin, dress, presets } = await import(catalogue);
    const sample = async (body: object) => fetch("/api/figure", {
      method: "POST",
      headers: { "Content-Type": "application/json", "X-Baylee-Editor": "1" },
      body: JSON.stringify(body),
    });
    const base = { people: "Human", style: 0, hair: 1, cloak: 2, eyes: 2, skin: 1 };
    for (const invalid of [{height: -26}, {height: 26}, {fullness: -51}, {fullness: 51}]) {
      const response = await sample({role: "Villager", appearance: {...base, ...invalid}});
      if (response.status !== 422) throw Error("Unexpected response for " + JSON.stringify(invalid));
    }

    let pairs = 0;
    for (const origin of Object.keys(ancestry)) {
      for (const [style, outfit] of Object.entries(presets)) {
        const heights: number[] = [];
        for (const [height, fullness] of [[-25, -50], [25, -50], [-25, 50], [25, 50]]) {
          const npc = {
            role: "Villager",
            appearance: {
              ...base, height, fullness, physique: fullness < 0 ? 1 : 2,
            },
          };
          assignOrigin(npc, origin);
          dress(npc, outfit);
          const response = await sample(npc);
          const label = origin + " / " + style + " / " + height + " / " + fullness;
          if (!response.ok) throw Error(label + " · status " + response.status);
          const bytes = await response.arrayBuffer();
          const view = new DataView(bytes);
          const vertices = view.getUint32(0, true);
          const indices = view.getUint32(4, true);
          if (!vertices || !indices || 8 + vertices * 36 + indices * 4 !== bytes.byteLength)
            throw Error(label + " · truncated geometry");
          let floor = Infinity, top = -Infinity;
          for (let i = 0; i < vertices; i++) {
            const y = view.getFloat32(12 + i * 36, true);
            floor = Math.min(floor, y);
            top = Math.max(top, y);
          }
          if (!(Math.abs(floor) < 0.002 && top > 0.4 && top < 4))
            throw Error(label + " · vertical bounds " + floor + " to " + top);
          heights.push(top);
        }
        for (const index of [0, 2]) {
          if (Math.abs(heights[index + 1] / heights[index] - 125 / 75) > 0.0001)
            throw Error(origin + " / " + style + " · stature did not reach the clothed mesh");
        }
        pairs++;
      }
    }
    return pairs;
  });
  expect(count).toBe(23 * 12);
});
