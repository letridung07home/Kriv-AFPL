import { test } from "node:test";
import assert from "node:assert/strict";
import { takeToken } from "../src/solution.ts";
import type { Bucket, Clock } from "../src/solution.ts";

function clockAt(ms: number): Clock {
  return { nowMs: () => ms };
}

function makeBucket(tokens: number, lastRefillMs: number): Bucket {
  return { tokens, lastRefillMs };
}

test("follows the documented example", () => {
  const bucket = makeBucket(2, 0);
  assert.equal(takeToken(bucket, clockAt(0), 2, 1, 1000), true);
  assert.deepEqual(bucket, { tokens: 1, lastRefillMs: 0 });
  assert.equal(takeToken(bucket, clockAt(500), 2, 1, 1000), true);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 0 });
  assert.equal(takeToken(bucket, clockAt(600), 2, 1, 1000), false);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 0 });
  assert.equal(takeToken(bucket, clockAt(1500), 2, 1, 1000), true);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 1000 });
  assert.equal(takeToken(bucket, clockAt(1999), 2, 1, 1000), false);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 1000 });
  assert.equal(takeToken(bucket, clockAt(2000), 2, 1, 1000), true);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 2000 });
});

test("refills on tick boundaries and caps at capacity", () => {
  const bucket = makeBucket(0, 0);
  assert.equal(takeToken(bucket, clockAt(999), 3, 1, 1000), false);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 0 });
  assert.equal(takeToken(bucket, clockAt(1000), 3, 1, 1000), true);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 1000 });
  assert.equal(takeToken(bucket, clockAt(5000), 3, 2, 1000), true);
  assert.deepEqual(bucket, { tokens: 2, lastRefillMs: 5000 });
  assert.equal(takeToken(bucket, clockAt(5000), 3, 2, 1000), true);
  assert.equal(takeToken(bucket, clockAt(5000), 3, 2, 1000), true);
  assert.equal(takeToken(bucket, clockAt(5000), 3, 2, 1000), false);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 5000 });
});

test("keeps leftover time after a refill", () => {
  const bucket = makeBucket(0, 0);
  assert.equal(takeToken(bucket, clockAt(2400), 2, 1, 1000), true);
  assert.deepEqual(bucket, { tokens: 1, lastRefillMs: 2000 });
  assert.equal(takeToken(bucket, clockAt(2999), 2, 1, 1000), true);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 2000 });
  assert.equal(takeToken(bucket, clockAt(3000), 2, 1, 1000), true);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 3000 });
  assert.equal(takeToken(bucket, clockAt(3999), 2, 1, 1000), false);
  assert.equal(takeToken(bucket, clockAt(4000), 2, 1, 1000), true);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 4000 });
});

test("rejects calls when empty without changing state", () => {
  const bucket = makeBucket(0, 100);
  assert.equal(takeToken(bucket, clockAt(1050), 2, 1, 1000), false);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 100 });
  assert.equal(takeToken(bucket, clockAt(1099), 2, 1, 1000), false);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 100 });
  assert.equal(takeToken(bucket, clockAt(1100), 2, 1, 1000), true);
  assert.deepEqual(bucket, { tokens: 0, lastRefillMs: 1100 });
});

test("rejects invalid bucket settings", () => {
  const bucket = makeBucket(2, 0);
  const bad: [number, number, number][] = [
    [0, 1, 1000],
    [2, 0, 1000],
    [2, 1, 0],
    [-1, 1, 1000],
    [2, -1, 1000],
    [2, 1, -1],
    [1.5, 1, 1000],
    [2, 1.5, 1000],
    [2, 1, 1000.5],
  ];
  for (const [capacity, refillPerTick, tickMs] of bad) {
    assert.throws(() => takeToken(bucket, clockAt(100), capacity, refillPerTick, tickMs), {
      message: "invalid bucket",
    });
    assert.deepEqual(bucket, { tokens: 2, lastRefillMs: 0 });
  }
});
