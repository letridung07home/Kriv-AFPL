import { test } from "node:test";
import assert from "node:assert/strict";
import { addDeadline, popDue } from "../src/solution.ts";
import type { Clock, DeadlineQueue } from "../src/solution.ts";

function clockAt(ms: number): Clock {
  return { nowMs: () => ms };
}

function emptyQueue(): DeadlineQueue {
  return { items: [] };
}

test("adds items relative to the current time", () => {
  const queue = emptyQueue();
  addDeadline(queue, "a", 500, clockAt(1000));
  addDeadline(queue, "b", 0, clockAt(2000));
  assert.deepEqual(queue.items, [
    { name: "a", dueMs: 1500 },
    { name: "b", dueMs: 2000 },
  ]);
});

test("pops due items in deadline order", () => {
  const queue = emptyQueue();
  addDeadline(queue, "a", 500, clockAt(1000));
  addDeadline(queue, "b", 100, clockAt(1000));
  addDeadline(queue, "c", 2000, clockAt(1000));
  addDeadline(queue, "d", 0, clockAt(1200));
  assert.deepEqual(popDue(queue, clockAt(1499)), ["b", "d"]);
  assert.deepEqual(queue.items, [
    { name: "a", dueMs: 1500 },
    { name: "c", dueMs: 3000 },
  ]);
  assert.deepEqual(popDue(queue, clockAt(1500)), ["a"]);
  assert.deepEqual(popDue(queue, clockAt(1500)), []);
  assert.deepEqual(queue.items, [{ name: "c", dueMs: 3000 }]);
  assert.deepEqual(popDue(queue, clockAt(3000)), ["c"]);
  assert.deepEqual(queue.items, []);
});

test("breaks deadline ties by name", () => {
  const queue = emptyQueue();
  addDeadline(queue, "zeta", 100, clockAt(0));
  addDeadline(queue, "alpha", 100, clockAt(0));
  addDeadline(queue, "mid", 100, clockAt(0));
  addDeadline(queue, "beta", 50, clockAt(0));
  addDeadline(queue, "gamma", 100, clockAt(0));
  assert.deepEqual(popDue(queue, clockAt(100)), ["beta", "alpha", "gamma", "mid", "zeta"]);
  assert.deepEqual(queue.items, []);
});

test("keeps future items and uses an inclusive boundary", () => {
  const queue = emptyQueue();
  addDeadline(queue, "a", 100, clockAt(100));
  addDeadline(queue, "b", 101, clockAt(100));
  assert.deepEqual(popDue(queue, clockAt(199)), []);
  assert.deepEqual(queue.items, [
    { name: "a", dueMs: 200 },
    { name: "b", dueMs: 201 },
  ]);
  assert.deepEqual(popDue(queue, clockAt(200)), ["a"]);
  assert.deepEqual(queue.items, [{ name: "b", dueMs: 201 }]);
  assert.deepEqual(popDue(queue, clockAt(200)), []);
  assert.deepEqual(popDue(queue, clockAt(201)), ["b"]);
  assert.deepEqual(queue.items, []);
});

test("rejects negative delays", () => {
  const queue = emptyQueue();
  addDeadline(queue, "ok", 5, clockAt(10));
  assert.throws(() => addDeadline(queue, "bad", -1, clockAt(20)), { message: "invalid delay" });
  assert.throws(() => addDeadline(queue, "bad", 1.5, clockAt(20)), { message: "invalid delay" });
  assert.deepEqual(queue.items, [{ name: "ok", dueMs: 15 }]);
});
