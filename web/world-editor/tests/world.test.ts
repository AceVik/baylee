import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  allNpcs,
  available,
  blocker,
  decode,
  encode,
  History,
  move,
  nextId,
  oppositeGate,
  place,
  point,
  position,
  previewWaypoints,
  remove,
  zoneRadius,
} from "../compiled/world.js";
import { localPrompt, promptFor, propose } from "../compiled/draft.js";

const starter = readFileSync(
  new URL("../../../crates/baylee-world-engine/content/sonnenhain.json", import.meta.url),
  "utf8",
);
const scene = () => ({ world: decode(starter), selected: null, zone: "town", page: "actors" });

test("legacy v2 and untouched v1 packages round trip with their original regions", () => {
  assert.deepEqual(available(decode(starter)), ["town", "forest", "dungeon"]);
  assert.deepEqual(JSON.parse(encode(decode(starter))), JSON.parse(starter));
  const old = JSON.parse(starter);
  old.version = 1;
  delete old.dungeon;
  delete old.town.exits;
  delete old.forest.exits;
  const w = decode(JSON.stringify(old));
  assert.deepEqual(available(w), ["town", "forest"]);
  assert.deepEqual(oppositeGate(w, "town", 0), { zone: "forest", index: 0 });
  assert.equal(w.town.exits[0].to, "Forest");
  assert.deepEqual(JSON.parse(encode(w)), old);
  assert.match(promptFor(w, "town", "Lied"), /Lied/);
});

test("the return gate is matched by its zone even after reordering", () => {
  const world = decode(starter);
  world.forest.exits.reverse();
  assert.deepEqual(oppositeGate(world, "town", 0), { zone: "forest", index: 1 });
  assert.deepEqual(oppositeGate(world, "dungeon", 0), { zone: "forest", index: 0 });
  world.forest.exits.pop();
  assert.equal(oppositeGate(world, "town", 0), undefined);
});

test("the read-only portal preview covers each present region once and never enters a save", () => {
  const { world } = scene();
  const before = encode(world);
  const waypoints = [
    ["Town", point(18, 30)], ["Forest", point(-18, 20)], ["Dungeon", point(0, -180)],
  ];
  assert.deepEqual(previewWaypoints({ waypoints }, world).get("town"), point(18, 30));
  assert.equal(encode(world), before);
  assert.equal(previewWaypoints("legacy-digest", world).size, 0);
  for (const invalid of [
    waypoints.slice(1), [waypoints[1], waypoints[1], waypoints[2]],
    [["Summit", point(0, 0)], ...waypoints.slice(1)],
    [["Town", point(241, 0)], ...waypoints.slice(1)],
    [["Town", point(5, 0.25)], ...waypoints.slice(1)],
  ]) assert.throws(() => previewWaypoints({ waypoints: invalid }, world));
});

test("the complete cast participates in ID allocation and editing a district leaves other areas alone", () => {
  const source = JSON.parse(starter);
  source.version = 3;
  for (const zone of ["meadow", "fen", "ridge", "capital", "harbor"]) {
    const url = new URL(`../../../crates/baylee-world-engine/content/${zone}.json`, import.meta.url);
    source[zone] = JSON.parse(readFileSync(url, "utf8"));
  }
  const scene = { world: decode(JSON.stringify(source)), selected: null, zone: "harbor", page: "actors" };
  assert.deepEqual(available(scene.world),
    ["town", "forest", "dungeon", "meadow", "fen", "ridge", "capital", "harbor"]);
  for (const zone of available(scene.world)) assert.equal(zoneRadius(scene.world, zone), 240);
  const cast = allNpcs(scene.world);
  const known = new Set(cast.map((n) => n.id));
  assert.equal(known.size, cast.length);
  place(scene, "Villager", point(0, 0));
  assert.ok(!known.has(scene.world.harbor.npcs.at(-1).id));
  const after = decode(encode(scene.world));
  assert.equal(allNpcs(after).length, cast.length + 1);
  for (const key of available(scene.world).filter((k) => k !== "harbor"))
    assert.deepEqual(after[key], scene.world[key]);
  assert.deepEqual(after.quests, source.quests);
});

test("dragging and reshaping retain valid rectangles and the primary gate alias", () => {
  const r = scene().world.town;
  r.obstacles = [{ Rect: { min: point(-20, 10), max: point(10, 30) } }];
  move(r, { kind: "obstacle", index: 0 }, point(240, -240), 240);
  assert.deepEqual(r.obstacles[0].Rect, { min: point(210, -240), max: point(240, -220) });
  move(r, { kind: "obstacle", index: 0, part: "min" }, point(240, -200), 240);
  assert.deepEqual(r.obstacles[0].Rect.min, point(239, -221));
  move(r, { kind: "exit", index: 0 }, point(-15, -200), 240);
  assert.deepEqual(r.exit, r.exits[0].at);
});

