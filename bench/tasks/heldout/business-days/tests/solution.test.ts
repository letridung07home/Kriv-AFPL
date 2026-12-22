import { test } from "node:test";
import assert from "node:assert/strict";
import { addBusinessDays } from "../src/solution.ts";

test("adds business days across a weekend", () => {
  assert.equal(addBusinessDays("2024-01-05", 1), "2024-01-08");
  assert.equal(addBusinessDays("2024-01-05", 5), "2024-01-12");
  assert.equal(addBusinessDays("2024-01-08", 5), "2024-01-15");
});

test("skips weekends when starting on a weekend", () => {
  assert.equal(addBusinessDays("2024-01-06", 1), "2024-01-08");
  assert.equal(addBusinessDays("2024-01-07", 1), "2024-01-08");
  assert.equal(addBusinessDays("2024-01-06", 2), "2024-01-09");
});

test("handles month and year boundaries with leap years", () => {
  assert.equal(addBusinessDays("2024-02-28", 2), "2024-03-01");
  assert.equal(addBusinessDays("2023-02-28", 1), "2023-03-01");
  assert.equal(addBusinessDays("2024-02-29", 1), "2024-03-01");
  assert.equal(addBusinessDays("2024-03-01", 1), "2024-03-04");
  assert.equal(addBusinessDays("2024-12-31", 1), "2025-01-01");
});

test("returns the same date for zero days", () => {
  assert.equal(addBusinessDays("2024-01-06", 0), "2024-01-06");
  assert.equal(addBusinessDays("2024-01-05", 0), "2024-01-05");
  assert.equal(addBusinessDays("2024-02-29", 0), "2024-02-29");
});

test("rejects invalid dates and day counts", () => {
  const badDates = [
    "2023-02-29",
    "2024-02-30",
    "2023-13-01",
    "2023-00-10",
    "2023-04-31",
    "2023-1-03",
    "2023-01-3",
    "2023-01-003",
    "0000-01-01",
    "not-a-date",
    "2023/01/01",
    "20230101",
    "",
  ];
  for (const date of badDates) {
    assert.throws(() => addBusinessDays(date, 1), { message: "invalid date" }, date);
  }
  assert.throws(() => addBusinessDays("2024-01-05", -1), { message: "invalid days" });
  assert.throws(() => addBusinessDays("2024-01-05", 1.5), { message: "invalid days" });
});
