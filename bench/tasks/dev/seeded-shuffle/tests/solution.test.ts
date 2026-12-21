import { test } from "node:test";
import assert from "node:assert/strict";
import { seededShuffle } from "../src/solution.ts";
import type { Rng } from "../src/solution.ts";

function scriptedRng(values: number[], calls: number[] = []): Rng {
  let index = 0;
  return {
    nextInt(maxExclusive: number): number {
      calls.push(maxExclusive);
      if (index >= values.length) throw new Error("rng called more times than expected");
      if (!Number.isInteger(maxExclusive) || maxExclusive < 2) {
        throw new Error(`unexpected maxExclusive ${maxExclusive}`);
      }
      const value = values[index];
      index += 1;
      if (!Number.isInteger(value) || value < 0 || value >= maxExclusive) {
        throw new Error(`bad rng value ${value} for max ${maxExclusive}`);
      }
      return value;
    },
  };
}

test("follows the documented example", () => {
  const calls: number[] = [];
  const result = seededShuffle([1, 2, 3], scriptedRng([0, 0], calls));
  assert.deepEqual(result, [2, 3, 1]);
  assert.deepEqual(calls, [3, 2]);
});

test("keeps order when every swap picks the same index", () => {
  const calls: number[] = [];
  const result = seededShuffle([1, 2, 3], scriptedRng([2, 1], calls));
  assert.deepEqual(result, [1, 2, 3]);
  assert.deepEqual(calls, [3, 2]);
});

test("shuffles four elements with the right call order", () => {
  const calls: number[] = [];
  const result = seededShuffle([1, 2, 3, 4], scriptedRng([0, 2, 0], calls));
  assert.deepEqual(result, [2, 4, 3, 1]);
  assert.deepEqual(calls, [4, 3, 2]);
});

test("shuffles another four-element case", () => {
  const calls: number[] = [];
  const result = seededShuffle([10, 20, 30, 40], scriptedRng([0, 1, 0], calls));
  assert.deepEqual(result, [30, 40, 20, 10]);
  assert.deepEqual(calls, [4, 3, 2]);
});

test("does not call rng for small lists", () => {
  const calls: number[] = [];
  assert.deepEqual(seededShuffle([], scriptedRng([], calls)), []);
  assert.deepEqual(seededShuffle([7], scriptedRng([], calls)), [7]);
  assert.deepEqual(calls, []);
});

test("returns a new array and does not change the input", () => {
  const items = [5, 6, 7];
  const result = seededShuffle(items, scriptedRng([0, 0]));
  assert.deepEqual(items, [5, 6, 7]);
  assert.notEqual(result, items);
  const single = [9];
  assert.notEqual(seededShuffle(single, scriptedRng([])), single);
});
