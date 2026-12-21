# Ledger engine

Implement `runLedger(events: LedgerEvent[]): LedgerResult` with:

```ts
export interface LedgerEvent {
  type: string;
  account: string;
  to?: string;
  amountCents: number;
  idempotencyKey?: string;
}

export type LedgerResult =
  | { ok: true; balances: Record<string, number>; applied: number; skippedDuplicates: number }
  | { ok: false; error: string; appliedSoFar: number };

export function runLedger(events: LedgerEvent[]): LedgerResult;
```

Process events in order. Balances start at 0 for every account. No balance may become negative. Do not change the input.

For each event, run these steps in order:
1. Validate the event shape. `type` must be `"deposit"`, `"withdraw"`, `"transfer"`, or `"fee"`. `account` must be a non-empty string. For `"transfer"`, `to` must be a non-empty string that is different from `account`. Otherwise fail with `"invalid event"`.
2. Validate the amount. `amountCents` must be a positive integer (finite, greater than 0, no fraction). Otherwise fail with `"invalid amount"`.
3. Duplicate check. If `idempotencyKey` is a non-empty string and was used by an earlier applied event, skip this event and add 1 to `skippedDuplicates`. Empty or missing keys are never treated as duplicates.
4. Apply the event:
   - `"deposit"`: add `amountCents` to `account`.
   - `"withdraw"` and `"fee"`: require `account` balance >= `amountCents`, otherwise fail with `"insufficient funds"`. Subtract `amountCents`.
   - `"transfer"`: require `account` balance >= `amountCents`, otherwise fail with `"insufficient funds"`. Subtract `amountCents` from `account` and add it to `to`.
5. After an event is applied, record its non-empty `idempotencyKey` and add 1 to `applied`.

On the first failure, stop and return `{ ok: false, error, appliedSoFar }`, where `appliedSoFar` is the number of events applied before the failed event. The failed event does not change balances.

On success, return `{ ok: true, balances, applied, skippedDuplicates }`. `balances` includes every account that appeared in an applied event, even when its balance is 0.

Examples:
- `[{ type: "deposit", account: "a", amountCents: 100 }, { type: "transfer", account: "a", to: "b", amountCents: 40 }]` -> `{ ok: true, balances: { a: 60, b: 40 }, applied: 2, skippedDuplicates: 0 }`
- Two deposits of 100 and 50 with the same key `"k1"`: `applied = 1`, `skippedDuplicates = 1`, balance `100`.
- `[{ type: "withdraw", account: "a", amountCents: 10 }]` -> `{ ok: false, error: "insufficient funds", appliedSoFar: 0 }`

The function is pure.
