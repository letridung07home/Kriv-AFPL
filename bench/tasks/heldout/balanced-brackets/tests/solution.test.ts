import { test } from "node:test";
import assert from "node:assert/strict";
import { isBalanced } from "../src/solution.ts";

test("accepts empty and whitespace-only input", () => {
  assert.equal(isBalanced(""), true);
  assert.equal(isBalanced("   "), true);
  assert.equal(isBalanced(" \t\n\r "), true);
});

test("accepts balanced pairs and nesting", () => {
  assert.equal(isBalanced("()"), true);
  assert.equal(isBalanced("[]"), true);
  assert.equal(isBalanced("{}"), true);
  assert.equal(isBalanced("()[]{}"), true);
  assert.equal(isBalanced("([{}])"), true);
  assert.equal(isBalanced("{[()]}{}"), true);
  assert.equal(isBalanced(" ( [ ] ) "), true);
});

test("rejects mismatched or early closers", () => {
  assert.equal(isBalanced("(]"), false);
  assert.equal(isBalanced("([)]"), false);
  assert.equal(isBalanced(")("), false);
  assert.equal(isBalanced("}{"), false);
  assert.equal(isBalanced("())"), false);
});

test("rejects unclosed openers", () => {
  assert.equal(isBalanced("("), false);
  assert.equal(isBalanced("(()"), false);
  assert.equal(isBalanced("([{}]"), false);
  assert.equal(isBalanced("[{()}]"), true);
  assert.equal(isBalanced("{[}"), false);
});

test("rejects non-bracket characters", () => {
  assert.equal(isBalanced("(a)"), false);
  assert.equal(isBalanced("() 1"), false);
  assert.equal(isBalanced("{};"), false);
  assert.equal(isBalanced("() , ()"), false);
});
