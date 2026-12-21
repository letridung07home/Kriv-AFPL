import { test } from "node:test";
import assert from "node:assert/strict";
import { jsonDeepEqual } from "../src/solution.ts";

test("compares primitive values", () => {
  assert.equal(jsonDeepEqual(null, null), true);
  assert.equal(jsonDeepEqual(true, true), true);
  assert.equal(jsonDeepEqual(false, true), false);
  assert.equal(jsonDeepEqual(1, 1), true);
  assert.equal(jsonDeepEqual(1, 1.0), true);
  assert.equal(jsonDeepEqual(1, "1"), false);
  assert.equal(jsonDeepEqual(null, false), false);
  assert.equal(jsonDeepEqual("a", "a"), true);
  assert.equal(jsonDeepEqual("a", "b"), false);
});

test("compares arrays in order", () => {
  assert.equal(jsonDeepEqual([], []), true);
  assert.equal(jsonDeepEqual([1, 2, 3], [1, 2, 3]), true);
  assert.equal(jsonDeepEqual([1, 2], [2, 1]), false);
  assert.equal(jsonDeepEqual([1, 2], [1, 2, 3]), false);
  assert.equal(jsonDeepEqual([null, true], [null, true]), true);
});

test("ignores object key order", () => {
  assert.equal(jsonDeepEqual({ a: 1, b: [true, null] }, { b: [true, null], a: 1 }), true);
  assert.equal(jsonDeepEqual({}, {}), true);
  assert.equal(jsonDeepEqual({ a: 1 }, { a: 1, b: 2 }), false);
  assert.equal(jsonDeepEqual({ a: 1, b: 2 }, { a: 1 }), false);
  assert.equal(jsonDeepEqual({ a: 1 }, { a: 2 }), false);
});

test("compares nested mixed values", () => {
  const left = { users: [{ id: "a", tags: ["x", "y"] }, { id: "b", tags: [] }], ok: true };
  const right = { ok: true, users: [{ tags: ["x", "y"], id: "a" }, { tags: [], id: "b" }] };
  assert.equal(jsonDeepEqual(left, right), true);
  const changed = { ok: true, users: [{ tags: ["x", "z"], id: "a" }, { tags: [], id: "b" }] };
  assert.equal(jsonDeepEqual(left, changed), false);
});

test("rejects different kinds with matching contents", () => {
  assert.equal(jsonDeepEqual([], {}), false);
  assert.equal(jsonDeepEqual({ "0": "a" }, ["a"]), false);
  assert.equal(jsonDeepEqual({ a: { b: 1 } }, { a: [1] }), false);
});
