import { test } from "node:test";
import assert from "node:assert/strict";
import { convertBase } from "../src/solution.ts";

test("converts between bases with uppercase output", () => {
  assert.equal(convertBase("255", 10, 16), "FF");
  assert.equal(convertBase("FF", 16, 10), "255");
  assert.equal(convertBase("1010", 2, 10), "10");
  assert.equal(convertBase("zz", 36, 10), "1295");
  assert.equal(convertBase("1295", 10, 36), "ZZ");
  assert.equal(convertBase("777", 8, 2), "111111111");
});

test("handles negative values and zero", () => {
  assert.equal(convertBase("-7f", 16, 2), "-1111111");
  assert.equal(convertBase("-255", 10, 16), "-FF");
  assert.equal(convertBase("-0", 10, 10), "0");
  assert.equal(convertBase("0", 10, 2), "0");
  assert.equal(convertBase("000", 2, 10), "0");
});

test("accepts lowercase and uppercase digits", () => {
  assert.equal(convertBase("aBc", 16, 10), "2748");
  assert.equal(convertBase("AbC", 16, 10), "2748");
  assert.equal(convertBase("Zz", 36, 36), "ZZ");
  assert.equal(convertBase("101", 2, 8), "5");
});

test("rejects invalid bases", () => {
  for (const base of [1, 37, 0, -2, 2.5]) {
    assert.throws(() => convertBase("10", base, 10), { message: "invalid base" }, String(base));
    assert.throws(() => convertBase("10", 10, base), { message: "invalid base" }, String(base));
  }
});

test("rejects malformed digits", () => {
  const bad: [string, number][] = [
    ["", 10],
    ["-", 10],
    [" 1", 10],
    ["+1", 10],
    ["1 ", 10],
    ["1_0", 10],
    ["2", 2],
    ["g", 16],
    ["1.0", 10],
    ["--1", 10],
  ];
  for (const [text, base] of bad) {
    assert.throws(
      () => convertBase(text, base, 10),
      { message: "invalid digits" },
      `${JSON.stringify(text)} base ${base}`,
    );
  }
});
