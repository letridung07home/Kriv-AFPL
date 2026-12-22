import { test } from "node:test";
import assert from "node:assert/strict";
import { rotateRight } from "../src/solution.ts";

test("rotates a square matrix", () => {
  const input = [
    [1, 2],
    [3, 4],
  ];
  assert.deepEqual(rotateRight(input), [
    [3, 1],
    [4, 2],
  ]);
  assert.deepEqual(input, [
    [1, 2],
    [3, 4],
  ]);
  const output = rotateRight(input);
  output[0][0] = 99;
  assert.deepEqual(input, [
    [1, 2],
    [3, 4],
  ]);
  assert.deepEqual(
    rotateRight([
      [1, 2, 3],
      [4, 5, 6],
      [7, 8, 9],
    ]),
    [
      [7, 4, 1],
      [8, 5, 2],
      [9, 6, 3],
    ],
  );
});

test("rotates a rectangular matrix", () => {
  assert.deepEqual(
    rotateRight([
      [1, 2, 3],
      [4, 5, 6],
    ]),
    [
      [4, 1],
      [5, 2],
      [6, 3],
    ],
  );
  assert.deepEqual(
    rotateRight([
      [1, 2],
      [3, 4],
      [5, 6],
    ]),
    [
      [5, 3, 1],
      [6, 4, 2],
    ],
  );
});

test("rotates a single row and single column", () => {
  assert.deepEqual(rotateRight([[1, 2, 3]]), [[1], [2], [3]]);
  assert.deepEqual(rotateRight([[1], [2], [3]]), [[3, 2, 1]]);
  assert.deepEqual(rotateRight([[7]]), [[7]]);
});

test("handles empty and single-cell matrices", () => {
  assert.deepEqual(rotateRight([]), []);
  assert.deepEqual(rotateRight([[]]), []);
  assert.deepEqual(rotateRight([[], []]), []);
  assert.deepEqual(rotateRight([[42]]), [[42]]);
});

test("rejects jagged rows", () => {
  assert.throws(
    () =>
      rotateRight([
        [1, 2],
        [3],
      ]),
    { message: "invalid matrix" },
  );
  assert.throws(() => rotateRight([[], [1]]), { message: "invalid matrix" });
  assert.throws(() => rotateRight([[1], [2, 3]]), { message: "invalid matrix" });
});
