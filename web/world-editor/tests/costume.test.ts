import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  ancestry,
  assignOrigin,
  bodyColors,
  colors,
  dress,
  DressingRoom,
  matches,
  origin,
  outfit,
  parts,
  presets,
  skinPalette,
  slots,
  species,
} from "../compiled/costume.js";
import { allNpcs, decode, encode, people } from "../compiled/world.js";

const starter = readFileSync(
  new URL("../../../crates/baylee-world-engine/content/sonnenhain.json", import.meta.url),
  "utf8",
);

test("legacy gender defaults do not change neutral enemy behaviour", () => {
  const source = JSON.parse(starter);
  const enemy = source.forest.npcs.find((n) => n.role === "Enemy");
  enemy.appearance.gender = "Neutral";
  enemy.disposition = "Neutral";
  const imported = decode(JSON.stringify(source)).forest.npcs.find((n) => n.id === enemy.id);
  assert.equal(imported.appearance.gender, "Masculine");
  assert.equal(imported.disposition, "Neutral");
});

test("each lineage has six skin swatches, preserves clothes and uses its correct base", () => {
  const actor = decode(starter).town.npcs[0];
  const clothes = outfit(actor);
  assert.equal(Object.keys(ancestry).length, 23);
  for (const key of Object.keys(ancestry)) {
    assignOrigin(actor, key);
    assert.equal(origin(actor), key);
    assert.equal(actor.appearance.people, Object.hasOwn(people, key) ? key : "Human");
    assert.equal(actor.costume?.species, Object.hasOwn(species, key) ? key : undefined);
    assert.deepEqual(outfit(actor), clothes);
    const palette = skinPalette(key);
    assert.equal(palette.length, 6);
    assert.equal(new Set(palette).size, 6);
    for (const color of palette) assert.match(color, /^#[0-9a-f]{6}$/);
  }
  assert.deepEqual(skinPalette("Catfolk"), bodyColors.fur);
  for (const key of ["Human", "Elf", "Dwarf", "Angel", "Satyr"])
    assert.deepEqual(skinPalette(key), bodyColors.skin);
  assert.equal(skinPalette("Fox")[0], "#d86320");
  assert.equal(skinPalette("Drake")[0], "#6958a1");
});

test("each complete outfit is valid across the cast and preserves gear, stock and biography", () => {
  const world = decode(starter);
  const original = encode(world);
  assert.equal(Object.keys(presets).length, 12);
  for (const [name, look] of Object.entries(presets)) {
    assert.equal(Object.keys(look).length, Object.keys(slots).length);
    for (const k of Object.keys(slots)) {
      assert.ok(Object.hasOwn(parts[k], look[k]), name + " / " + k);
      assert.notEqual(look[k], "Auto");
    }
    for (const actor of allNpcs(world)) {
      const sample = structuredClone(actor);
      dress(sample, look);
      assert.ok(matches(sample, look));
      assert.equal(origin(sample), origin(actor));
      delete sample.costume;
      const expected = structuredClone(actor);
      delete expected.costume;
      assert.deepEqual(sample, expected);
    }
  }
  for (const key of ["dye", "trim"])
    assert.deepEqual(Object.keys(colors[key]), Object.keys(parts[key]));
  assert.equal(encode(world), original);
});

test("sparse legacy figures can try looks and return to defaults with no pack changes", () => {
  const source = decode(starter);
  const first = source.town.npcs[0];
  delete first.costume;
  delete first.appearance.gender;
  delete first.appearance.face;
  delete first.appearance.physique;
  const room = new DressingRoom(source);
  room.edit(first.id, (n) => {
    Object.assign(n.appearance, { gender: "Masculine", face: 0, physique: 0 });
  });
  assert.equal(room.past.length, 0);
  room.edit(first.id, (n) => dress(n, presets.Winterfell));
  room.edit(first.id, (n) => dress(n, { dye: undefined, trim: undefined, coat: "Auto" }));
  assert.equal(room.changed.size, 0);
  assert.deepEqual(room.world, source);
});

test("staged history follows clothing across regions, isolates the source and discards stale redo", () => {
  const source = decode(starter);
  const original = encode(source);
  const first = source.town.npcs[0].id;
  const second = 24;
  const room = new DressingRoom(source);
  const recipient = room.actors.get(second);
  const lineage = origin(recipient);
  const equipped = structuredClone(recipient.equipped);
  room.edit(first, (n) => dress(n, presets.Salzkarawane));
  room.edit(second, (n) => dress(n, outfit(room.actors.get(first))));
  assert.equal(origin(recipient), lineage);
  assert.deepEqual(recipient.equipped, equipped);
  assert.equal(room.changed.size, 2);
  assert.equal(room.travel(), second);
  assert.deepEqual(recipient, room.originals.get(second));
  assert.equal(room.travel(), first);
  assert.deepEqual(room.world, source);
  assert.equal(room.travel(true), first);
  room.reset(first);
  assert.equal(room.travel(true), undefined);
  assert.equal(room.changed.size, 0);
  assert.equal(encode(source), original);
});
