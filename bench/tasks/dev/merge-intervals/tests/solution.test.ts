import { test } from "node:test";
import assert from "node:assert/strict";
import { mergeIntervals } from "../src/solution.ts";

test("returns an empty list for no intervals", () => {
  assert.deepEqual(mergeIntervals([]), []);
});

test("merges overlapping intervals and sorts them", () => {
  assert.deepEqual(
    mergeIntervals([
      [1, 3],
      [2, 6],
      [8, 10],
      [15, 18],
    ]),
    [
      [1, 6],
      [8, 10],
      [15, 18],
    ],
  );
});

test("merges intervals that touch at one point", () => {
  assert.deepEqual(
    mergeIntervals([
      [1, 4],
      [4, 5],
    ]),
    [[1, 5]],
  );
});

test("keeps separate intervals that do not touch", () => {
  assert.deepEqual(
    mergeIntervals([
      [5, 7],
      [1, 2],
      [3, 4],
    ]),
    [
      [1, 2],
      [3, 4],
      [5, 7],
    ],
  );
});

test("handles unsorted and contained intervals", () => {
  assert.deepEqual(
    mergeIntervals([
      [5, 7],
      [1, 3],
      [2, 4],
    ]),
    [
      [1, 4],
      [5, 7],
    ],
  );
  assert.deepEqual(
    mergeIntervals([
      [1, 10],
      [2, 3],
      [4, 5],
    ]),
    [[1, 10]],
  );
});

test("merges duplicate intervals", () => {
  assert.deepEqual(
    mergeIntervals([
      [1, 2],
      [1, 2],
    ]),
    [[1, 2]],
  );
  assert.deepEqual(
    mergeIntervals([
      [1, 1],
      [1, 1],
      [2, 2],
    ]),
    [
      [1, 1],
      [2, 2],
    ],
  );
});

test("rejects an interval whose start is after its end", () => {
  assert.throws(
    () =>
      mergeIntervals([
        [1, 2],
        [5, 4],
      ]),
    { message: "invalid interval" },
  );
});

test("does not change the input", () => {
  const input: [number, number][] = [
    [3, 4],
    [1, 2],
    [2, 3],
  ];
  const copy = input.map((pair) => [pair[0], pair[1]]);
  mergeIntervals(input);
  assert.deepEqual(input, copy);
});
