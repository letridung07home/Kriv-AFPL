# E007 and E319 patch plan

Status: planned. No fix code or fixtures exist yet. This plan follows the M5 next step in [m5-report.md](../m5-report.md): more fixes, only where the repair is safe and deterministic.

## Feasibility review

Cost is the M5 shared round cost (dev / held-out). Reviewed all 9 target classes from the M5 target rule.

| Class | Cost dev / held-out | Safe deterministic patch? | Reason |
| --- | --- | --- | --- |
| `KRV-E007` | 5.5 / 0.9 | **Narrow yes** | In a statement `match`, an arm body that is a statement (`fail ...` or `return ...`) can be wrapped in `{ ... }`. Other E007 forms stay no-fix. |
| `KRV-E303` | 5.2 / 0.9 | No | A missing return needs the author's value or branch. |
| `KRV-E101` | 4.1 / 1.9 | No | `while` needs a loop rewrite (Kriv has only `for`). Many names are missing only because an E315 pattern failed. |
| `KRV-E313` | 2.5 / 0.2 | No | Missing arms need result values or actions. |
| `KRV-E324` | 2.0 / 1.0 | No | A nullable value needs a null check or a fallback value. |
| `KRV-E315` | 0.0 / 1.2 | No | Matching `Json \| Null` needs an outer null arm and nested match. |
| `KRV-E317` | 0.7 / 1.0 | No | String subtraction and Bool operators need the author's conversion. |
| `KRV-E319` | 0.5 / 1.0 | **Narrow yes** | When one operand has type `Json` and the other is the literal `null`, replace `null` with `Json.Null`. Other E319 pairs stay no-fix. |
| `KRV-E322` | 0.3 / 1.0 | No | Dropping an argument changes meaning; dev cases omit arguments to project functions. |

Evidence from the run logs:

- `KRV-E007` has `expected expression, found fail` or `return` in 10 failing dev checks across 5 tasks: `http-create-order`, `http-get-user`, `mini-interpreter`, `read-config`, and `sql-select`. It also appears in held-out `http-list-items` check 1.
- `next-birthday` has `KRV-E007`, but with `expected expression, found if`; this narrow fix does not cover it.
- Held-out `http-list-items` check 2 has only one error: `cannot compare Json with Null`.

Do not change `KRV-E007` or `KRV-E319` to `fix` in the catalog. Add two narrow fix classes, for example the next free codes `KRV-E343` and `KRV-E344`, and keep `KRV-E007` and `KRV-E319` no-fix for the remaining cases.

## 1. `E007` subset: statement match arm needs a block

- **Problem:** a `match` used as a statement has an arm body that starts with `fail` or `return`. A block arm is valid there; a statement alone is not. The parser emits `KRV-E007 expected expression, found fail` (or `return`) and then many follow-on parse errors.
- **Proposed class:** `KRV-E343` (provisional), state `fix`; message `match arm statement needs a block`.
- **Patch:** wrap the arm body in `{ ... }`, for example `fail "zero"` to `{ fail "zero" }`. The arm runs the same statement; block arms are legal in a statement match.
- **Scope limits:** only statement matches. In a value match, `return` or `fail` stays `KRV-E007` no-fix because a block arm would cause `KRV-E316`. Arrow functions, `from` as a name, broken structure, and follow-on errors also stay `KRV-E007` no-fix.
- **Parser change:** pass a statement-match flag from `parse_match_stmt` in [parser.rs](../../kriv/compiler/src/parser.rs) to arm parsing. Parse `fail`/`return` as the arm statement, emit the new fix error with the wrapping patch, build the arm as a block for checking, and continue parsing the match without E007 follow-on errors.

Fixtures (existing fixture format is in [repairs/README.md](../../kriv/spec/repairs/README.md)):

| Fixture | Broken | Fixed | Error fields |
| --- | --- | --- | --- |
| `20-match-arm-fail` | `0 => fail "zero",` in a statement match | `0 => { fail "zero" },` | one error; `found` = `fail "zero"`; `needed` = `{ fail "zero" }`; one replace edit |
| `21-match-arm-return` | `0 => return "zero",` in a statement match | `0 => { return "zero" },` | one error; `found` = `return "zero"`; `needed` = `{ return "zero" }`; one replace edit |

