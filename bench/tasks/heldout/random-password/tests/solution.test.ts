import { test } from "node:test";
import assert from "node:assert/strict";
import { generatePassword } from "../src/solution.ts";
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

test("builds a password from the documented example", () => {
  const calls: number[] = [];
  const result = generatePassword(4, scriptedRng([0, 0, 1, 25, 2, 9, 3, 11], calls));
  assert.equal(result, "aZ9+");
  assert.deepEqual(calls, [4, 26, 4, 26, 4, 10, 4, 12]);
});

test("draws one class and one index per character", () => {
  const calls: number[] = [];
  const result = generatePassword(3, scriptedRng([3, 0, 0, 25, 2, 0], calls));
  assert.equal(result, "!z0");
  assert.deepEqual(calls, [4, 12, 4, 26, 4, 10]);
});

test("handles the minimum length and different script picks", () => {
  const calls: number[] = [];
  const rng = scriptedRng([1, 0, 2, 9, 0, 1], calls);
  assert.equal(generatePassword(1, rng), "A");
  assert.equal(generatePassword(2, rng), "9b");
  assert.deepEqual(calls, [4, 26, 4, 10, 4, 26]);
});

test("uses every character class", () => {
  const calls: number[] = [];
  const result = generatePassword(4, scriptedRng([0, 25, 1, 25, 2, 9, 3, 11], calls));
  assert.equal(result, "zZ9+");
  assert.deepEqual(calls, [4, 26, 4, 26, 4, 10, 4, 12]);
});

test("rejects an invalid length", () => {
  for (const length of [0, 65, -1, 1.5]) {
    const calls: number[] = [];
    assert.throws(
      () => generatePassword(length, scriptedRng([], calls)),
      { message: "invalid length" },
      String(length),
    );
    assert.deepEqual(calls, [], String(length));
  }
});
