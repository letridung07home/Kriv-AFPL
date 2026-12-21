import { test } from "node:test";
import assert from "node:assert/strict";
import { lruSet, lruGet, lruDelete } from "../src/solution.ts";
import type { Clock, LruCache } from "../src/solution.ts";

function makeClock(start: number) {
  let now = start;
  return {
    clock: { nowMs: () => now } as Clock,
    advance(ms: number) {
      now += ms;
    },
  };
}

function keys(cache: LruCache): string[] {
  return cache.entries.map((e) => e.key);
}

test("evicts the least recently used entry and refreshes recency on get", () => {
  const { clock } = makeClock(0);
  const cache: LruCache = { capacity: 2, entries: [] };
  lruSet(cache, clock, "a", "1", 1000);
  lruSet(cache, clock, "b", "2", 1000);
  assert.deepEqual(keys(cache), ["a", "b"]);
  assert.equal(lruGet(cache, clock, "a"), "1");
  assert.deepEqual(keys(cache), ["b", "a"]);
  lruSet(cache, clock, "c", "3", 1000);
  assert.deepEqual(keys(cache), ["a", "c"]);
  assert.equal(lruGet(cache, clock, "b"), null);
  assert.equal(lruGet(cache, clock, "a"), "1");
  assert.deepEqual(keys(cache), ["c", "a"]);
  assert.deepEqual(cache.entries[0], { key: "c", value: "3", expiresAt: 1000 });
});

test("purges expired entries before capacity checks", () => {
  const { clock, advance } = makeClock(0);
  const cache: LruCache = { capacity: 3, entries: [] };
  lruSet(cache, clock, "a", "1", 100);
  lruSet(cache, clock, "b", "2", 500);
  lruSet(cache, clock, "c", "3", 200);
  advance(100);
  assert.equal(lruGet(cache, clock, "a"), null);
  assert.deepEqual(keys(cache), ["b", "c"]);
  lruSet(cache, clock, "d", "4", 500);
  assert.deepEqual(keys(cache), ["b", "c", "d"]);
  advance(100);
  assert.equal(lruGet(cache, clock, "b"), "2");
  assert.deepEqual(keys(cache), ["d", "b"]);
});

test("setting an existing key replaces the value and refreshes recency", () => {
  const { clock } = makeClock(0);
  const cache: LruCache = { capacity: 2, entries: [] };
  lruSet(cache, clock, "a", "1", 1000);
  lruSet(cache, clock, "b", "2", 1000);
  lruSet(cache, clock, "a", "9", 1000);
  assert.deepEqual(keys(cache), ["b", "a"]);
  assert.equal(lruGet(cache, clock, "a"), "9");
  assert.equal(lruGet(cache, clock, "b"), "2");
  assert.deepEqual(keys(cache), ["a", "b"]);
  lruSet(cache, clock, "c", "3", 1000);
  assert.deepEqual(keys(cache), ["b", "c"]);
  assert.equal(lruGet(cache, clock, "a"), null);
});

test("handles zero and negative TTL without evicting", () => {
  const { clock } = makeClock(0);
  const cache: LruCache = { capacity: 2, entries: [] };
  lruSet(cache, clock, "a", "1", 1000);
  lruSet(cache, clock, "b", "2", 1000);
  lruSet(cache, clock, "a", "x", 0);
  assert.deepEqual(keys(cache), ["b"]);
  assert.equal(lruGet(cache, clock, "a"), null);
  lruSet(cache, clock, "b", "y", 1000);
  lruSet(cache, clock, "a", "z", 1000);
  assert.deepEqual(keys(cache), ["b", "a"]);
  lruSet(cache, clock, "q", "nope", -5);
  assert.deepEqual(keys(cache), ["b", "a"]);
  assert.equal(lruGet(cache, clock, "q"), null);
});

test("expires exactly at expiresAt and get does not extend TTL", () => {
  const { clock, advance } = makeClock(0);
  const cache: LruCache = { capacity: 2, entries: [] };
  lruSet(cache, clock, "a", "v", 100);
  lruSet(cache, clock, "b", "w", 1000);
  advance(99);
  assert.equal(lruGet(cache, clock, "a"), "v");
  assert.deepEqual(keys(cache), ["b", "a"]);
  advance(1);
  assert.equal(lruGet(cache, clock, "a"), null);
  assert.deepEqual(keys(cache), ["b"]);
});

test("delete removes expired entries and reports presence", () => {
  const { clock, advance } = makeClock(0);
  const cache: LruCache = { capacity: 2, entries: [] };
  lruSet(cache, clock, "a", "1", 10);
  lruSet(cache, clock, "b", "2", 1000);
  advance(100);
  assert.equal(lruDelete(cache, clock, "a"), true);
  assert.deepEqual(keys(cache), ["b"]);
  assert.equal(lruDelete(cache, clock, "a"), false);
  assert.equal(lruDelete(cache, clock, "missing"), false);
  assert.deepEqual(keys(cache), ["b"]);
  assert.equal(lruDelete(cache, clock, "b"), true);
  assert.deepEqual(keys(cache), []);
});

test("stores empty strings as values", () => {
  const { clock } = makeClock(0);
  const cache: LruCache = { capacity: 1, entries: [] };
  lruSet(cache, clock, "k", "", 100);
  assert.equal(lruGet(cache, clock, "k"), "");
  assert.notEqual(lruGet(cache, clock, "k"), null);
});
