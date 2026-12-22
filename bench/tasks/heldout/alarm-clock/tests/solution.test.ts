import { test } from "node:test";
import assert from "node:assert/strict";
import { msUntilNextAlarm } from "../src/solution.ts";
import type { Clock } from "../src/solution.ts";

const TEN_AM = 1704103200000;
const ELEVEN_THIRTY_PM = 1704151800000;
const DAY = 86400000;

function clockAt(ms: number): Clock {
  return { nowMs: () => ms };
}

test("returns the wait to a later alarm today", () => {
  assert.equal(msUntilNextAlarm(["12:30", "09:00"], clockAt(TEN_AM)), 9000000);
  assert.equal(msUntilNextAlarm(["10:01"], clockAt(TEN_AM)), 60000);
});

test("wraps to tomorrow after the last alarm", () => {
  assert.equal(msUntilNextAlarm(["08:00"], clockAt(ELEVEN_THIRTY_PM)), 30600000);
  assert.equal(msUntilNextAlarm(["23:29"], clockAt(ELEVEN_THIRTY_PM)), 86340000);
});

test("uses the next day when now equals an alarm", () => {
  assert.equal(msUntilNextAlarm(["10:00"], clockAt(TEN_AM)), DAY);
  assert.equal(msUntilNextAlarm(["00:00"], clockAt(0)), DAY);
});

test("picks the nearest of several alarms", () => {
  assert.equal(msUntilNextAlarm(["18:00", "11:00", "09:00"], clockAt(TEN_AM)), 3600000);
  assert.equal(msUntilNextAlarm(["18:00", "11:00", "11:00"], clockAt(TEN_AM)), 3600000);
});

test("returns null for no alarms", () => {
  assert.equal(msUntilNextAlarm([], clockAt(TEN_AM)), null);
});

test("rejects malformed alarms", () => {
  const bad = ["", "9:00", "09:0", "24:00", "09:60", "ab:cd", "09-00", " 9:00", "09:00 "];
  for (const alarm of bad) {
    assert.throws(() => msUntilNextAlarm([alarm], clockAt(TEN_AM)), { message: "invalid alarm" });
  }
  assert.throws(() => msUntilNextAlarm(["10:00", "xx:yy"], clockAt(TEN_AM)), {
    message: "invalid alarm",
  });
});
