import { test } from "node:test";
import assert from "node:assert/strict";
import { shiftText } from "../src/solution.ts";

test("shifts letters and keeps case", () => {
  assert.equal(shiftText("Attack at Dawn", 3), "Dwwdfn dw Gdzq");
  assert.equal(shiftText("Hello, World!", 1), "Ifmmp, Xpsme!");
  assert.equal(shiftText("zZ", 1), "aA");
});

test("handles negative and large shifts", () => {
  assert.equal(shiftText("abc", -1), "zab");
  assert.equal(shiftText("abc", -27), "zab");
  assert.equal(shiftText("xyz", 3), "abc");
  assert.equal(shiftText("ABC", 52), "ABC");
  assert.equal(shiftText("AbC", -28), "YzA");
});

test("leaves other characters unchanged", () => {
  assert.equal(shiftText("Hi, 42! _-", 5), "Mn, 42! _-");
  assert.equal(shiftText("1234567890", 17), "1234567890");
  assert.equal(shiftText("", 9), "");
  assert.equal(shiftText("a b\tc\nd", 1), "b c\td\ne");
});

test("zero and full rotations return the same text", () => {
  assert.equal(shiftText("Hi, 42!", 0), "Hi, 42!");
  assert.equal(shiftText("Hello, World!", 26), "Hello, World!");
  assert.equal(shiftText("abcXYZ", 52), "abcXYZ");
  assert.equal(shiftText("abcXYZ", -26), "abcXYZ");
});