test("v4 doubles only the outdoor bounds and never stores a derived radius", () => {
  const { world } = scene();
  world.version = 4;
  for (const zone of ["town", "capital", "harbor", "dungeon"]) assert.equal(zoneRadius(world, zone), 240);
  for (const zone of ["forest", "meadow", "fen", "ridge", "frost", "gorge", "bloom", "summit"])
    assert.equal(zoneRadius(world, zone), 480);
  const s = { world, zone: "forest", selected: null, page: "objects" };
  const r = world.forest;
  r.obstacles = [];
  place(s, "rect", point(480, 480));
  assert.deepEqual(r.obstacles[0].Rect, { min: point(450, 460), max: point(480, 480) });
  move(r, s.selected, point(-480, -480), 480);
  assert.deepEqual(r.obstacles[0].Rect, { min: point(-480, -480), max: point(-450, -460) });
  place(s, "disc", point(315, 450));
  const handle = { ...s.selected, part: "radius" };
  assert.deepEqual(position(r, handle, 480), point(327, 450));
  move(r, handle, point(-480, -480), 480);
  assert.equal(r.obstacles[1].Disc.radius, 240);
  assert.deepEqual(position(r, handle, 480), point(75, 450));
  assert.throws(() => move(r, s.selected, point(481, 0), 480));
  assert.throws(() => place(s, "Villager", point(0, -481)));
  assert.throws(() => place({ ...s, zone: "town" }, "Villager", point(0, -241)));
  assert.ok(!Object.hasOwn(JSON.parse(encode(world)).forest, "radius"));
  world.version = 3;
  assert.throws(() => place(s, "Villager", point(241, 0)));
});

test("kit footprints account for rotation, map edges, openings and tree trunks", () => {
  const house = { model: "House", at: point(10, 10), yaw: 90, scale: 100 };
  assert.deepEqual(blocker(house, 240), { Rect: { min: point(-15, -20), max: point(35, 40) } });
  assert.deepEqual(blocker({ ...house, at: point(240, 240) }, 240).Rect.max, point(240, 240));
  assert.equal(blocker({ ...house, model: "Arch" }, 240), undefined);
  const tree = blocker({ ...house, model: "Pine", scale: 200 }, 240);
  assert.deepEqual(tree, { Disc: { center: point(10, 10), radius: 7 } });
  house.at.x = 15;
  assert.equal(tree.Disc.center.x, 10);
});

test("history and explicit authoring keep simulation links intact", () => {
  const s = scene(),
    history = new History();
  const original = structuredClone(s);
  place(s, "Enemy", point(10, 5));
  place(s, "waypoint", point(20, 1));
  assert.equal(s.world.town.patrols.at(-1).id, s.world.town.npcs.at(-1).id);
  history.record(original, s);
  const old = history.travel(s, false);
  assert.deepEqual(old, original);
  assert.deepEqual(history.travel(old, true), s);
  remove(s);
  assert.deepEqual(s.world.town.npcs, original.world.town.npcs);
  s.selected = {
    kind: "npc",
    index: s.world.town.npcs.findIndex((n) => n.id === s.world.quests[0].from),
  };
  assert.throws(() => remove(s), /Quest/);
  assert.equal(nextId([{ id: 64999 }, { id: 1 }], 64999), 2);
});

test("local writing context includes active and named biographies and excludes other detail", () => {
  const w = decode(starter);
  const text = localPrompt(w, "town", "Besuch bei Glockengießerin Oda", 2, false);
  const context = JSON.parse(text);
  assert.equal(context.steps, 2);
  assert.equal(context.reviseProfiles, false);
  assert.ok(text.includes(w.town.profiles[0].history.de));
  assert.ok(text.includes(w.dungeon.profiles[0].history.de));
  assert.ok(!text.includes(w.dungeon.profiles[1].history.de));
  assert.doesNotMatch(text, /equipped|voice|offers|obstacles|scenery/);
});

test("proposals build a detached candidate and cannot rewrite the world or mint IDs", () => {
  const w = decode(starter);
  const words = { de: "Ein Brief", en: "A letter" };
  const q = {
    title: words,
    description: words,
    from: 1,
    to: 2,
    win: true,
    enemy: 21,
    gold: 3,
    card: false,
  };
  const proposed = { quests: [q], profiles: [{ id: 1, history: words, personality: words }] };
  const out = propose(w, JSON.stringify(proposed));
  assert.equal(out.changes.length, 2);
  assert.equal(out.world.quests.length, w.quests.length + 1);
  assert.deepEqual(w, decode(starter));
  for (const bad of [
    { quests: [{ ...q, id: 77 }] },
    { town: {} },
    { quests: [{ ...q, from: 21 }] },
    { quests: [{ ...q, enemy: 1 }] },
    { quests: Array(9).fill(q) },
    {},
  ]) {
    assert.throws(() => propose(w, JSON.stringify(bad)));
  }
  assert.throws(() => propose(w, '{"__proto__":{"bad":true}}'));
  const prompt = promptFor(out.world, "town", "Brief");
  assert.match(prompt, /personality/);
  assert.match(prompt, /history/);
  assert.doesNotMatch(prompt, /voice|patrols|offers|obstacles/);
});
