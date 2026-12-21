import { test } from "node:test";
import assert from "node:assert/strict";
import { nextRuns } from "../src/solution.ts";
import type { Clock } from "../src/solution.ts";

function clockAt(ms: number): Clock {
  return { nowMs: () => ms };
}

test("returns the next matching minutes", () => {
  const now = Date.UTC(2026, 0, 5, 10, 7, 30);
  assert.deepEqual(nextRuns(clockAt(now), "*/15 * * * *", 3), [
    Date.UTC(2026, 0, 5, 10, 15),
    Date.UTC(2026, 0, 5, 10, 30),
    Date.UTC(2026, 0, 5, 10, 45),
  ]);
});

test("requires the next minute to be strictly after now", () => {
  const now = Date.UTC(2026, 0, 1, 0, 0, 0);
  assert.deepEqual(nextRuns(clockAt(now), "0 0 * * *", 2), [
    Date.UTC(2026, 0, 2, 0, 0),
    Date.UTC(2026, 0, 3, 0, 0),
  ]);
  const midMinute = Date.UTC(2026, 0, 1, 0, 0, 1);
  assert.deepEqual(nextRuns(clockAt(midMinute), "0 0 * * *", 1), [
    Date.UTC(2026, 0, 2, 0, 0),
  ]);
});

test("matches day-of-week", () => {
  const now = Date.UTC(2026, 0, 5, 10, 7);
  assert.deepEqual(nextRuns(clockAt(now), "0 9 * * 1", 2), [
    Date.UTC(2026, 0, 12, 9, 0),
    Date.UTC(2026, 0, 19, 9, 0),
  ]);
});

test("requires both day-of-month and day-of-week to match", () => {
  const now = Date.UTC(2026, 0, 1, 0, 0);
  assert.deepEqual(nextRuns(clockAt(now), "0 0 13 * 5", 2), [
    Date.UTC(2026, 1, 13, 0, 0),
    Date.UTC(2026, 2, 13, 0, 0),
  ]);
});

test("finds the next leap day", () => {
  const now = Date.UTC(2025, 2, 1);
  assert.deepEqual(nextRuns(clockAt(now), "0 0 29 2 *", 1), [Date.UTC(2028, 1, 29)]);
});

test("handles lists, ranges, and steps", () => {
  const now = Date.UTC(2026, 0, 1, 7, 59);
  assert.deepEqual(nextRuns(clockAt(now), "5,35 8-10/2 * * *", 4), [
    Date.UTC(2026, 0, 1, 8, 5),
    Date.UTC(2026, 0, 1, 8, 35),
    Date.UTC(2026, 0, 1, 10, 5),
    Date.UTC(2026, 0, 1, 10, 35),
  ]);
});

test("honors the month field", () => {
  const now = Date.UTC(2026, 0, 5);
  assert.deepEqual(nextRuns(clockAt(now), "30 8 1 * *", 2), [
    Date.UTC(2026, 1, 1, 8, 30),
    Date.UTC(2026, 2, 1, 8, 30),
  ]);
});

test("returns an empty list for non-positive counts after validation", () => {
  const now = Date.UTC(2026, 0, 1);
  assert.deepEqual(nextRuns(clockAt(now), "*/5 * * * *", 0), []);
  assert.deepEqual(nextRuns(clockAt(now), "*/5 * * * *", -2), []);
  assert.throws(() => nextRuns(clockAt(now), "bogus", 0), { message: "invalid expression" });
});

test("rejects invalid expressions", () => {
  const now = Date.UTC(2026, 0, 1);
  const bad = [
    "",
    "1 2 3 4",
    "1 2 3 4 5 6",
    "60 * * * *",
    "* 24 * * *",
    "* * 0 * *",
    "* * 32 * *",
    "* * * 0 *",
    "* * * 13 *",
    "* * * * 7",
    "*/0 * * * *",
    "5-3 * * * *",
    "1,,2 * * * *",
    "1/5 * * * *",
    "01 * * * *",
    "a * * * *",
    "1- * * * *",
    "* * * * -1",
    "*/05 * * * *",
  ];
  for (const expression of bad) {
    assert.throws(
      () => nextRuns(clockAt(now), expression, 1),
      { message: "invalid expression" },
      JSON.stringify(expression),
    );
  }
});

test("throws when nothing matches within the search window", () => {
  const now = Date.UTC(2026, 0, 1);
  assert.throws(() => nextRuns(clockAt(now), "0 0 31 2 *", 1), { message: "no match" });
});
