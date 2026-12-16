import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  ancestry,
  assignAge,
  assignBeard,
  assignGender,
  assignOrigin,
  beards,
  bodyColors,
  canGrowBeard,
  canSculpt,
  colors,
  dress,
  DressingRoom,
  faces,
  faceGroups,
  facePresets,
  hairstyle,
  homeland,
  matches,
  origin,
  outfit,
  parts,
  places,
  presets,
  sculptFace,
  skinPalette,
  slots,
  species,
} from "../compiled/costume.js";
import { allNpcs, decode, encode, people } from "../compiled/world.js";

const starter = readFileSync(
  new URL("../../../crates/baylee-world-engine/content/sonnenhain.json", import.meta.url),
  "utf8",
);

test("each playable and NPC lineage has one distinct, in-bounds homeland tile", () => {
  const cells = new Set<string>();
  const names = new Set<string>();
  const suggestions = new Set<string>();
  const sizes: Record<string, number> = { a: 2, b: 2, c: 3, d: 3, e: 1 };
  for (const kind of Object.keys(ancestry)) {
    const [name, story] = places[kind];
    assert.ok(name.length > 0 && story.length > 0);
    names.add(name);
    suggestions.add(story);
    const { sheet, column, row, light } = homeland(kind);
    const positions = sizes[sheet] === 1 ? ["center"] :
      sizes[sheet] === 2 ? ["start", "end"] : ["start", "center", "end"];
    assert.ok(Object.hasOwn(sizes, sheet));
    assert.ok(positions.includes(column) && positions.includes(row), kind);
    assert.ok(light >= 0 && light <= 7);
    cells.add([sheet, column, row].join("/"));
  }
  assert.equal(cells.size, Object.keys(ancestry).length);
  assert.equal(names.size, cells.size);
  assert.equal(suggestions.size, cells.size);
  assert.deepEqual(homeland("Angel"), { sheet: "e", column: "center", row: "center", light: 0 });
});

test("legacy gender defaults do not change neutral enemy behaviour", () => {
  const source = JSON.parse(starter);
  const enemy = source.forest.npcs.find((n) => n.role === "Enemy");
  enemy.appearance.gender = "Neutral";
  enemy.disposition = "Neutral";
  const imported = decode(JSON.stringify(source)).forest.npcs.find((n) => n.id === enemy.id);
  assert.equal(imported.appearance.gender, "Masculine");
  assert.equal(imported.disposition, "Neutral");
});

test("age defaults to 30 and round-trips the youngest and oldest adult residents", () => {
  const source = decode(starter);
  const first = source.town.npcs[0];
  delete first.appearance.age;
  const room = new DressingRoom(source);
  const draft = room.actors.get(first.id);
  room.edit(first.id, (actor) => assignAge(actor, 30));
  assert.equal(room.past.length, 0);
  for (const years of [18, 80]) {
    room.edit(first.id, (actor) => assignAge(actor, years));
    assert.equal(decode(encode(room.world)).town.npcs[0].appearance.age, years);
  }
  for (const invalid of [-1, 17, 81, 34.8, NaN]) {
    assert.throws(() => assignAge(draft, invalid), RangeError);
  }
  room.travel();
  assert.equal(draft.appearance.age, 18);
  room.edit(first.id, (actor) => assignAge(actor, 30));
  assert.equal(room.changed.size, 0);
  assert.equal(draft.appearance.age, undefined);
  for (const legacy of [0, 30]) {
    first.appearance.age = legacy;
    assert.equal(decode(JSON.stringify(source)).town.npcs[0].appearance.age, undefined);
    assert.equal(JSON.parse(encode(source)).town.npcs[0].appearance.age, undefined);
  }
});

