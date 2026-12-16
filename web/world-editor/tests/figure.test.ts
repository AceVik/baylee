import { test } from "node:test";
import assert from "node:assert/strict";
import { decodeFigure } from "../compiled/preview.js";
import { triangle } from "./figure.ts";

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
