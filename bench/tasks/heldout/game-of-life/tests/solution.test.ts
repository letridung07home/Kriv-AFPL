import { test } from "node:test";
import assert from "node:assert/strict";
import { nextGeneration } from "../src/solution.ts";

test("advances a blinker", () => {
  const horizontal = [
    [0, 0, 0],
    [1, 1, 1],
    [0, 0, 0],
  ];
  const vertical = [
    [0, 1, 0],
    [0, 1, 0],
    [0, 1, 0],
  ];
  assert.deepEqual(nextGeneration(horizontal), vertical);
  assert.deepEqual(nextGeneration(vertical), horizontal);
});

test("keeps a block still life", () => {
  const block = [
    [1, 1],
    [1, 1],
  ];
  assert.deepEqual(nextGeneration(block), block);
});

test("handles empty and single-cell grids", () => {
  assert.deepEqual(nextGeneration([]), []);
  assert.deepEqual(nextGeneration([[0]]), [[0]]);
  assert.deepEqual(nextGeneration([[1]]), [[0]]);
  assert.deepEqual(nextGeneration([[0, 0, 0]]), [[0, 0, 0]]);
  assert.deepEqual(nextGeneration([[]]), [[]]);
});

test("births a cell with three neighbours", () => {
  const start = [
    [1, 1, 0],
    [1, 0, 0],
    [0, 0, 0],
  ];
  const expected = [
    [1, 1, 0],
    [1, 1, 0],
    [0, 0, 0],
  ];
  assert.deepEqual(nextGeneration(start), expected);
});

test("rejects jagged or non-binary grids", () => {
  assert.throws(() => nextGeneration([[0, 1], [0]]), { message: "invalid grid" });
  assert.throws(() => nextGeneration([[0, 2]]), { message: "invalid grid" });
  assert.throws(() => nextGeneration([[0, -1]]), { message: "invalid grid" });
});

test("does not mutate the input", () => {
  const start = [
    [0, 0, 0],
    [1, 1, 1],
    [0, 0, 0],
  ];
  const copy = start.map((row) => [...row]);
  const result = nextGeneration(start);
  assert.deepEqual(start, copy);
  assert.notEqual(result, start);
  assert.notEqual(result[0], start[0]);
});
