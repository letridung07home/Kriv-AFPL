import { test } from "node:test";
import assert from "node:assert/strict";
import { waitUntilOpen } from "../src/solution.ts";
import type { Clock, WeeklyWindow } from "../src/solution.ts";

const DAY = 86_400_000;
const HOUR = 3_600_000;
const MONDAY_00 = 1_704_067_200_000; // 2024-01-01T00:00:00Z, a Monday

function at(dayOffset: number, hour: number, minute = 0, second = 0): number {
  return MONDAY_00 + dayOffset * DAY + hour * HOUR + minute * 60_000 + second * 1000;
}

function clockAt(ms: number): Clock {
  return { nowMs: () => ms };
}

function window(day: number, startHour: number, endHour: number): WeeklyWindow {
  return { day, startMinute: startHour * 60, endMinute: endHour * 60 };
}

test("returns zero while a window is open", () => {
  const monday = [window(1, 9, 17)];
  assert.equal(waitUntilOpen(clockAt(at(0, 9, 0)), monday), 0);
  assert.equal(waitUntilOpen(clockAt(at(0, 12, 0)), monday), 0);
  assert.equal(waitUntilOpen(clockAt(at(0, 16, 59)), monday), 0);
  const overlapping = [window(1, 9, 12), window(1, 11, 17)];
  assert.equal(waitUntilOpen(clockAt(at(0, 11, 30)), overlapping), 0);
});

test("waits until a later window today", () => {
  const monday = [window(1, 9, 17)];
  assert.equal(waitUntilOpen(clockAt(at(0, 8, 30)), monday), 1_800_000);
  assert.equal(waitUntilOpen(clockAt(at(0, 8, 59, 59)), monday), 1000);
  const split = [window(1, 9, 12), window(1, 13, 17)];
  assert.equal(waitUntilOpen(clockAt(at(0, 12, 30)), split), 1_800_000);
  assert.equal(waitUntilOpen(clockAt(at(0, 12, 0)), split), 3_600_000);
});

test("skips a gap and closed days", () => {
  const split = [window(1, 9, 12), window(1, 13, 17)];
  assert.equal(waitUntilOpen(clockAt(at(0, 12, 0)), split), 3_600_000);
  const tuesday = [window(2, 9, 17)];
  assert.equal(waitUntilOpen(clockAt(at(0, 10, 0)), tuesday), 82_800_000);
  const wednesday = [window(3, 9, 17)];
  assert.equal(waitUntilOpen(clockAt(at(0, 10, 0)), wednesday), 169_200_000);
});

test("wraps across the weekend", () => {
  const monday = [window(1, 9, 17)];
  assert.equal(waitUntilOpen(clockAt(at(0, 17, 0)), monday), 576_000_000);
  assert.equal(waitUntilOpen(clockAt(at(0, 17, 0, 1)), monday), 575_999_000);
  const fridayAndMonday = [window(5, 9, 17), window(1, 9, 17)];
  assert.equal(waitUntilOpen(clockAt(at(4, 18, 0)), fridayAndMonday), 226_800_000);
  assert.equal(waitUntilOpen(clockAt(at(6, 23, 30)), monday), 34_200_000);
});

test("handles midnight boundaries", () => {
  const allDay = [window(1, 0, 24)];
  assert.equal(waitUntilOpen(clockAt(at(0, 0, 0)), allDay), 0);
  assert.equal(waitUntilOpen(clockAt(at(0, 23, 59, 59)), allDay), 0);
  assert.equal(waitUntilOpen(clockAt(at(1, 0, 0)), allDay), 518_400_000);
  const monday = [window(1, 9, 17)];
  assert.equal(waitUntilOpen(clockAt(at(6, 23, 59, 59)), monday), 32_401_000);
  const firstHour = [window(1, 0, 1)];
  assert.equal(waitUntilOpen(clockAt(at(0, 1, 0)), firstHour), 601_200_000);
});

test("rejects an empty or malformed schedule", () => {
  const clock = clockAt(at(0, 8, 0));
  assert.throws(() => waitUntilOpen(clock, []), { message: "invalid schedule" });
  const bad: WeeklyWindow[] = [
    { day: 0, startMinute: 540, endMinute: 1020 },
    { day: 8, startMinute: 540, endMinute: 1020 },
    { day: 1.5, startMinute: 540, endMinute: 1020 },
    { day: 1, startMinute: -1, endMinute: 60 },
    { day: 1, startMinute: 540, endMinute: 540 },
    { day: 1, startMinute: 600, endMinute: 540 },
    { day: 1, startMinute: 0, endMinute: 1441 },
    { day: 1, startMinute: 0.5, endMinute: 60 },
  ];
  for (const w of bad) {
    assert.throws(() => waitUntilOpen(clock, [w]), { message: "invalid schedule" }, JSON.stringify(w));
  }
});
