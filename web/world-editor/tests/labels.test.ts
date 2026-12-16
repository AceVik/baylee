import { test } from "node:test";
import assert from "node:assert/strict";
import { Labels } from "../compiled/labels.js";

function canvas() {
  const drawn: [string, number, number][] = [];
  return {
    drawn,
    canvas: { width: 800, height: 600 },
    getTransform: () => ({ a: 2, d: 2, e: 400, f: 300 }),
    measureText: () => ({ width: 89 }),
    beginPath() {},
    roundRect() {},
    fill() {},
    fillText(text: string, x: number, y: number) { drawn.push([text, x, y]); },
  };
}

test("map labels avoid actors, move inside the viewport and honour the highlighted resident", () => {
  const labels = new Labels();
  const c = canvas();
  labels.reserve(-155, 0, 12);
  labels.reserve(-155, 28, 12);
  labels.add(-155, 0, "visitor", "white", 28, 0);
  labels.add(-155, 0, "merchant", "gold", 28, 2);
  labels.add(280, 0, "offscreen", "white", 28, 1);
  labels.paint(c);
  assert.deepEqual(c.drawn, [["merchant", -147, -28], ["visitor", -86, 0]]);
});

test("dense quays omit a label rather than painting over a drag handle", () => {
  const labels = new Labels();
  const c = canvas();
  for (const [x, y] of [[0, 0], [0, 22], [0, -22], [-63, 0], [63, 0]]) labels.reserve(x, y, 9);
  labels.add(0, 0, "quay", "gold", 22, 1);
  labels.paint(c);
  assert.deepEqual(c.drawn, []);
});
