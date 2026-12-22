# Patch plan: while diagnostic done, E319 next

Status: the E007 narrow fix was implemented and tested on the pushed `experiment/e007-narrow-fix` branch (`e3138c1`); its dev run failed the keep rule, so it is not kept here. This branch has no E343 code or fixtures. The `while` diagnostic (`KRV-E344`) is implemented and kept as a no-fix class with loop recovery; its dev results are in [dev-results.md](dev-results.md). E319 is not started; reassess it against its low cost (0.5 dev, 1.0 held-out) before work; its planned class is `KRV-E345`. This plan follows the M5 next step in [m5-report.md](../m5-report.md): more fixes, only where the repair is safe and deterministic.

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

## 1. `while` diagnostic: `KRV-E344` (kept, no-fix)

`KRV-E344` reports `Kriv uses for loops, not while` at the `while` token (`found` = `while`, `needed` = `for`, state `no-fix`). The parser scans the loop header (including wrapped condition lines) and skips the balanced body block so later statements parse without `KRV-E101` or an E007 cascade. It adds no fix class and no fixture. A test in [m4.rs](../../kriv/compiler/tests/m4.rs) covers nested loops, a parenthesized condition, wrapped condition lines, top-level `while`, and later functions.

Dev run: one-try 60.0% (15/25), final pass 96.0% (24/25), first draft 32.0% (8/25), mean fix rounds 1.36, fix success 55.9% (19/34). No check had `while is not declared` (baseline: 33 errors across 11 checks in 7 tasks); 9 tasks hit `KRV-E344` in check 1 and none in later checks; E344 errors were 30 across those 9 checks. E007 cost fell 5.5 to 4.7 and E101 cost fell 4.1 to 1.6. `http-create-order` and `json-patch-apply` recovered; `eval-expr` is a new failure with E324/E305 type errors. Keep the diagnostic; no held-out run. Full details: [dev-results.md](dev-results.md).

## 2. `E007` subset: tested and rejected

`KRV-E343` (statement match arm `fail`/`return` wrapped in `{ ... }`) was implemented and tested on `experiment/e007-narrow-fix` (`e3138c1`). Its dev run failed the keep rule: one-try rose from 56.0% to 60.0%, but final pass fell from 92.0% to 84.0% with 3 new failures. It is not kept. The pushed experiment branch holds the code, fixtures 20-21, the report, and the full results. Do not add `KRV-E343` to the working line.

## 3. `E319` subset: `Json` compared with `null` (planned, not started)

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

1. **E007 (tested, rejected):** no E343 code, catalog row, or fixtures are kept on this branch. **while diagnostic (kept):** `KRV-E344` is a no-fix row with parser recovery and no fixture. **E319 (planned):** after reassessing its value, add the `KRV-E345` row to [errors.md](../../kriv/spec/errors.md), keep `KRV-E319` no-fix, and run `node kriv/compiler/tools/gen_tables.mjs` to regenerate `catalog.rs`, `stdlib.rs`, and `no-fix.md`.
2. **E319 (planned):** add fixture `20-json-compared-with-null` and update [repairs/README.md](../../kriv/spec/repairs/README.md).
3. **Counts:** this branch has 17 fix classes, 73 compile classes, 56 no-fix classes (including `KRV-E344`), 19 repair fixtures, and 88 total codes. If E319 is added, update to 18 fix, 74 compile, 56 no-fix, 20 fixtures, and 89 total codes in every file that states them: [m1-decisions.md](../m1-decisions.md), [plan-visual.md](../plan-visual.md), and [core-plan.md](../core-plan.md) (exact lines checked by `verify.mjs`); [README.md](../../README.md), [kriv/spec/README.md](../../kriv/spec/README.md), and [repairs/README.md](../../kriv/spec/repairs/README.md); [m2.rs](../../kriv/compiler/tests/m2.rs), [m4.rs](../../kriv/compiler/tests/m4.rs), and [verify.mjs](../../kriv/spec/verify.mjs); [context.md](context.md) and this file.
4. **Checks:** after E319, run `node kriv/spec/verify.mjs` and `cargo test --workspace --manifest-path kriv/Cargo.toml`. Details of the rejected E007 run and the while diagnostic run are in [dev-results.md](dev-results.md) and on `experiment/e007-narrow-fix` (`e3138c1`).
5. **Dev rule:** after any new fix, re-run the 25 dev tasks at the same setting, log the row in [dev-results.md](dev-results.md), and follow the keep, held-out, and stop rules in [context.md](context.md).
