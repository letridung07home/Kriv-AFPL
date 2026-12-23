import { test } from "node:test";
import assert from "node:assert/strict";
import { nextPieces } from "../src/solution.ts";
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

function splitmixRng(seed: number, calls: number[] = []): Rng {
  const MASK = (1n << 64n) - 1n;
  let state = BigInt(seed) & MASK;
  return {
    nextInt(maxExclusive: number): number {
      calls.push(maxExclusive);
      const n = BigInt(maxExclusive);
      const limit = ((1n << 64n) / n) * n;
      for (;;) {
        state = (state + 0x9e3779b97f4a7c15n) & MASK;
        let z = state;
        z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK;
        z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK;
        z = (z ^ (z >> 31n)) & MASK;
        if (z < limit) return Number(z % n);
      }
    },
  };
}

test("follows the documented example", () => {
  const calls: number[] = [];
  const result = nextPieces(scriptedRng([0, 0, 0, 0, 0, 0], calls), 7);
  assert.deepEqual(result, ["J", "L", "O", "S", "T", "Z", "I"]);
  assert.deepEqual(calls, [7, 6, 5, 4, 3, 2]);
});

test("keeps the fixed order when every swap picks its own position", () => {
  const calls: number[] = [];
  const result = nextPieces(scriptedRng([6, 5, 4, 3, 2, 1], calls), 7);
  assert.deepEqual(result, ["I", "J", "L", "O", "S", "T", "Z"]);
  assert.deepEqual(calls, [7, 6, 5, 4, 3, 2]);
});

test("returns no pieces and makes no calls for zero count", () => {
  const calls: number[] = [];
  assert.deepEqual(nextPieces(scriptedRng([], calls), 0), []);
  assert.deepEqual(calls, []);
});

test("draws fewer than seven pieces from one bag", () => {
  const calls: number[] = [];
  assert.deepEqual(nextPieces(scriptedRng([0, 0, 0, 0, 0, 0], calls), 3), ["J", "L", "O"]);
  assert.deepEqual(calls, [7, 6, 5, 4, 3, 2]);
  const singleCalls: number[] = [];
  assert.deepEqual(nextPieces(scriptedRng([0, 0, 0, 0, 0, 0], singleCalls), 1), ["J"]);
  assert.deepEqual(singleCalls, [7, 6, 5, 4, 3, 2]);
});

test("starts a new bag after seven pieces", () => {
  const calls: number[] = [];
  const values = [0, 0, 0, 0, 0, 0, 6, 5, 4, 3, 2, 1];
  const result = nextPieces(scriptedRng(values, calls), 8);
  assert.deepEqual(result, ["J", "L", "O", "S", "T", "Z", "I", "I"]);
  assert.deepEqual(calls, [7, 6, 5, 4, 3, 2, 7, 6, 5, 4, 3, 2]);
});

test("draws two full bags from scripted calls", () => {
  const calls: number[] = [];
  const values = [0, 0, 0, 0, 0, 0, 1, 2, 3, 0, 1, 0];
  const result = nextPieces(scriptedRng(values, calls), 14);
  assert.deepEqual(result, ["J", "L", "O", "S", "T", "Z", "I", "T", "S", "Z", "I", "O", "L", "J"]);
  assert.deepEqual(calls, [7, 6, 5, 4, 3, 2, 7, 6, 5, 4, 3, 2]);
});

test("rejects a negative count before calling rng", () => {
  const calls: number[] = [];
  const rng = scriptedRng([], calls);
  assert.throws(() => nextPieces(rng, -1), { message: "invalid count" });
  assert.deepEqual(calls, []);
});

test("matches a deterministic seeded sequence", () => {
  const calls: number[] = [];
  const result = nextPieces(splitmixRng(42, calls), 14);
  assert.deepEqual(result, ["L", "S", "Z", "I", "O", "J", "T", "J", "S", "O", "T", "I", "Z", "L"]);
  assert.deepEqual(calls, [7, 6, 5, 4, 3, 2, 7, 6, 5, 4, 3, 2]);
  const firstCalls: number[] = [];
  assert.deepEqual(nextPieces(splitmixRng(42, firstCalls), 7), ["L", "S", "Z", "I", "O", "J", "T"]);
  assert.deepEqual(firstCalls, [7, 6, 5, 4, 3, 2]);
});
