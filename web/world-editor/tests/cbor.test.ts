import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { decodePacket, encodePacket } from "../compiled/cbor.js";

test("RFC 8949 examples and the complete starter use named CBOR values", () => {
  for (const [value, hex] of [
    [{ a: 1, b: [2, 3] }, "a26161016162820203"],
    [[false, true, null], "83f4f5f6"],
    [[-1, -24, -25, -1000], "84203738183903e7"],
    [[24, 256, 65536], "8318181901001a00010000"],
    ["ü", "62c3bc"],
  ] as const) {
    assert.equal(Buffer.from(encodePacket(value)).toString("hex"), hex);
    assert.equal(JSON.stringify(decodePacket(Buffer.from(hex, "hex"))), JSON.stringify(value));
  }
  const starter = JSON.parse(readFileSync(
    new URL("../../../crates/baylee-world-engine/content/sonnenhain.json", import.meta.url), "utf8",
  ));
  const bytes = encodePacket(starter);
  assert.ok(bytes.length < Buffer.byteLength(JSON.stringify(starter)));
  assert.equal(JSON.stringify(decodePacket(bytes)), JSON.stringify(starter));
});

test("invalid UTF-8, duplicate keys, overflow, nesting, tags and trailing data fail closed", () => {
  for (const hex of ["", "61ff", "a2616101616102", "1a00", "9affffffff", "810100", "c101",
    "9fff", "a10101", "81".repeat(49) + "00"]) {
    assert.throws(() => decodePacket(Buffer.from(hex, "hex")));
  }
  for (const bad of [Infinity, NaN, 0.5, 2 ** 32, "\ud800", "x".repeat(524288)]) {
    assert.throws(() => encodePacket(bad));
  }
  assert.throws(() => decodePacket(new Uint8Array(524289)));
});