Sample broken `app.kriv` for `20-match-arm-fail`:

```kriv
fn reject_zero(n: Int) -> Int {
  match n {
    0 => fail "zero",
    _ => { return n },
  }
  return n
}
```

The other arm is already a block. After the parser recovery above, the broken file must emit exactly one error; the current compiler emits a cascade on it, so the one-error fixture depends on the parser change. The fixed file wraps `fail "zero"` in braces and checks clean. For `21-match-arm-return`, use a match where one arm is `0 => return "zero"` and all other arms are blocks.

Integration tests in [m4.rs](../../kriv/compiler/tests/m4.rs):

- one statement match with both `fail` and `return` arms is cleared by one `kriv fix` run;
- a value-position match with `return` or `fail` stays `KRV-E007` no-fix and gets no edit;
- normal expression arms, block arms, and nested statement matches keep their behavior and check clean after the patch.

## 2. `E319` subset: `Json` compared with `null`

- **Problem:** `==` or `!=` compares an expression of type `Json` with the literal `null` (type `Null`). `Json` never holds Kriv `null`; JSON null is `Json.Null`.
- **Proposed class:** `KRV-E344` (provisional), state `fix`; message `cannot compare Json with Null; use Json.Null`.
- **Patch:** replace the literal `null` with `Json.Null`, in either operand order, for both `==` and `!=`.
- **Scope limits:** only static type `Json` against literal `null`. `Json | Null` compared with `null` is already valid and gets no error. `Json | Null` compared with `Json.Null`, `Int` with `null`, `Bool` with `Int`, and all other E319 pairs stay `KRV-E319` no-fix.

Fixture `22-json-compared-with-null`:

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

`error.json` in the fixture: one error, `code` = `KRV-E344`, `line` = 2, `column` = 15, `state` = `fix`, `message` = `cannot compare Json with Null; use Json.Null`, `found` = `null`, `needed` = `Json.Null`, and one replace edit `{ "file": "app.kriv", "line": 2, "column": 15, "old": "null", "new": "Json.Null" }`.

Integration tests in [m4.rs](../../kriv/compiler/tests/m4.rs):

- `v != null` and `null == v` get the same patch;
- `v: Json | Null` with `v == null` stays valid;
- `Json | Null` with `Json.Null`, `Int` with `null`, and `Bool` with `Int` stay `KRV-E319` no-fix and `kriv fix` makes no edit.

## Shared implementation steps and checks

1. Add the two new rows to [errors.md](../../kriv/spec/errors.md); keep `KRV-E007` and `KRV-E319` no-fix. Run `node kriv/compiler/tools/gen_tables.mjs` to regenerate `catalog.rs`, `stdlib.rs`, and `no-fix.md`.
2. Add fixtures `20-match-arm-fail`, `21-match-arm-return`, and `22-json-compared-with-null`; update [repairs/README.md](../../kriv/spec/repairs/README.md).
3. Update hard-coded counts: fix classes 17 to 19, compile classes 72 to 74, no-fix stays 55, fixtures 19 to 22, total codes 87 to 89. Check every file that states these counts: [m1-decisions.md](../m1-decisions.md), [plan-visual.md](../plan-visual.md), and [core-plan.md](../core-plan.md) (exact lines checked by `verify.mjs`); [README.md](../../README.md), [kriv/spec/README.md](../../kriv/spec/README.md), and [repairs/README.md](../../kriv/spec/repairs/README.md); [m2.rs](../../kriv/compiler/tests/m2.rs), [m4.rs](../../kriv/compiler/tests/m4.rs), and [verify.mjs](../../kriv/spec/verify.mjs).
4. Run `node kriv/spec/verify.mjs` and `cargo test --workspace --manifest-path kriv/Cargo.toml`.
5. Run the E007 fix first because it applies to more dev tasks. After each fix, re-run the 25 dev tasks at the same model and setting, add a row to [dev-results.md](dev-results.md), and follow the keep, held-out, and stop rules in [context.md](context.md).
