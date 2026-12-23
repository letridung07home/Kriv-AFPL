import { test } from "node:test";
import assert from "node:assert/strict";
import { scheduleIntervals } from "../src/solution.ts";
import type { Interval } from "../src/solution.ts";

function interval(id: string, start: number, end: number, weight: number): Interval {
  return { id, start, end, weight };
}

test("follows the documented example", () => {
  const intervals = [
    interval("a", 1, 4, 3),
    interval("b", 0, 2, 2),
    interval("c", 3, 6, 4),
    interval("d", 4, 7, 5),
  ];
  assert.deepEqual(scheduleIntervals(intervals), ["a", "d"]);
});

test("prefers the best combination over greedy picks", () => {
  const intervals = [
    interval("a", 0, 10, 10),
    interval("b", 0, 4, 5),
    interval("c", 4, 8, 5),
    interval("d", 8, 12, 5),
  ];
  assert.deepEqual(scheduleIntervals(intervals), ["b", "c", "d"]);
  const tie = [
    interval("a", 0, 10, 10),
    interval("b", 0, 4, 5),
    interval("c", 4, 8, 5),
  ];
  assert.deepEqual(scheduleIntervals(tie), ["a"]);
});

test("allows touching intervals and rejects overlapping ones", () => {
  const chain = [
    interval("a", 0, 2, 1),
    interval("b", 2, 4, 1),
    interval("c", 4, 6, 1),
  ];
  assert.deepEqual(scheduleIntervals(chain), ["a", "b", "c"]);
  const middle = [
    interval("a", 0, 2, 1),
    interval("b", 2, 4, 1),
    interval("d", 1, 3, 10),
  ];
  assert.deepEqual(scheduleIntervals(middle), ["d"]);
  const overlap = [interval("b", 0, 3, 5), interval("a", 2, 5, 5)];
  assert.deepEqual(scheduleIntervals(overlap), ["a"]);
});

test("breaks weight ties by fewer intervals", () => {
  const first = [
    interval("a", 0, 6, 5),
    interval("b", 0, 2, 2),
    interval("c", 2, 4, 3),
  ];
  assert.deepEqual(scheduleIntervals(first), ["a"]);
  const second = [
    interval("x", 0, 10, 10),
    interval("y", 0, 3, 4),
    interval("z", 3, 6, 4),
    interval("w", 6, 10, 2),
  ];
  assert.deepEqual(scheduleIntervals(second), ["x"]);
});

test("breaks equal weight and count ties by smaller ids", () => {
  const first = [
    interval("b1", 0, 3, 5),
    interval("b2", 3, 6, 5),
    interval("a1", 0, 2, 5),
    interval("a2", 2, 4, 5),
  ];
  assert.deepEqual(scheduleIntervals(first), ["a1", "a2"]);
  const second = [
    interval("z1", 0, 3, 4),
    interval("z2", 3, 6, 4),
    interval("a1", 0, 2, 4),
    interval("a2", 2, 6, 4),
  ];
  assert.deepEqual(scheduleIntervals(second), ["a1", "a2"]);
});

test("handles negative coordinates and chain ties", () => {
  const intervals = [
    interval("a", -10, -5, 3),
    interval("b", -5, 0, 4),
    interval("c", 0, 5, 2),
    interval("d", -3, 2, 6),
  ];
  assert.deepEqual(scheduleIntervals(intervals), ["a", "d"]);
  const below = [interval("b", -2, 1, 7), interval("a", -5, -2, 7)];
  assert.deepEqual(scheduleIntervals(below), ["a", "b"]);
});

test("rejects invalid intervals", () => {
  const invalid: Interval[] = [
    interval("", 0, 1, 1),
    interval("a", 1, 1, 1),
    interval("a", 2, 1, 1),
    interval("a", 0, 2, 0),
    interval("a", 0, 2, -3),
  ];
  for (const item of invalid) {
    assert.throws(() => scheduleIntervals([item]), { message: "invalid interval" });
  }
  assert.throws(
    () => scheduleIntervals([interval("ok", 0, 1, 10), interval("bad", 2, 1, 1)]),
    { message: "invalid interval" },
  );
  assert.throws(
    () => scheduleIntervals([interval("a", 0, 1, 1), interval("a", 5, 5, 1)]),
    { message: "invalid interval" },
  );
});

test("rejects duplicate ids", () => {
  assert.throws(
    () => scheduleIntervals([interval("a", 0, 1, 1), interval("a", 2, 3, 2)]),
    { message: "duplicate id" },
  );
  assert.throws(
    () =>
      scheduleIntervals([
        interval("x", 0, 5, 3),
        interval("y", 0, 2, 1),
        interval("x", 0, 2, 1),
      ]),
    { message: "duplicate id" },
  );
});

test("handles empty, single, and unsorted inputs", () => {
  assert.deepEqual(scheduleIntervals([]), []);
  assert.deepEqual(scheduleIntervals([interval("only", 4, 9, 3)]), ["only"]);
  const unsorted = [
    interval("x", 0, 2, 1),
    interval("a", 2, 4, 1),
    interval("m", 4, 6, 1),
  ];
  assert.deepEqual(scheduleIntervals(unsorted), ["a", "m", "x"]);
});
