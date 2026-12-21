import { test } from "node:test";
import assert from "node:assert/strict";
import { cacheSet, cacheGet } from "../src/solution.ts";
import type { Cache, Clock } from "../src/solution.ts";

function makeClock(start: number) {
  let now = start;
  return {
    clock: { nowMs: () => now } as Clock,
    set(value: number) {
      now = value;
    },
    advance(ms: number) {
      now += ms;
    },
  };
}

test("sets an entry with the expected expiry", () => {
  const { clock } = makeClock(1000);
  const cache: Cache = { entries: {} };
  cacheSet(cache, clock, "k", "a", 500);
  assert.deepEqual(cache.entries["k"], { value: "a", expiresAt: 1500 });
});

test("returns a value until it expires", () => {
  const { clock, advance } = makeClock(1000);
  const cache: Cache = { entries: {} };
  cacheSet(cache, clock, "k", "a", 500);
  assert.equal(cacheGet(cache, clock, "k"), "a");
  advance(498);
  assert.equal(cacheGet(cache, clock, "k"), "a");
  advance(1);
  assert.equal(cacheGet(cache, clock, "k"), "a");
  advance(1);
  assert.equal(cacheGet(cache, clock, "k"), null);
  advance(1000);
  assert.equal(cacheGet(cache, clock, "k"), null);
});

test("expires exactly at expiresAt", () => {
  const { clock, set } = makeClock(10);
  const cache: Cache = { entries: {} };
  cacheSet(cache, clock, "k", "v", 5);
  set(15);
  assert.equal(cacheGet(cache, clock, "k"), null);
  set(14);
  assert.equal(cacheGet(cache, clock, "k"), "v");
});

test("reading does not extend the lifetime", () => {
  const { clock, advance } = makeClock(1000);
  const cache: Cache = { entries: {} };
  cacheSet(cache, clock, "k", "a", 100);
  advance(50);
  assert.equal(cacheGet(cache, clock, "k"), "a");
  advance(50);
  assert.equal(cacheGet(cache, clock, "k"), null);
});

test("replaces existing entries", () => {
  const { clock, advance } = makeClock(0);
  const cache: Cache = { entries: {} };
  cacheSet(cache, clock, "k", "old", 100);
  advance(50);
  cacheSet(cache, clock, "k", "new", 1000);
  assert.deepEqual(cache.entries["k"], { value: "new", expiresAt: 1050 });
  assert.equal(cacheGet(cache, clock, "k"), "new");
  advance(999);
  assert.equal(cacheGet(cache, clock, "k"), "new");
  advance(1);
  assert.equal(cacheGet(cache, clock, "k"), null);
});

test("supports zero and negative TTL", () => {
  const { clock } = makeClock(500);
  const cache: Cache = { entries: {} };
  cacheSet(cache, clock, "zero", "a", 0);
  cacheSet(cache, clock, "neg", "b", -5);
  assert.equal(cacheGet(cache, clock, "zero"), null);
  assert.equal(cacheGet(cache, clock, "neg"), null);
});

test("keeps keys independent and does not change the cache on read", () => {
  const { clock, advance } = makeClock(100);
  const cache: Cache = { entries: {} };
  cacheSet(cache, clock, "a", "one", 100);
  cacheSet(cache, clock, "b", "two", 500);
  advance(200);
  const before = JSON.stringify(cache);
  assert.equal(cacheGet(cache, clock, "a"), null);
  assert.equal(cacheGet(cache, clock, "b"), "two");
  assert.equal(cacheGet(cache, clock, "missing"), null);
  assert.equal(JSON.stringify(cache), before);
});
