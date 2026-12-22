import { test } from "node:test";
import assert from "node:assert/strict";
import { wrapText } from "../src/solution.ts";

test("returns no lines for empty text", () => {
  assert.deepEqual(wrapText("", 5), []);
  assert.deepEqual(wrapText("  \t\n\r ", 5), []);
  assert.deepEqual(wrapText("   ", 1), []);
});

test("wraps greedily at word boundaries", () => {
  assert.deepEqual(wrapText("the quick brown fox jumps over the lazy dog", 10), [
    "the quick",
    "brown fox",
    "jumps over",
    "the lazy",
    "dog",
  ]);
  assert.deepEqual(wrapText("a b c", 1), ["a", "b", "c"]);
  assert.deepEqual(wrapText("aa bb cc dd", 5), ["aa bb", "cc dd"]);
});

test("keeps long words on their own line", () => {
  assert.deepEqual(wrapText("a extraordinary b", 4), ["a", "extraordinary", "b"]);
  assert.deepEqual(wrapText("extraordinary", 4), ["extraordinary"]);
  assert.deepEqual(wrapText("tiny supercalifragilistic ok", 8), [
    "tiny",
    "supercalifragilistic",
    "ok",
  ]);
});

test("handles exact width and repeated spaces", () => {
  assert.deepEqual(wrapText("ab cd", 5), ["ab cd"]);
  assert.deepEqual(wrapText("abc de", 5), ["abc", "de"]);
  assert.deepEqual(wrapText("  one\t\ttwo   three\nfour ", 7), [
    "one two",
    "three",
    "four",
  ]);
});

test("rejects a non-positive width", () => {
  for (const bad of [0, -1, 2.5]) {
    assert.throws(() => wrapText("a", bad), { message: "invalid width" }, String(bad));
  }
});
