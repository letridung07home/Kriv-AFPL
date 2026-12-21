import { test } from "node:test";
import assert from "node:assert/strict";
import { allowRequest } from "../src/solution.ts";
import type { Clock, Limiter } from "../src/solution.ts";

function clockAt(ms: number): Clock {
  return { nowMs: () => ms };
}

test("follows the documented example", () => {
  const limiter: Limiter = { hits: [] };
  assert.equal(allowRequest(limiter, clockAt(0), 2, 1000), true);
  assert.deepEqual(limiter.hits, [0]);
  assert.equal(allowRequest(limiter, clockAt(100), 2, 1000), true);
  assert.deepEqual(limiter.hits, [0, 100]);
  assert.equal(allowRequest(limiter, clockAt(999), 2, 1000), false);
  assert.deepEqual(limiter.hits, [0, 100]);
  assert.equal(allowRequest(limiter, clockAt(1000), 2, 1000), true);
  assert.deepEqual(limiter.hits, [0, 100, 1000]);
});

test("expires hits at the window boundary", () => {
  const limiter: Limiter = { hits: [] };
  assert.equal(allowRequest(limiter, clockAt(10), 1, 500), true);
  assert.equal(allowRequest(limiter, clockAt(20), 1, 500), false);
  assert.equal(allowRequest(limiter, clockAt(510), 1, 500), true);
  assert.deepEqual(limiter.hits, [10, 510]);
});

test("slides the window over several hits", () => {
  const limiter: Limiter = { hits: [] };
  assert.equal(allowRequest(limiter, clockAt(0), 2, 100), true);
  assert.equal(allowRequest(limiter, clockAt(50), 2, 100), true);
  assert.equal(allowRequest(limiter, clockAt(60), 2, 100), false);
  assert.equal(allowRequest(limiter, clockAt(100), 2, 100), true);
  assert.equal(allowRequest(limiter, clockAt(101), 2, 100), false);
  assert.equal(allowRequest(limiter, clockAt(150), 2, 100), true);
  assert.deepEqual(limiter.hits, [0, 50, 100, 150]);
});

test("supports a larger limit and longer window", () => {
  const limiter: Limiter = { hits: [] };
  const times = [0, 10, 20, 30, 40, 1000, 1001, 1002];
  const results = times.map((t) => allowRequest(limiter, clockAt(t), 3, 100));
  assert.deepEqual(results, [true, true, true, false, false, true, true, true]);
  assert.deepEqual(limiter.hits, [0, 10, 20, 1000, 1001, 1002]);
});

test("rejections never change the hits", () => {
  const limiter: Limiter = { hits: [5, 6] };
  const before = JSON.stringify(limiter);
  assert.equal(allowRequest(limiter, clockAt(7), 2, 100), false);
  assert.equal(JSON.stringify(limiter), before);
});
