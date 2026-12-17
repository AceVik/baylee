import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { decode, point } from "../compiled/world.js";
import { planFor, preview, readPlan, stage, trace } from "../compiled/construction.js";

const world = decode(
  readFileSync(
    new URL("../../../crates/baylee-world-engine/content/sonnenhain.json", import.meta.url),
    "utf8",
  ),
);

test("drag a continuous wall in either direction and merge blockers only for one unbroken axis", () => {
  const p = { ...planFor("Wall"), solid: true };
  trace(p, point(45, 0), point(-45, 0));
  assert.equal(p.yaw, 180);
  assert.equal(p.count, 4);
  const row = preview(world.town, p, 240);
  assert.equal(row.props.length, 4);
  assert.deepEqual(row.obstacles, [{ Rect: { min: point(-60, -2), max: point(60, 2) } }]);
  p.spacing = 40;
  assert.equal(preview(world.town, p, 240).obstacles.length, 4);
  trace(p, point(0, 0), point(0, -80));
  assert.equal(p.yaw, 90);
  assert.equal(p.count, 3);
});

test("an outer wall can span the expanded terrain without clipping to the old border", () => {
  const terrain = { ...world, version: 4 };
  const text = JSON.stringify({ kit: "Wall", x: 410, z: -480, count: 3, spacing: 30, yaw: 0 });
  const p = { ...readPlan(text, 480), solid: true };
  assert.throws(() => readPlan(text, 240));
  assert.throws(() => readPlan(text.replace("410", "481"), 480));
  assert.throws(() => stage(world, "forest", p), /Anker/);
  assert.throws(() => stage(terrain, "town", p), /Anker/);
  assert.throws(() => stage(terrain, "forest", { ...p, count: 4 }), /Anker/);
  const next = stage(terrain, "forest", p);
  assert.deepEqual(next.forest.obstacles.at(-1), {
    Rect: { min: point(395, -480), max: point(480, -478) },
  });
});

test("construction expands into ordinary, independent pieces without changing the source", () => {
  const plan = { ...planFor("Cottage"), count: 2 };
  const count = world.town.scenery.length;
  const next = stage(world, "town", plan);
  assert.equal(next.town.scenery.length, count + 10);
  assert.equal(world.town.scenery.length, count);
  assert.equal(next.town.scenery.at(-1).model, "Roof");
  assert.throws(() => stage(world, "town", { ...plan, x: 240 }), /Anker/);
  assert.throws(
    () => stage(world, "town", { ...planFor("Gate"), count: 5, spacing: 20 }),
    /Feuerschalen/,
  );
  assert.throws(
    () => stage(world, "dungeon", { ...planFor("Avenue"), solid: true }),
    /Sperrflächen/,
  );
});

test("external suggestions are single known templates without write paths or collision changes", () => {
  const p = { kit: "Market", x: 0, z: 100, count: 2, yaw: 45, spacing: 55 };
  assert.deepEqual(readPlan(JSON.stringify(p), 240), { ...p, solid: false });
  for (const change of [
    { kit: "__proto__" },
    { kit: "Script" },
    { solid: true },
    { count: 25 },
    { x: 0.1 },
    { spacing: 0 },
    { yaw: 360 },
    { profiles: [] },
  ]) {
    assert.throws(() => readPlan(JSON.stringify({ ...p, ...change }), 240));
  }
});
