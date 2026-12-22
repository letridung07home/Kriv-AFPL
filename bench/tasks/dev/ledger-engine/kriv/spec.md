# Ledger engine

Implement `run_ledger(events: [LedgerEvent]) -> LedgerResult` with:

```kriv
type LedgerEvent = {
  kind: String,
  account: String,
  to: String | Null,
  amountCents: Int,
  idempotencyKey: String | Null,
}

type LedgerResult = Ok { balances: Map<Int>, applied: Int, skippedDuplicates: Int }
  | Err { error: String, appliedSoFar: Int }

fn run_ledger(events: [LedgerEvent]) -> LedgerResult
```

Process events in order. Balances start at 0 for every account. No balance may become negative. Do not change the input.

For each event, run these steps in order:
1. Validate the event shape. `kind` must be `"deposit"`, `"withdraw"`, `"transfer"`, or `"fee"`. `account` must be a non-empty string. For `"transfer"`, `to` must be a non-null, non-empty string that is different from `account`. Otherwise return `LedgerResult.Err { error: "invalid event", appliedSoFar: applied }`, where `applied` is the number of events applied before this event.
2. Validate the amount. `amountCents` must be greater than 0. Otherwise return `LedgerResult.Err { error: "invalid amount", appliedSoFar: applied }`.
3. Duplicate check. If `idempotencyKey` is non-null and non-empty and was used by an earlier applied event, skip this event and add 1 to `skippedDuplicates`. Null or empty keys are never treated as duplicates.
4. Apply the event:
   - `"deposit"`: add `amountCents` to `account`.
   - `"withdraw"` and `"fee"`: require the `account` balance to be at least `amountCents`; otherwise return `LedgerResult.Err { error: "insufficient funds", appliedSoFar: applied }`. Subtract `amountCents`.
   - `"transfer"`: require the `account` balance to be at least `amountCents`; otherwise return `LedgerResult.Err { error: "insufficient funds", appliedSoFar: applied }`. Subtract `amountCents` from `account` and add it to `to`.
5. After an event is applied, record its non-null, non-empty `idempotencyKey` as used and add 1 to `applied`.

On the first failure, stop and return the error with `appliedSoFar`. The failed event does not change balances.

On success, return `LedgerResult.Ok { balances: balances, applied: applied, skippedDuplicates: skippedDuplicates }`. `balances` includes every account that appeared in an applied event, even when its balance is 0.

Examples:
- `[deposit a 100, transfer a -> b 40]` -> `Ok { balances: { "a": 60, "b": 40 }, applied: 2, skippedDuplicates: 0 }`.
- Two deposits of 100 and 50 with the same key `"k1"`: `applied = 1`, `skippedDuplicates = 1`, balance `{ "a": 100 }`.
- `[withdraw a 10]` on empty balances -> `Err { error: "insufficient funds", appliedSoFar: 0 }`.
- `[deposit a 100, withdraw a 0]` -> `Err { error: "invalid amount", appliedSoFar: 1 }`.

The function is pure.

## Kriv translation notes

- `type` is a reserved Kriv keyword and cannot be a field name, so the event kind field is named `kind` (the TypeScript `type` field).
- `to` and `idempotencyKey` are required fields of type `String | Null`; use `null` when they are absent.
- `Record<string, number>` is `Map<Int>`. Results are the tagged variants `LedgerResult.Ok` and `LedgerResult.Err`.
- `amountCents` is `Int`, so "positive integer" is `amountCents > 0`. Non-integers, `NaN` and `Infinity` do not exist in Kriv; those cases from the TypeScript test are omitted.
- Field and parameter names keep their TypeScript spelling; the function name is `run_ledger`.
