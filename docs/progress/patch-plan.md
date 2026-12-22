# Active patch plan: E319 next

Status: active plan for E319; not started. Reassess it against its low cost (0.5 dev, 1.0 held-out) before work; its planned class is `KRV-E345`. This plan follows the M5 next step in [m5-report.md](../m5-report.md): more fixes, only where the repair is safe and deterministic.

Finished and rejected work is archived in [docs/archive/plans/](../archive/plans/README.md): [while diagnostic (done)](../archive/plans/2026-12-22-while-diagnostic.md) and [E007 narrow fix (rejected)](../archive/plans/2026-12-22-e007-narrow-fix.md). This branch has no E343 code or fixtures; `KRV-E344` is kept as a no-fix class with loop recovery.

## Feasibility review

Cost is the M5 shared round cost (dev / held-out). Reviewed all 9 target classes from the M5 target rule.

| Class | Cost dev / held-out | Safe deterministic patch? | Reason |
| --- | --- | --- | --- |
| `KRV-E007` | 5.5 / 0.9 | No (tried, rejected) | The statement-match `fail`/`return` arm wrap was tried as `KRV-E343` on `experiment/e007-narrow-fix`; the dev run failed the keep rule. Other E007 forms stay no-fix. |
| `KRV-E303` | 5.2 / 0.9 | No | A missing return needs the author's value or branch. |
| `KRV-E101` | 4.1 / 1.9 | No | `while` needs a loop rewrite (Kriv has only `for`); `KRV-E344` now reports `while` as no-fix with loop recovery instead of E101. Many names are missing only because an E315 pattern failed. |
| `KRV-E313` | 2.5 / 0.2 | No | Missing arms need result values or actions. |
| `KRV-E324` | 2.0 / 1.0 | No | A nullable value needs a null check or a fallback value. |
| `KRV-E315` | 0.0 / 1.2 | No | Matching `Json \| Null` needs an outer null arm and nested match. |
| `KRV-E317` | 0.7 / 1.0 | No | String subtraction and Bool operators need the author's conversion. |
| `KRV-E319` | 0.5 / 1.0 | **Narrow yes** | When one operand has type `Json` and the other is the literal `null`, replace `null` with `Json.Null`. Other E319 pairs stay no-fix. |
| `KRV-E322` | 0.3 / 1.0 | No | Dropping an argument changes meaning; dev cases omit arguments to project functions. |

Evidence from the run logs:

- `KRV-E007` has `expected expression, found fail` or `return` in 10 failing dev checks across 5 tasks: `http-create-order`, `http-get-user`, `mini-interpreter`, `read-config`, and `sql-select`. It also appears in held-out `http-list-items` check 1.
- `next-birthday` has `KRV-E007`, but with `expected expression, found if`; the rejected narrow fix did not cover it.
- Held-out `http-list-items` check 2 has only one error: `cannot compare Json with Null`.

Do not change `KRV-E007` or `KRV-E319` to `fix` in the catalog. E007 was tried as `KRV-E343` on the experiment branch and is not kept. If E319 passes reassessment, add one narrow fix class, `KRV-E345`, and keep `KRV-E319` no-fix for the remaining cases.

## 1. `E319` subset: `Json` compared with `null` (planned, not started)

Status: planned, not started. Reassess before work because its dev cost is 0.5 and it is not a top dev class.

- **Problem:** `==` or `!=` compares an expression of type `Json` with the literal `null` (type `Null`). `Json` never holds Kriv `null`; JSON null is `Json.Null`.
- **Proposed class:** `KRV-E345` (provisional), state `fix`; message `cannot compare Json with Null; use Json.Null`.
- **Patch:** replace the literal `null` with `Json.Null`, in either operand order, for both `==` and `!=`.
- **Scope limits:** only static type `Json` against literal `null`. `Json | Null` compared with `null` is already valid and gets no error. `Json | Null` compared with `Json.Null`, `Int` with `null`, `Bool` with `Int`, and all other E319 pairs stay `KRV-E319` no-fix.

Fixture `20-json-compared-with-null`:

Broken `app.kriv`:

```kriv
fn is_json_null(v: Json) -> Bool {
  return v == null
}
```

Fixed `app.kriv`:

```kriv
fn is_json_null(v: Json) -> Bool {
  return v == Json.Null
}
```

`error.json` in the fixture: one error, `code` = `KRV-E345`, `line` = 2, `column` = 15, `state` = `fix`, `message` = `cannot compare Json with Null; use Json.Null`, `found` = `null`, `needed` = `Json.Null`, and one replace edit `{ "file": "app.kriv", "line": 2, "column": 15, "old": "null", "new": "Json.Null" }`.

Integration tests in [m4.rs](../../kriv/compiler/tests/m4.rs):

- `v != null` and `null == v` get the same patch;
- `v: Json | Null` with `v == null` stays valid;
- `Json | Null` with `Json.Null`, `Int` with `null`, and `Bool` with `Int` stay `KRV-E319` no-fix and `kriv fix` makes no edit.

## Shared implementation steps and checks

1. **Archived work:** see the [E007 narrow fix archive](../archive/plans/2026-12-22-e007-narrow-fix.md) (no E343 code, catalog row, or fixtures are kept on this branch) and the [while diagnostic archive](../archive/plans/2026-12-22-while-diagnostic.md) (`KRV-E344` is a no-fix row with parser recovery and no fixture). **E319 (planned):** after reassessing its value, add the `KRV-E345` row to [errors.md](../../kriv/spec/errors.md), keep `KRV-E319` no-fix, and run `node kriv/compiler/tools/gen_tables.mjs` to regenerate `catalog.rs`, `stdlib.rs`, and `no-fix.md`.
2. **E319 (planned):** add fixture `20-json-compared-with-null` and update [repairs/README.md](../../kriv/spec/repairs/README.md).
3. **Counts:** this branch has 17 fix classes, 73 compile classes, 56 no-fix classes (including `KRV-E344`), 19 repair fixtures, and 88 total codes. If E319 is added, update to 18 fix, 74 compile, 56 no-fix, 20 fixtures, and 89 total codes in every file that states them: [m1-decisions.md](../m1-decisions.md), [plan-visual.md](../plan-visual.md), and [core-plan.md](../core-plan.md) (exact lines checked by `verify.mjs`); [README.md](../../README.md), [kriv/spec/README.md](../../kriv/spec/README.md), and [repairs/README.md](../../kriv/spec/repairs/README.md); [m2.rs](../../kriv/compiler/tests/m2.rs), [m4.rs](../../kriv/compiler/tests/m4.rs), and [verify.mjs](../../kriv/spec/verify.mjs); [context.md](context.md) and this file.
4. **Checks:** after E319, run `node kriv/spec/verify.mjs` and `cargo test --workspace --manifest-path kriv/Cargo.toml`. Details of the rejected E007 run and the while diagnostic run are in [dev-results.md](dev-results.md) and on `experiment/e007-narrow-fix` (`e3138c1`).
5. **Dev rule:** after any new fix, re-run the 25 dev tasks at the same setting, log the row in [dev-results.md](dev-results.md), and follow the keep, held-out, and stop rules in [context.md](context.md).
