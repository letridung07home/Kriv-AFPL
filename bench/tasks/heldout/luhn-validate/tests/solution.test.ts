import { test } from "node:test";
import assert from "node:assert/strict";
import { luhnCheck } from "../src/solution.ts";

test("accepts valid card numbers", () => {
  assert.equal(luhnCheck("4539 1488 0343 6467"), true);
  assert.equal(luhnCheck("79927398713"), true);
  assert.equal(luhnCheck("49927398716"), true);
  assert.equal(luhnCheck("0000 0000 0000 0000"), true);
});

test("rejects numbers with a bad check digit", () => {
  assert.equal(luhnCheck("4539 1488 0343 6468"), false);
  assert.equal(luhnCheck("79927398710"), false);
  assert.equal(luhnCheck("79927398714"), false);
});

test("ignores spaces and hyphens", () => {
  assert.equal(luhnCheck("7992-7398-713"), true);
  assert.equal(luhnCheck(" 7992 7398-713 "), true);
  assert.equal(luhnCheck("79 9-2 7398 713"), true);
});

test("rejects non-digits and short input", () => {
  assert.equal(luhnCheck(""), false);
  assert.equal(luhnCheck("   "), false);
  assert.equal(luhnCheck("7"), false);
  assert.equal(luhnCheck("1-"), false);
  assert.equal(luhnCheck("7992739871a"), false);
  assert.equal(luhnCheck("7992739871.3"), false);
});
