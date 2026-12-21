import { test } from "node:test";
import assert from "node:assert/strict";
import { runLedger } from "../src/solution.ts";

test("applies deposits, withdrawals, fees, and transfers", () => {
  const events = [
    { type: "deposit", account: "a", amountCents: 1000 },
    { type: "withdraw", account: "a", amountCents: 200 },
    { type: "fee", account: "a", amountCents: 50 },
    { type: "transfer", account: "a", to: "b", amountCents: 300 },
    { type: "deposit", account: "b", amountCents: 50 },
  ];
  assert.deepEqual(runLedger(events), {
    ok: true,
    balances: { a: 450, b: 350 },
    applied: 5,
    skippedDuplicates: 0,
  });
});

test("keeps accounts with a zero balance", () => {
  assert.deepEqual(
    runLedger([
      { type: "deposit", account: "a", amountCents: 100 },
      { type: "withdraw", account: "a", amountCents: 100 },
    ]),
    { ok: true, balances: { a: 0 }, applied: 2, skippedDuplicates: 0 },
  );
  assert.deepEqual(
    runLedger([
      { type: "deposit", account: "a", amountCents: 100 },
      { type: "transfer", account: "a", to: "b", amountCents: 100 },
      { type: "withdraw", account: "b", amountCents: 100 },
    ]),
    { ok: true, balances: { a: 0, b: 0 }, applied: 3, skippedDuplicates: 0 },
  );
});

test("rejects invalid amounts after counting earlier events", () => {
  for (const amountCents of [0, -5, 2.5, Number.NaN, Number.POSITIVE_INFINITY]) {
    const result = runLedger([
      { type: "deposit", account: "a", amountCents: 100 },
      { type: "withdraw", account: "a", amountCents },
    ]);
    assert.deepEqual(result, { ok: false, error: "invalid amount", appliedSoFar: 1 });
  }
});

test("rejects invalid events", () => {
  const bad = [
    { type: "refund", account: "a", amountCents: 10 },
    { type: "deposit", account: "", amountCents: 10 },
    { type: "transfer", account: "a", amountCents: 10 },
    { type: "transfer", account: "a", to: "", amountCents: 10 },
    { type: "transfer", account: "a", to: "a", amountCents: 10 },
  ];
  for (const event of bad) {
    const result = runLedger([
      { type: "deposit", account: "seed", amountCents: 50 },
      event,
    ]);
    assert.deepEqual(result, { ok: false, error: "invalid event", appliedSoFar: 1 }, JSON.stringify(event));
  }
});

test("rejects insufficient funds for withdraw, fee, and transfer", () => {
  const rest = [
    { type: "withdraw", account: "a", amountCents: 60 },
    { type: "fee", account: "a", amountCents: 60 },
    { type: "transfer", account: "a", to: "b", amountCents: 60 },
  ];
  for (const event of rest) {
    const result = runLedger([{ type: "deposit", account: "a", amountCents: 50 }, event]);
    assert.deepEqual(result, { ok: false, error: "insufficient funds", appliedSoFar: 1 });
  }
});

test("skips duplicate idempotency keys across event types", () => {
  assert.deepEqual(
    runLedger([
      { type: "deposit", account: "a", amountCents: 100, idempotencyKey: "k1" },
      { type: "deposit", account: "a", amountCents: 50, idempotencyKey: "k1" },
      { type: "withdraw", account: "a", amountCents: 20, idempotencyKey: "k2" },
      { type: "deposit", account: "b", amountCents: 10, idempotencyKey: "k2" },
    ]),
    { ok: true, balances: { a: 80 }, applied: 2, skippedDuplicates: 2 },
  );
});

test("does not deduplicate empty keys", () => {
  assert.deepEqual(
    runLedger([
      { type: "deposit", account: "a", amountCents: 10, idempotencyKey: "" },
      { type: "deposit", account: "a", amountCents: 10, idempotencyKey: "" },
      { type: "deposit", account: "a", amountCents: 10 },
    ]),
    { ok: true, balances: { a: 30 }, applied: 3, skippedDuplicates: 0 },
  );
});

test("validates an event before the duplicate check", () => {
  assert.deepEqual(
    runLedger([
      { type: "deposit", account: "a", amountCents: 100, idempotencyKey: "k" },
      { type: "deposit", account: "a", amountCents: 0, idempotencyKey: "k" },
    ]),
    { ok: false, error: "invalid amount", appliedSoFar: 1 },
  );
  assert.deepEqual(
    runLedger([
      { type: "deposit", account: "a", amountCents: 100, idempotencyKey: "k" },
      { type: "bogus", account: "a", amountCents: 10, idempotencyKey: "k" },
    ]),
    { ok: false, error: "invalid event", appliedSoFar: 1 },
  );
});

test("does not change the input events", () => {
  const events = [
    { type: "deposit", account: "a", amountCents: 100 },
    { type: "transfer", account: "a", to: "b", amountCents: 40 },
  ];
  const copy = JSON.parse(JSON.stringify(events));
  runLedger(events);
  assert.deepEqual(events, copy);
});
