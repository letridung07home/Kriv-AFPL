import { test } from "node:test";
import assert from "node:assert/strict";
import { diffLines } from "../src/solution.ts";
import type { DiffOp } from "../src/solution.ts";

const eq = (line: string): DiffOp => ({ kind: "equal", line });
const del = (line: string): DiffOp => ({ kind: "delete", line });
const ins = (line: string): DiffOp => ({ kind: "insert", line });

test("handles empty inputs and equal lists", () => {
  assert.deepEqual(diffLines([], []), []);
  assert.deepEqual(diffLines(["a"], ["a"]), [eq("a")]);
  assert.deepEqual(diffLines(["a", "b"], ["a", "b"]), [eq("a"), eq("b")]);
});

test("inserts and deletes around common lines", () => {
  assert.deepEqual(diffLines(["a", "b", "c"], ["a", "c"]), [eq("a"), del("b"), eq("c")]);
  assert.deepEqual(diffLines(["a", "c"], ["a", "b", "c"]), [eq("a"), ins("b"), eq("c")]);
  assert.deepEqual(diffLines([], ["x"]), [ins("x")]);
  assert.deepEqual(diffLines(["x"], []), [del("x")]);
});

test("prefers delete on LCS ties", () => {
  assert.deepEqual(diffLines(["x"], ["y"]), [del("x"), ins("y")]);
  assert.deepEqual(diffLines(["old", "keep"], ["new", "keep"]), [
    del("old"),
    ins("new"),
    eq("keep"),
  ]);
  assert.deepEqual(diffLines(["a", "b"], ["b", "a"]), [del("a"), eq("b"), ins("a")]);
});

test("interleaves inserts with matches", () => {
  assert.deepEqual(diffLines(["a", "b", "c"], ["a", "x", "b", "y", "c"]), [
    eq("a"),
    ins("x"),
    eq("b"),
    ins("y"),
    eq("c"),
  ]);
});

test("handles repeated lines deterministically", () => {
  assert.deepEqual(diffLines(["a", "a"], ["a"]), [eq("a"), del("a")]);
  assert.deepEqual(diffLines(["a"], ["a", "a"]), [eq("a"), ins("a")]);
  assert.deepEqual(diffLines(["a", "b", "a"], ["a", "a"]), [eq("a"), del("b"), eq("a")]);
});

test("does not change the input arrays", () => {
  const a = ["a", "b"];
  const b = ["b", "a"];
  diffLines(a, b);
  assert.deepEqual(a, ["a", "b"]);
  assert.deepEqual(b, ["b", "a"]);
});
