import { test } from "node:test";
import assert from "node:assert/strict";
import { formatDuration } from "../src/solution.ts";

test("formats zero and single units", () => {
  assert.equal(formatDuration(0), "0s");
  assert.equal(formatDuration(1), "1s");
  assert.equal(formatDuration(60), "1m");
  assert.equal(formatDuration(3600), "1h");
  assert.equal(formatDuration(86400), "1d");
});

test("formats combined units", () => {
  assert.equal(formatDuration(3661), "1h 1m 1s");
  assert.equal(formatDuration(90061), "1d 1h 1m 1s");
  assert.equal(formatDuration(7325), "2h 2m 5s");
  assert.equal(formatDuration(176461), "2d 1h 1m 1s");
});

test("omits zero units", () => {
  assert.equal(formatDuration(59), "59s");
  assert.equal(formatDuration(3660), "1h 1m");
  assert.equal(formatDuration(3601), "1h 1s");
  assert.equal(formatDuration(86460), "1d 1m");
  assert.equal(formatDuration(90000), "1d 1h");
});

test("rejects invalid seconds", () => {
  for (const bad of [-1, -86400, 1.5, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => formatDuration(bad), { message: "invalid seconds" }, String(bad));
  }
});
