import { test } from "node:test";
import assert from "node:assert/strict";
import { daysUntilBirthday } from "../src/solution.ts";
import type { Clock } from "../src/solution.ts";

function clockAt(ms: number): Clock {
  return { nowMs: () => ms };
}

function utcDay(year: number, month: number, day: number): number {
  return Date.UTC(year, month - 1, day) / 86400000;
}

test("returns 0 on the birthday", () => {
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2026, 5, 15, 12)), "1990-06-15"), 0);
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2026, 0, 10, 23, 59)), "2001-01-10"), 0);
});

test("counts days to this year's birthday", () => {
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2026, 0, 10)), "1990-06-15"), utcDay(2026, 6, 15) - utcDay(2026, 1, 10));
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2024, 0, 15)), "2000-02-29"), 45);
});

test("rolls over to next year after the birthday", () => {
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2026, 5, 16)), "1990-06-15"), 364);
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2026, 2, 2)), "1985-03-01"), 364);
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2026, 11, 31, 23, 59, 59)), "2000-01-01"), 1);
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2024, 11, 31)), "2000-01-01"), 1);
});

test("handles Feb 29 birthdays", () => {
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2025, 2, 1)), "2004-02-29"), 0);
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2025, 1, 28)), "2004-02-29"), 1);
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2024, 1, 28)), "2004-02-29"), 1);
  assert.equal(daysUntilBirthday(clockAt(Date.UTC(2024, 2, 1)), "2004-02-29"), 365);
});

test("accepts the boundary years", () => {
  const clock = clockAt(Date.UTC(2026, 5, 15));
  assert.equal(
    daysUntilBirthday(clock, "1900-01-01"),
    utcDay(2027, 1, 1) - utcDay(2026, 6, 15),
  );
  assert.equal(
    daysUntilBirthday(clock, "2100-12-31"),
    utcDay(2026, 12, 31) - utcDay(2026, 6, 15),
  );
});

test("rejects invalid dates", () => {
  const clock = clockAt(Date.UTC(2026, 5, 15));
  const bad = [
    "",
    "1990-6-15",
    "1990-06-5",
    "90-06-15",
    "2020-13-01",
    "2020-00-10",
    "2020-01-32",
    "2001-02-29",
    "1900-02-29",
    "2101-01-01",
    "1899-12-31",
    "2020/01/01",
    " 2020-01-01",
    "2020-01-01 ",
    "not-a-date",
  ];
  for (const date of bad) {
    assert.throws(
      () => daysUntilBirthday(clock, date),
      { message: "invalid date" },
      `expected error for ${JSON.stringify(date)}`,
    );
  }
});
