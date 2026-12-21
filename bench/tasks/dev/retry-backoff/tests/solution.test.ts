import { test } from "node:test";
import assert from "node:assert/strict";
import { fetchWithRetry } from "../src/solution.ts";
import type { AttemptService, Clock } from "../src/solution.ts";

type Step = { ok: string } | { err: string };

function makeService(steps: Step[]) {
  const calls: number[] = [];
  const service: AttemptService = {
    async attempt(n: number): Promise<string> {
      calls.push(n);
      const step = steps[n - 1];
      if (!step) throw new Error(`unexpected attempt ${n}`);
      if ("err" in step) throw new Error(step.err);
      return step.ok;
    },
  };
  return { service, calls };
}

function makeClock() {
  const sleeps: number[] = [];
  const clock: Clock = {
    async sleep(ms: number): Promise<void> {
      sleeps.push(ms);
    },
  };
  return { clock, sleeps };
}

test("returns the first successful response without sleeping", async () => {
  const { service, calls } = makeService([{ ok: "hi" }]);
  const { clock, sleeps } = makeClock();
  assert.equal(await fetchWithRetry(service, clock, 3), "hi");
  assert.deepEqual(calls, [1]);
  assert.deepEqual(sleeps, []);
});

test("retries after a rejection and returns the next value", async () => {
  const { service, calls } = makeService([{ err: "boom" }, { ok: "ok" }]);
  const { clock, sleeps } = makeClock();
  assert.equal(await fetchWithRetry(service, clock, 3), "ok");
  assert.deepEqual(calls, [1, 2]);
  assert.deepEqual(sleeps, [100]);
});

test("treats an empty string as a failed attempt", async () => {
  const { service, calls } = makeService([{ ok: "" }, { ok: "done" }]);
  const { clock, sleeps } = makeClock();
  assert.equal(await fetchWithRetry(service, clock, 3), "done");
  assert.deepEqual(calls, [1, 2]);
  assert.deepEqual(sleeps, [100]);
});

test("doubles the wait after each failure", async () => {
  const { service, calls } = makeService([
    { err: "1" },
    { err: "2" },
    { err: "3" },
    { err: "4" },
    { err: "5" },
  ]);
  const { clock, sleeps } = makeClock();
  await assert.rejects(fetchWithRetry(service, clock, 5), { message: "attempts exhausted" });
  assert.deepEqual(calls, [1, 2, 3, 4, 5]);
  assert.deepEqual(sleeps, [100, 200, 400, 800]);
});

test("stops at maxAttempts after mixed failures", async () => {
  const { service, calls } = makeService([{ err: "x" }, { ok: "" }]);
  const { clock, sleeps } = makeClock();
  await assert.rejects(fetchWithRetry(service, clock, 2), { message: "attempts exhausted" });
  assert.deepEqual(calls, [1, 2]);
  assert.deepEqual(sleeps, [100]);
});

test("does not sleep with a single allowed attempt", async () => {
  const { service, calls } = makeService([{ err: "no" }]);
  const { clock, sleeps } = makeClock();
  await assert.rejects(fetchWithRetry(service, clock, 1), { message: "attempts exhausted" });
  assert.deepEqual(calls, [1]);
  assert.deepEqual(sleeps, []);
});

test("rejects an invalid attempt limit without calling the service", async () => {
  for (const bad of [0, -2]) {
    const { service, calls } = makeService([]);
    const { clock, sleeps } = makeClock();
    await assert.rejects(fetchWithRetry(service, clock, bad), {
      message: "invalid maxAttempts",
    });
    assert.deepEqual(calls, []);
    assert.deepEqual(sleeps, []);
  }
});
