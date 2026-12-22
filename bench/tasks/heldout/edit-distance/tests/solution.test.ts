import { test } from "node:test";
import assert from "node:assert/strict";
import { editDistance } from "../src/solution.ts";

test("returns zero for identical strings", () => {
  assert.equal(editDistance("", ""), 0);
  assert.equal(editDistance("abc", "abc"), 0);
  assert.equal(editDistance("hello", "hello"), 0);
});

test("counts edits between words", () => {
  assert.equal(editDistance("kitten", "sitting"), 3);
  assert.equal(editDistance("flaw", "lawn"), 2);
});

test("handles empty strings", () => {
  assert.equal(editDistance("", "abc"), 3);
  assert.equal(editDistance("abc", ""), 3);
  assert.equal(editDistance("", "x"), 1);
});

test("prefers substitutions and combinations", () => {
  assert.equal(editDistance("abc", "abxy"), 2);
  assert.equal(editDistance("book", "back"), 2);
  assert.equal(editDistance("saturday", "sunday"), 3);
});

test("handles repeated characters", () => {
  assert.equal(editDistance("aaaa", "aa"), 2);
  assert.equal(editDistance("abab", "baba"), 2);
  assert.equal(editDistance("aaaa", "bbbb"), 4);
});