test("face sliders preserve wire order, reject out-of-range values and omit the neutral array", () => {
  const source = decode(starter);
  const actor = source.town.npcs[0];
  const selectors = Object.values(faceGroups).flatMap((group) => group.sliders.map(([axis]) => axis));
  assert.deepEqual(selectors, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
  const values = [-50, 50, 13, -2, 15, 5, 7, 12, 49, 18, -38, -7];
  selectors.forEach((axis) => sculptFace(actor, axis, values[axis]));
  assert.deepEqual(decode(encode(source)).town.npcs[0].appearance.sculpt, values);
  for (const invalid of [-51, 51, 2.5, NaN]) {
    assert.throws(() => sculptFace(actor, 1, invalid), RangeError);
  }
  assert.deepEqual(actor.appearance.sculpt, values);
  selectors.forEach((axis) => sculptFace(actor, axis, 0));
  assert.equal(actor.appearance.sculpt, undefined);
  actor.appearance.sculpt = Array(12).fill(0);
  assert.equal(JSON.parse(encode(source)).town.npcs[0].appearance.sculpt, undefined);
});

test("face edits belong to one resident and survive a temporary switch to a special head", () => {
  const source = decode(starter);
  const id = source.town.npcs[0].id;
  const room = new DressingRoom(source);
  const draft = room.actors.get(id);
  room.edit(id, (n) => sculptFace(n, 6, -32));
  assert.equal(room.changed.size, 1);
  assert.equal(source.town.npcs[0].appearance.sculpt, undefined);
  room.travel();
  assert.equal(room.changed.size, 0);
  room.travel(true);
  const expected = structuredClone(draft.appearance.sculpt);
  for (const key of Object.keys(ancestry)) {
    assignOrigin(draft, key);
    const enabled = Object.hasOwn(people, key) || ["Angel", "Demon", "Satyr", "Dryad"].includes(key);
    assert.equal(canSculpt(draft), enabled);
    if (!enabled) sculptFace(draft, 6, 0);
    assert.deepEqual(draft.appearance.sculpt, expected);
  }
  room.reset(id);
  assert.equal(room.changed.size, 0);
  assert.equal(draft.appearance.sculpt, undefined);
});

test("the fitting room limits haircuts and beards to the resident's actual lineage", () => {
  const actor = decode(starter).town.npcs[0];
  assert.equal(faces.length, 8);
  assert.equal(beards.length, 8);
  for (const key of Object.keys(ancestry)) {
    assignOrigin(actor, key);
    const hair = Object.hasOwn(people, key) || ["Angel", "Demon", "Satyr", "Dryad"].includes(key);
    const beard = ["Human", "Dwarf", "Elf", "Riverfolk", "Stoneborn", "Vampire"].includes(key);
    assignGender(actor, "Masculine");
    const cuts = hairstyle(actor)[1];
    assert.equal(cuts.length, hair ? 10 : 4);
    assert.equal(facePresets(actor).length, hair ? 8 : 4);
    assert.equal(canGrowBeard(actor), beard);
    assignBeard(actor, 7);
    assert.equal(actor.appearance.beard, beard ? 7 : undefined);
    assignGender(actor, "Feminine");
    assert.equal(canGrowBeard(actor), false);
    assert.equal(actor.appearance.beard, undefined);
    assert.equal(hairstyle(actor)[1].length, cuts.length);
    if (hair) assert.notDeepEqual(hairstyle(actor)[1], cuts);
  }
});

test("switching to a feathered resident clears incompatible features in one undo step", () => {
  const source = decode(starter);
  const actor = source.town.npcs[0];
  assignOrigin(actor, "Elf");
  assignGender(actor, "Masculine");
  actor.appearance.style = 9;
  const room = new DressingRoom(source);
  const draft = room.actors.get(actor.id);
  room.edit(actor.id, (n) => assignBeard(n, 6));
  assert.equal(room.changed.size, 1);
  room.edit(actor.id, (n) => assignOrigin(n, "Raven"));
  assert.equal(draft.appearance.beard, undefined);
  assert.equal(draft.appearance.style, 0);
  room.travel();
  assert.equal(draft.appearance.beard, 6);
  assert.equal(draft.appearance.style, 9);
  room.edit(actor.id, (n) => assignBeard(n, 0));
  assert.equal(room.changed.size, 0);
  assert.equal(draft.appearance.beard, undefined);
});

test("each lineage has six skin swatches, preserves clothes and uses its correct base", () => {
  const actor = decode(starter).town.npcs[0];
  const clothes = outfit(actor);
  assert.equal(Object.keys(ancestry).length, 27);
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
  assert.deepEqual(skinPalette("Foxfolk"), bodyColors.fox);
  assert.deepEqual(skinPalette("Riverfolk"), bodyColors.river);
  assert.deepEqual(skinPalette("Stoneborn"), bodyColors.stone);
  for (const key of ["Human", "Elf", "Dwarf", "Angel", "Satyr"])
    assert.deepEqual(skinPalette(key), bodyColors.skin);
  assert.equal(skinPalette("Fox")[0], "#d86320");
  assert.equal(skinPalette("Drake")[0], "#6958a1");
});

test("Foxfolk and the NPC fox have separate appearances and keep the same resident ID", () => {
  const source = decode(starter);
  const resident = source.town.npcs[0];
  const id = resident.id;
  assignOrigin(resident, "Fox");
  assert.equal(ancestry.Fox, "Fuchs");
  assert.equal(resident.costume.species, "Fox");
  assert.equal(canSculpt(resident), false);
  assignOrigin(resident, "Foxfolk");
  assignAge(resident, 42);
  sculptFace(resident, 4, -15);
  assert.equal(ancestry.Foxfolk, "Kitsune");
  assert.notDeepEqual(skinPalette("Fox"), skinPalette("Foxfolk"));
  const restored = decode(encode(source)).town.npcs[0];
  assert.equal(restored.id, id);
  assert.equal(restored.costume?.species, undefined);
  assert.equal(restored.appearance.people, "Foxfolk");
  assert.equal(restored.appearance.age, 42);
  assert.equal(restored.appearance.sculpt[4], -15);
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
