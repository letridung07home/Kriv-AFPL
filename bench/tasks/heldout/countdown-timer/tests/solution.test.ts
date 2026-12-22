import { test } from "node:test";
import assert from "node:assert/strict";
import {
  createTimer,
  isFinished,
  pauseTimer,
  resetTimer,
  startTimer,
  timeLeft,
} from "../src/solution.ts";
import type { Clock, Timer } from "../src/solution.ts";

function clockAt(ms: number): Clock {
  return { nowMs: () => ms };
}

test("starts paused with the full duration", () => {
  const timer = createTimer(1000);
  assert.deepEqual(timer, { durationMs: 1000, remainingMs: 1000, running: false, startedAtMs: 0 });
  assert.equal(timeLeft(timer, clockAt(5000)), 1000);
  assert.equal(isFinished(timer, clockAt(5000)), false);
});

test("counts down while running", () => {
  const timer = createTimer(1000);
  startTimer(timer, clockAt(100));
  assert.equal(timer.running, true);
  assert.equal(timer.startedAtMs, 100);
  assert.equal(timeLeft(timer, clockAt(100)), 1000);
  assert.equal(timeLeft(timer, clockAt(400)), 700);
  assert.equal(timeLeft(timer, clockAt(1100)), 0);
  assert.equal(isFinished(timer, clockAt(1100)), true);
});

test("pause freezes the remaining time", () => {
  const timer = createTimer(1000);
  startTimer(timer, clockAt(0));
  pauseTimer(timer, clockAt(300));
  assert.equal(timer.running, false);
  assert.equal(timer.remainingMs, 700);
  assert.equal(timeLeft(timer, clockAt(9999)), 700);
  assert.equal(isFinished(timer, clockAt(9999)), false);
});

test("resume continues from the paused time", () => {
  const timer = createTimer(1000);
  startTimer(timer, clockAt(0));
  pauseTimer(timer, clockAt(300));
  startTimer(timer, clockAt(1000));
  assert.equal(timer.running, true);
  assert.equal(timer.startedAtMs, 1000);
  assert.equal(timeLeft(timer, clockAt(1200)), 500);
  assert.equal(timeLeft(timer, clockAt(1700)), 0);
  assert.equal(isFinished(timer, clockAt(1700)), true);
});

test("clamps at zero and reports finished", () => {
  const timer = createTimer(500);
  startTimer(timer, clockAt(10));
  assert.equal(timeLeft(timer, clockAt(600)), 0);
  assert.equal(isFinished(timer, clockAt(600)), true);
  pauseTimer(timer, clockAt(700));
  assert.equal(timer.running, false);
  assert.equal(timer.remainingMs, 0);
  assert.equal(timeLeft(timer, clockAt(9999)), 0);
  assert.equal(isFinished(timer, clockAt(9999)), true);
});

test("reset restores the initial state", () => {
  const timer: Timer = createTimer(500);
  startTimer(timer, clockAt(0));
  pauseTimer(timer, clockAt(200));
  resetTimer(timer);
  assert.deepEqual(timer, { durationMs: 500, remainingMs: 500, running: false, startedAtMs: 0 });
  assert.equal(timeLeft(timer, clockAt(9999)), 500);
  assert.equal(isFinished(timer, clockAt(9999)), false);
});

test("rejects an invalid duration", () => {
  for (const bad of [-1, -100, 1.5, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => createTimer(bad), { message: "invalid duration" });
  }
});
