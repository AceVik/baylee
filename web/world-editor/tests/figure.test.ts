import { test } from "node:test";
import assert from "node:assert/strict";
import { decodeFigure, poseAt } from "../compiled/preview.js";
import { movingTriangle, skinTriangle, triangle } from "./figure.ts";

test("BFM3 skin coordinates share the packet and preserve BFM2 movement", () => {
  const bytes = skinTriangle(2);
  const { skin, rig } = decodeFigure(bytes);
  assert.equal(skin.first, 1);
  assert.equal(skin.uv.buffer, bytes);
  assert.deepEqual([...skin.uv], [6000, 6000, 59000, 6000]);
  assert.deepEqual(rig.frames, decodeFigure(movingTriangle()).rig.frames);
  assert.equal(decodeFigure(skinTriangle(0)).skin, undefined);
  assert.equal(decodeFigure(movingTriangle()).skin, undefined);
  const start = skin.uv.byteOffset - 8;
  for (const end of [start + 4, start + 9, bytes.byteLength - 1])
    assert.throws(() => decodeFigure(bytes.slice(0, end)), /Modelldaten/);
  for (const [first, count] of [[2, 2], [1, 0], [0, 0xffffffff]]) {
    const invalid = bytes.slice(0);
    const view = new DataView(invalid);
    view.setUint32(start, first, true);
    view.setUint32(start + 4, count, true);
    assert.throws(() => decodeFigure(invalid), /Modelldaten/);
  }
});

test("the joint clip moves only its own vertices and reuses a single looping pose", () => {
  const source = movingTriangle();
  const { rig } = decodeFigure(source);
  assert.deepEqual([...rig.joint], [0, 0, 1]);
  assert.equal(rig.frames.buffer, source);
  const first = poseAt(rig, 0);
  assert.equal(first[28], 0);
  assert.equal(poseAt(rig, 200), first);
  assert.equal(first[28], 0.25);
  assert.equal(poseAt(rig, 400)[28], 0.5);
  assert.equal(poseAt(rig, 600)[28], 0.25);
  assert.equal(poseAt(rig, 800)[28], 0);
  assert.equal(first[12], 0);
});

test("truncated clips, missing vertices and invalid joint transforms never reach WebGL", () => {
  const bytes = movingTriangle();
  assert.throws(() => decodeFigure(bytes.slice(0, -1)), /Modelldaten/);
  for (const [offset, value] of [[0, 0], [4, 1], [8, 0], [12, 2], [12, 4], [16, 0x7fc00000]]) {
    const corrupt = bytes.slice(0);
    new DataView(corrupt).setUint32(bytes.byteLength - 4 * 64 - 16 + offset, value, true);
    assert.throws(() => decodeFigure(corrupt), /Modelldaten/);
  }
});

test("the editor shares packed buffers and avoids WebGL's restart index", () => {
  for (const count of [3, 65535, 65536]) {
    const bytes = triangle(count);
    const mesh = decodeFigure(bytes);
    assert.equal(mesh.vertices.buffer, bytes);
    assert.equal(mesh.indices.buffer, bytes);
    assert.equal(mesh.indices.BYTES_PER_ELEMENT, count <= 65535 ? 2 : 4);
    assert.deepEqual([...mesh.indices], [0, 1, count - 1]);
    assert.equal(mesh.floor, 0);
    assert.equal(mesh.height, Math.fround(1.9));
    assert.equal(mesh.radius, Math.fround(0.7));
    assert.ok(bytes.byteLength < 8 + count * 36 + 12);
  }
});

test("bad mesh headers, triangle references and positions fail before upload", () => {
  const invalid = (bytes: ArrayBuffer) => assert.throws(() => decodeFigure(bytes), /Modelldaten/);
  invalid(new ArrayBuffer(8 * 1024 * 1024 + 1));
  invalid(triangle().slice(0, 8));
  invalid(triangle().slice(0, -1));
  for (const [offset, value] of [[0, 0], [4, 0xffffffff], [8, 2], [12, 0x7fc00000]]) {
    const bytes = triangle();
    new DataView(bytes).setUint32(offset, value, true);
    invalid(bytes);
  }
  const bytes = triangle();
  new DataView(bytes).setUint16(bytes.byteLength - 2, 3, true);
  invalid(bytes);
});
