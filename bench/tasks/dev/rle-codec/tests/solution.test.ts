import { test } from "node:test";
import assert from "node:assert/strict";
import { rleEncode, rleDecode } from "../src/solution.ts";

test("encodes runs with counts", () => {
  assert.equal(rleEncode("aaabbc"), "a3b2c1");
  assert.equal(rleEncode("a"), "a1");
  assert.equal(rleEncode(""), "");
});

test("decodes runs", () => {
  assert.equal(rleDecode("a3b2c1"), "aaabbc");
  assert.equal(rleDecode("a1"), "a");
  assert.equal(rleDecode(""), "");
});

test("handles long runs and spaces", () => {
  const text = "a".repeat(120) + "  b";
  const encoded = rleEncode(text);
  assert.equal(encoded, "a120 2b1");
  assert.equal(rleDecode(encoded), text);
});

test("round-trips mixed text", () => {
  const text = "zzzyyxxwwvvuuttssrrqqppoonnmmllkkjjiihhggffeeddccbbaa";
  assert.equal(rleDecode(rleEncode(text)), text);
});

test("rejects unsupported characters in encode", () => {
  assert.throws(() => rleEncode("a1"), { message: "invalid input" });
  assert.throws(() => rleEncode("a-b"), { message: "invalid input" });
  assert.throws(() => rleEncode("é"), { message: "invalid input" });
});

test("rejects invalid encodings in decode", () => {
  for (const bad of ["a", "3a", "a0", "a01", "a-1", "a1b", "1", "aa1", "a1 ", "a1!"]) {
    assert.throws(
      () => rleDecode(bad),
      { message: "invalid input" },
      `expected error for ${JSON.stringify(bad)}`,
    );
  }
});
