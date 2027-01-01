# G2 — functions and closures (archived)

- **Status:** archived
- **Archived:** 2027-01-01
- **Outcome:** done (set kept)
- **Replaced by:** None
- **Original location:** `docs/progress/patch-plan.md`

## Phase 2 result (2027-01-01)

The design review confirmed the set before the measurement: it found the implementation follows the locked spec delta for all forms, keeps the Kriv strengths (explicit Bool conditions, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, structured errors, one formatter), adds no form without a job, and confirms the v1-only budget change to 2,250 estimated tokens. It found no blocking gap. Cost facts confirmed: reference 7,643 characters, 1,183 words, 2,248 estimated tokens of the 2,250 v1 budget (measured `cl100k_base` 2,250 and `o200k_base` 2,254); four stdlib lines add 526 characters; 4,695 hand-written lines added or changed, with 46 focused tests plus the updated `v1.rs` baseline test; the 3-test example passes twice, is canonical, and is idempotent; two no-fix rows (`KRV-E353`, `KRV-E354`).

The three pre-registered dev repeats then ran at the fixed setting in Kriv v1 mode with the full G1 plus G2 set active, with report names `g2-functions-repeat1-kriv-hy4-flash-nothinking` through `g2-functions-repeat3-kriv-hy4-flash-nothinking` in `bench/results/g2/`.

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 68.0% (17/25) | 84.0% (21/25) | 56.0% (14/25) | 1.16 | 29 | 37.9% (11/29) | [repeat 1](../../../bench/results/g2/g2-functions-repeat1-kriv-hy4-flash-nothinking.md) |
| Repeat 2 | 64.0% (16/25) | 80.0% (20/25) | 52.0% (13/25) | 1.24 | 31 | 45.2% (14/31) | [repeat 2](../../../bench/results/g2/g2-functions-repeat2-kriv-hy4-flash-nothinking.md) |
| Repeat 3 | 68.0% (17/25) | 76.0% (19/25) | 52.0% (13/25) | 1.28 | 32 | 34.4% (11/32) | [repeat 3](../../../bench/results/g2/g2-functions-repeat3-kriv-hy4-flash-nothinking.md) |
| **Mean** | **66.7% (16.67/25)** | **80.0% (20.0/25)** | **53.3% (13.33/25)** | **1.23** | **30.7** | **39.1% (36/92)** | |
| Baseline (kept G1 Phase 2 mean) | 76.0% (19.0/25) | 89.3% (22.33/25) | 50.7% (12.67/25) | 1.04 | 26.0 | 47.4% (37/78) | [G1 Phase 2](../../progress/dev-results.md#g1-core-syntax-set-phase-2-2027-01-01) |
| Bar | — | mean ≥ 80.0% (20/25); each stable-pass failure needs a found cause and a fix | — | — | — | — | |

- **Growth gate:** exact spec delta (Phase 1); tests pass (46 focused tests plus updated `v1.rs`; `node check.mjs` passed all 16 checks before the runs); example program (3 tests, canonical, idempotent); cost fits (reference inside the 2,250-token v1 budget; 4,695 hand-written changed lines; two new no-fix rows); design review confirmed; and no clear regression (mean final pass 80.0% is in the G1 baseline range 80.0-96.0% and meets the pass bar; every stable-pass failure has a found cause and a verified fix in [dev-results.md](../../progress/dev-results.md#g2-functions-and-closures-phase-2-2027-01-01)). All eight stable-pass failure occurrences (`chess-move-validator` in all three repeats, `next-birthday` in all three, `cron-next` in repeat 2, `http-get-user` in repeat 3) were solution-side bugs with verified fixes; no set or compiler change. The other failures (`json-patch-apply` in all three repeats, `sql-select` in repeats 1 and 3, `mini-interpreter` in repeats 2 and 3) are on the four non-stable dev tasks.
- **Risk note:** `KRV-E350` is the top class cost (mean 9.90; 7.96 / 10.53 / 11.21) and appears in rounds before several failures. `KRV-E353` and `KRV-E354` did not appear in any run. `List.sort_by` appears in three tasks in every repeat (9 task-runs); lambdas appear in `merge-intervals` and `sql-select` every repeat (6 task-runs), and a named function value appears in `poker-eval`. `List.map`, `List.filter`, and `List.fold` were not used. The mean final pass is at the low end of the G1 baseline range even though the mean bar is met.
- **Decision:** keep the set. All forms stay in the v1 files with the 2,250-token v1 reference budget; set 2 is `kept` in [language-target.md](../../progress/language-target.md#target-features-in-order); held-out v2 was not run and stays locked.
- **Records:** [dev-results.md](../../progress/dev-results.md#g2-functions-and-closures-phase-2-2027-01-01), [bench/results/README.md](../../../bench/results/README.md), [progress-log.md](../../progress/progress-log.md), [language-target.md](../../progress/language-target.md#target-features-in-order).

## Original plan text

# Active plan: G2 — functions and closures (growth, Phase 1 implemented)

Status: active plan (2027-01-01); Phase 0 done; plan review done with one wording fix; Phase 1 (implementation in the v1 files) done; Phase 2 (design review, dev measurement, decision) next. Growth track, set 2 in [language-target.md](../../progress/language-target.md#target-features-in-order): first-class functions and closures, with higher-order library helpers. This plan starts from the kept G1 core syntax set in the next-version (v1) files and does not reopen set 1. All set work lands in the v1 files (`kriv/spec/v1/`, the `kriv-v1` binary, `bench/reference/kriv-v1.md`, new v1 tests and example); v0 stays frozen, and no task, note, or run file changes in Phase 0 or Phase 1. Phase 0 is docs-only.

## Why this set

- **Set 2 of the growth order.** Functions are top-level only today: there are no function values, closures, or function types, so callbacks, comparator sort, and reusable algorithms have no form. `List.sort` works in place only for `[Int]` and `[String]`; every other element type fails with `KRV-E332`. The order rule in [language-target.md](../../progress/language-target.md#ordering-rules) puts higher-order library helpers after function values and before generics.
- **First for completeness, then measured.** The v1 Phase 3 audit found no genuine arrow function in dev logs ([dev-results.md](../../progress/dev-results.md#v1-phase-3-adaptation-audit-2026-12-25)). This set closes the language gap; the dev measurement checks for a clear regression against the kept G1 baseline and does not demand a gain.
- **Largest type and runtime change so far.** The C backend has no function values today. The set adds function types, lambdas, ref-counted closures with capture by reference, effects on function types, comparison rules, and four pure helpers. The plan keeps each new form to one job and reuses existing error classes where they already fit.

## Set forms

1. **Function types:** `fn(T, ...) -> R` (omit `-> R` for no result), optional `needs { caps }` (pure if omitted), and nullable forms. Fitting requires matching parameters and result, with the found needs a subset of the expected needs.
2. **Function values and lambdas:** a named function used as a value, and an anonymous function `fn(p: T, ...) -> R { body }` with typed parameters and an optional result type. Values are called with `(args)`; struct fields of function type are called with `e.field(args)`.
3. **Closures:** lambdas capture enclosing locals, parameters, and match bindings by reference through shared ref-counted heap cells. Each `let` execution and each `for` iteration is a fresh binding. Cycles are allowed and not freed.
4. **Higher-order library helpers:** four pure v1 methods on `[T]`: `List.sort_by`, `List.map`, `List.filter`, and `List.fold`.

The set is scoped, tested, and judged as one unit. Do not split it into single forms.

## Spec delta

The rules below are the exact delta on top of the kept G1 v1 spec. They use the current v1 reference, catalog, and stdlib as the base. A rule change needs an update to this plan before code.

### 1. Function types

- **Grammar:** add function types and parenthesized types to the v1 type grammar:
  - `fn ( [type { , type }] ) [ -> type ] [ needs { caps } ]`
  - `( type )` for grouping.
  - The parameter list may be empty. The result type is optional; omit `-> R` for no result. The `needs` clause is optional; omit it for a pure function type.
  - A function-type `needs` list follows the function rule: it must name at least one capability; `needs {}` is a syntax error (`KRV-E007`), as in a function clause. The capability list is closed (`KRV-E201`), has no duplicates (`KRV-E202`, fix), and uses canonical order `console, fs, http, net, random, time` (`KRV-E203`, fix). There is no unused-capability check (`KRV-E205`) on function types.
  - A general union other than `T | Null` stays `KRV-E111`; wrong type-argument use stays `KRV-E112`; malformed type syntax is `KRV-E007`.
- **Grouping and `needs` binding:**
  - The result parses a full type. `fn(T) -> R | Null` is a function that returns `R | Null`. `(fn(T) -> R) | Null` is a nullable function value whose function has a result; the parentheses are required. `fn(T) | Null` is a nullable function value with no result; no parentheses are needed.
  - `fn(Int) -> fn(Int) -> Int` is a function that returns a function (right-associative).
  - A `needs` clause binds to the nearest function type. To put `needs` on a function type whose result is a function type, parenthesize the result: `fn(Int) -> (fn(Int) -> Int) needs { console }` gives `console` to the outer type. Inside the parentheses, `fn(Int) -> Int needs { console }` keeps `console` on the inner type.
- **Type text:** error `found`/`needed` fields and `kriv-v1 spec` print function types canonically: `fn(Int, String) -> Bool`, `fn(Int)`, `fn(Int) -> Int needs { console, fs }`, `fn(Int) | Null`, `(fn(Int) -> Int) | Null`, and `fn(Int) -> Int | Null`. Needs are listed in canonical order and omitted when empty.
- **Fitting:** `fits(found, expected)` for function types holds when the parameter types match exactly, the result presence and type match exactly, and the found needs are a subset of the expected needs. There is no conversion and no variance. The existing nullable rule applies: a function type fits a nullable function type, and `null` fits it. A named function value has its declared needs in its type; a lambda has its inferred needs. A fit failure reports the normal type-mismatch code of the position (`KRV-E301` let annotation or literal field, `KRV-E325` assignment, `KRV-E302` return, `KRV-E323` argument or helper callback), with the found type printed with its `needs` clause.
- **Members:** a function type has no fields or methods (`KRV-E307`). Calls are defined in section 2. Indexing, iteration, `+`, and ordering follow sections 5 and the v1 type rules.

### 2. Lambdas and function values

- **Lambda grammar:** in expression position, a lambda is `fn ( [p: T { , p: T }] ) [ -> R ] { body }`. Parameters require type annotations. The body is a block. There is no `needs` clause; a `needs` token after the signature is `KRV-E007`. `fn` followed by `(` starts a lambda; `fn` followed by a name is a named function declaration, which stays top-level only; any other use of `fn` is `KRV-E007`.
- **Lambda type:** the result type is `R` when `-> R` is given; without it the lambda has no result. The needs are inferred (section 4). A lambda expression evaluates to a function value and runs no body code when it is created.
- **Control:** `return expr` returns from the nearest enclosing function or lambda. A result lambda must return on every path (`KRV-E303`); a return value mismatch is `KRV-E302`; a missing or extra return value is `KRV-E304`. A bare `return` exits a no-result lambda. `fail` propagates out of the lambda to the nearest handler. `break` and `continue` cannot cross a lambda boundary: inside a lambda they name only loops inside the lambda; a `break` or `continue` that would leave the lambda reports `KRV-E333`. A lambda body cannot contain a named `fn` declaration (`KRV-E007`).
- **Named function values:** a top-level named function name used outside a direct named call is a value of type `fn(T, ...) -> R needs { declared caps }` (the needs clause is omitted when the function is pure). Its type carries the function's declared needs; the rules for function declarations do not change. `main` follows the same rule.
- **Calls:**
  - `name(args)` where `name` resolves to a local, parameter, or match binding: its type must be a function type, and the call runs that value. If the binding's type is not a function type, report `KRV-E353` with found = that type.
  - `e.field(args)` where `field` is a struct field: evaluate `e` once and read the field. If the field type is a function type, call that value. If the field type is not a function type, report `KRV-E353` with found = the field type. A missing field stays `KRV-E307`. A safe member call `e?.field(args)` on a nullable `e` follows the v1 safe-call rule: a null receiver skips the arguments and yields `null`; otherwise the field value is called and the result is nullable. A missing field stays `KRV-E307`, and a non-function field type there reports `KRV-E353` with found = the field type.
  - Any other postfix call `expr(args)` (a parenthesized expression, an index expression, or a call result): evaluate `expr` once; a function type is called; any other type reports `KRV-E353` with found = the expression type.
  - A direct call to a top-level function name or a stdlib namespace keeps the existing named-call rule. Calling a type name or another non-callable construct keeps `KRV-E330`.
  - Argument checks are the named-call checks: argument count `KRV-E322`; argument type `KRV-E323`; and `KRV-E339` when the parameter is `String` and the argument is `Int` (the same one-patch fix). Evaluate the callee expression first, then the arguments left to right, as in named calls.
  - In `KRV-E322` and `KRV-E323`, `{fn}` is the callee source text (for example `f`, `t.apply`, or `xs[0]`), or `function` for a lambda literal.
  - A call to a no-result function value has type `Null` and may be used wherever `Null` is allowed, including an expression statement.
  - Calls need the capabilities in the callee's type (section 4).
- **Evaluation:** a function value is an immutable handle to a closure; copying the handle shares the closure. Creating a named function value has no side effect.

### 3. Closures and capture

- **Capture by reference:** a lambda refers to locals, parameters, and match bindings of enclosing functions and lambdas by reference. A captured binding lives in a shared heap cell that is created when the binding runs. All closures that capture the same binding share one cell. Assignment through any closure updates the cell; reads in the enclosing function and in other closures see the update.
- **Fresh bindings:** each execution of a `let` binding creates a fresh cell and binding. Each `for` iteration (list or range loop variable) creates a fresh binding and cell, so closures made in different iterations do not share the loop variable. Each `while` body execution creates fresh bindings for the `let` statements and loop-local declarations it runs. A match arm binding is fresh per arm execution.
- **Lifetime:** closures and cells are ref-counted heap values. A captured cell stays alive after its function returns while any closure holds it. Closures and cells may form cycles; cycles are allowed and not freed, as with lists and maps.
- **Shadowing:** normal lexical scoping applies. A later `let` with the same name creates a new binding and cell; closures made earlier keep the old cell. A lambda parameter shadows a captured binding of the same name.
- **Null narrowing:** narrowing is tracked per function body. A lambda starts with no narrowed captured locals (the enclosing function's narrowing does not flow into the lambda), and narrowing inside a lambda does not flow out. A captured nullable local needs its own `null` check inside the lambda.
- **Formatter:** a lambda body formats as a block. Print the signature and `{` on the current line; body statements go one per line indented two spaces past the indentation of the statement that contains the lambda; print `}` on its own line at that statement indentation. Any punctuation or operator that follows the lambda in the enclosing expression continues on the same line after `}` (for example `})`, `},`, or `)(2)`); a later lambda in the same statement starts at the same statement indentation. Use single spaces in the signature (`fn(x: Int) -> Int {`). Never merge a lambda body onto one line, and add no line breaks outside lambda bodies. The other formatter rules do not change. Formatting twice is identical.

### 4. Needs with function values

- **Lambda inference:** a lambda has no `needs` clause; its needs are the union of: capabilities of capability calls in its own body (including nested blocks and loops, but not nested lambda bodies); declared needs of named functions called in its own body; and all capabilities in the function types of function-value calls in its own body. List them in canonical order and omit the clause when the union is empty. Inferred needs are never reported as `KRV-E201`, `KRV-E202`, or `KRV-E203`. Calls inside a nested lambda count for that nested lambda's needs; the outer lambda gets them only when it calls the nested lambda's value.
- **Call site:** calling a function value requires every capability in its type, recorded at the call site like a direct capability call. A named function gets a missing capability through the existing `KRV-E204` chain and fix, which adds `{cap}` to the function's `needs` clause; `{callee}` is the callee source text, or `function` for a lambda literal. A test block gets the capabilities as a root; a test that needs `net` fails to compile with `KRV-E401`, so calling a `net` function value inside a test gives `KRV-E401`. A call in a named function gives the `KRV-E204` fix on the nearest named function up the chain.
- **Creating, passing, and returning:** creating, passing, returning, storing, or dropping a function value needs none of its capabilities. A pure function can create and return a closure that needs `console`; the capability is required only where the closure is called. `KRV-E204` and `KRV-E205` collect calls in a function body but not calls inside nested lambda bodies; a capability listed by a function that only creates a lambda is unused and is removed by the existing `KRV-E205` fix.
- **Fitting:** a needs function value passed where a pure function type is expected (a helper callback, or `let f: fn(Int) -> Int = log_int`) is a fit failure (`KRV-E323`, `KRV-E301`, `KRV-E325`, or `KRV-E302`) with the found type showing `needs { ... }`. A pure function value fits a needs function type because its needs are a subset (empty).
- **Helper callbacks:** helper callback parameters are pure function types. A named function or lambda with needs passed to a helper fails `KRV-E323` with the found type showing its needs.
- **Fix loop:** `kriv fix` already re-checks in rounds (cap 16). `KRV-E204` fixes that add capabilities to enclosing named functions use that loop; no new fix class is added.

### 5. Comparison and operators

- **`==` and `!=`:** structural comparison is unchanged for types without functions. If either operand type contains a function type (a function type itself, or a function type inside a struct, union, list, map, or nullable), and the comparison is not a null check, report `KRV-E354` with found = the operand type and needed = `a type without function values`. A null check is one operand of type `Null` and the other a nullable type `T | Null`; it stays allowed, including for nullable function types and for container types that contain functions (narrowing depends on it).
- **Order:** a mismatch between two operand types stays `KRV-E319`; `KRV-E354` applies when the operands otherwise fit. `KRV-E354` is a compile-time check only; it adds no runtime behavior.
- **Ordering and `+`:** `<`, `<=`, `>`, and `>=` and `+` on a function-containing type keep `KRV-E317`. Adding two Ints or joining two Strings is unchanged.
- **No identity:** function values have no identity comparison; comparing two function values is `KRV-E354`. `Json` cannot contain functions, so its comparison rules do not change.

### 6. Higher-order library helpers

Four new v1 methods on `[T]`. Their exact stdlib lines are in section 7. Common rules:

- Evaluate the receiver once, then the arguments left to right, once each. A callback must fit the pure function type named below. A non-fitting callback reports `KRV-E323` with `{fn}` = `List.<helper>` and needed = the needed text named for that helper; a wrong helper argument count reports `KRV-E322`; a non-list receiver keeps the existing member error (`KRV-E307`).
- A callback call that fails ends the helper call at once and propagates the failure (for example `KRV-R001` from `fail`). Earlier callback calls in the same helper keep their effects (for example captured variables and fakes). The list contents after a failed helper are unspecified unless stated.
- A callback value may be a named function value, a lambda, or any function value of the fitting pure function type. Callbacks cannot need capabilities.
- **`List.sort_by(cmp: fn(T, T) -> Int)`:** in place, stable, for any element type `T`. `cmp(a, b) < 0` puts `a` before `b`; `cmp(a, b) == 0` keeps their relative order; `cmp(a, b) > 0` puts `a` after `b`. The comparison order used by the sort is not specified; only the final order is. The receiver list is sorted in place and the call has no result (`Null` when used as a value). Mismatch needed text: `fn(T, T) -> Int` with `T` printed as the element type (for example `fn([Int], [Int]) -> Int`).
- **`List.map(f: fn(T) -> U) -> [U]`:** calls `f(x)` once for each element in index order and returns a new list of the results; the receiver is not changed. `U` is the result type of `f`. Mismatch needed text: `fn(T) -> U` with `T` printed as the element type and `U` kept as the result variable (for example `fn(Int) -> U`).
- **`List.filter(pred: fn(T) -> Bool) -> [T]`:** calls `pred(x)` once for each element in index order and returns a new list of the elements where it is true, in order; the receiver is not changed. Mismatch needed text: `fn(T) -> Bool` (for example `fn(Int) -> Bool`).
- **`List.fold(init: U, f: fn(U, T) -> U) -> U`:** left fold. Check `init` with no expected type (an empty list, empty map, or `null` init needs an annotation or another typed source; `KRV-E328` applies as usual); its type is `U`. Then check `f` against pure `fn(U, T) -> U` and evaluate it once. Start with `acc = init`; for each element `x` in index order set `acc = f(acc, x)`; return `acc`. An empty list returns `init` without calling `f`. Mismatch needed text: `fn(U, T) -> U` with `U` and `T` printed (for example `fn(Int, [Int]) -> Int`).
- **`List.sort()` stays unchanged** for `[Int]` and `[String]` only. For other element types `KRV-E332` stays, with the updated rule text that points to `List.sort_by`. No other helper is added; there are no method values and no partial application.

### 7. Reference, catalog, stdlib, and budget changes

- **Reference text:** the v1 reference replacement is the full draft at the end of this plan ("Reference draft (full v1 reference with G2)"). It changes five places relative to the kept G1 reference in [kriv/spec/v1/reference.md](../../../kriv/spec/v1/reference.md): Types adds function types and fitting; Memory adds closures, capture by reference, fresh `let`/`for` bindings, and `KRV-E354`; Expressions adds the lambda and function-value call paragraph; Formatter adds the lambda block format and canonical function-type print; the Modules sentence says `named functions are top-level` so function values can be locals. Measured (including the final newline): 7,643 characters, 1,183 words, estimated 2,248 tokens by `ceil(chars / 3.4)`; the kept G1 reference measures 6,790 characters, 1,042 words, estimated 1,998 tokens. Delta: +853 characters, +141 words, +250 estimated tokens. Current v1 reference size and gate headroom are in [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md). Phase 1 writes the draft to `reference.md`, re-measures `cl100k_base` and `o200k_base` into `kriv/spec/v1/reference-tokens.json`, regenerates the v1 counts, and syncs `bench/reference/kriv-v1.md`. If a wording change overflows the gate, trim wording without dropping a rule; a rule that cannot fit fails this gate.
- **Token gate change (v1 only):** raise the v1 reference budget from 2,000 to 2,250 estimated tokens (maximum 7,650 characters); keep the 1,500-word limit. The draft fits with 7 characters and 2 estimated tokens to spare. Reason: the set needs 853 more characters; fitting the old 2,000-token gate would need cutting about 840 characters (about 12%) from the already-compressed kept G1 text, which would drop or blur rules. The cap is a v1-only constant; the v0 gate stays at 2,000. Phase 1 adds `V1_TOKEN_BUDGET = 2250` in `kriv/spec/v1/spec_sources.mjs`, uses it in the `kriv/spec/v1/verify.mjs` budget check and label, and uses it in the v1 ledger display so [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md) shows `(budget 2,250)`; [kriv/spec/v1/README.md](../../../kriv/spec/v1/README.md) states the v1 budget; v0 `kriv/spec/spec_sources.mjs`, `kriv/spec/README.md`, and `kriv/spec/verify.mjs` do not change. If set 2 is rejected, Phase 2 reverts the constant, check, and label to 2,000 with the rest of the set.
- **Stdlib:** [kriv/spec/v1/stdlib.md](../../../kriv/spec/v1/stdlib.md) becomes the v0 stdlib with the title `# Kriv v1 stdlib` and exactly these four lines inserted after the `List.join` line, with no other change:

```markdown
- `List.sort_by(cmp: fn(T, T) -> Int)` — in place, stable; `cmp(a, b) < 0` puts `a` before `b`; any element type; `cmp` pure; failure propagates.
- `List.map(f: fn(T) -> U) -> [U]` — new list of `f(x)` in element order; `f` pure; failure propagates.
- `List.filter(pred: fn(T) -> Bool) -> [T]` — new list of elements where `pred(x)` is true, in order; `pred` pure; failure propagates.
- `List.fold(init: U, f: fn(U, T) -> U) -> U` — left fold: `f(acc, x)` for each element in order, from `init`; `f` pure; failure propagates.
```

  The four lines add 526 characters (522 text characters plus four line breaks) to the v1 stdlib and to the benchmark reference body; they are not counted in the reference token gate, which measures `reference.md`. v0 `kriv/spec/stdlib.md` stays frozen. Phase 1 changes the v1 stdlib check in `kriv/spec/v1/verify.mjs` from "exact copy of v0" to "v0 with the title changed and exactly these four lines inserted after `List.join`". `gen_tables_v1.mjs` also writes a v1 stdlib table `kriv/compiler/src/stdlib_v1.rs` from the v1 file; `kriv-v1 spec` prints that table; v0 `kriv/compiler/src/stdlib.rs` is unchanged.
- **Error catalog:** [kriv/spec/v1/errors.md](../../../kriv/spec/v1/errors.md), generated tables via `gen_tables_v1.mjs`: add two no-fix rows after `KRV-E352` (no number reuse; `KRV-E343`-`KRV-E348` stay absent):
  - `KRV-E353`: message `call needs a function, found {found}`; found: callee type; needed: `fn(...)`; state `no-fix`; reason: only functions, function values, and stdlib methods can be called, and a value of another type is not callable.
  - `KRV-E354`: message `cannot compare {found}; it contains a function`; found: operand type; needed: `a type without function values`; state `no-fix`; reason: function values have no equality, and a type that contains a function type cannot be compared structurally.
  - Row text updates (templates and states unchanged): `KRV-E201`, `KRV-E202`, and `KRV-E203` rules also cover function-type `needs` lists; `KRV-E204` rule adds function-value calls at the call site and `{callee}` = `function` for a lambda literal; `KRV-E205` rule notes that creating, passing, or returning a function value does not use its capabilities and that function types have no unused check; `KRV-E322` and `KRV-E323` rules define `{fn}` (callee text, `function` for a lambda literal, or the `List.<helper>` path); `KRV-E330` reason adds function values; `KRV-E332` rule points to `List.sort_by` for other element types.
  - No new fix class, no repair fixture, and no retired code reuse. `gen_tables_v1.mjs` writes the generated v1 files; `kriv/spec/v1/verify.mjs` passes.
- **Generated files and sync:** `gen_tables_v1.mjs` writes `catalog_v1.rs`, `stdlib_v1.rs` (new), `kriv/spec/v1/no-fix.md`, and `kriv/spec/v1/counts.md`; `bench/reference/kriv-v1.md` is synced to the v1 reference plus the v1 stdlib. v0 generated files (`catalog.rs`, `stdlib.rs`, v0 no-fix list and counts ledger) do not change.
- **Keyword list:** unchanged. No new keyword or token is added; `fn` already exists, and lambdas use the existing block braces. The keyword check in `kriv/spec/v1/verify.mjs` does not change.
- **Scope limits inside the delta:** no arrow `=>` lambdas (`=>` stays match-only), no `needs` clause on lambdas, no optional parameter types, no default arguments, no variadic functions, no function overloading, no function equality or identity, no method values, no partial application, no user generics, no other stdlib helpers, no separate closure syntax, and no v0 edits. The set keeps explicit Bool conditions, explicit `T | Null`, exhaustive `match`, `needs` effects, deterministic tests, structured errors, and one formatter.

## Reference draft (full v1 reference with G2)

Phase 1 writes this text to `kriv/spec/v1/reference.md`. It measures 7,643 characters, 1,183 words, and 2,248 estimated tokens (including the final newline).

```markdown
# Kriv v1 reference

Kriv compiles to C and a native binary. Pure unless `needs`. Stdlib: `spec/stdlib.md`.

## Lexical

UTF-8, LF; comments `#` to line end. Names `[A-Za-z_][A-Za-z0-9_]*` (`_` wildcard). Keywords are reserved except `from`: field, parameter or local name (not top-level). Int literals decimal digits. Strings: double quotes, escapes `\" \\ \n \t \r`; single quotes not strings (KRV-E002). No semicolons (KRV-E006); one statement per line.

Keywords: `fn` `type` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in` `break` `continue` `return` `fail` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`

## Types

`Int` (64-bit signed, wrapping; `/` truncates to zero, `%` keeps dividend sign; `/0`/`%0` fail), `Bool`, `String` (immutable Unicode scalars, scalar order), `Null` (`null`), `[T]` mutable list, `Map<V>` (String keys, insertion order), structs, tagged unions, `T | Null` (nullable; only union), function types `fn(T, ...) -> R` (omit `-> R` for no result; optional `needs { caps }`, pure if omitted; a value fits an expected function type when its needs are a subset; `(fn(T) -> R) | Null` and `fn(T) | Null` are nullable).

Built in: `Json = Null | Bool(Bool) | Int(Int) | Str(String) | Arr([Json]) | Obj(Map<Json>)`. Stdlib types: `HttpRequest`, `HttpResponse`, opaque `Tcp`. `Json.Null` is JSON null; `null` has type `Null`.

Exported top-level `type`/`fn` may refer to each other in any order. Struct `type P = { x: Int, y: Int }`: `P { x: 1, y: 2 }`. Union `type Side = White | Black` or `type Res = Ok { value: Json } | Err(String)`: qualified variants `Side.White`, `Res.Ok { value: v }`, `Res.Err("bad")`.

## Memory

Int/Bool/Null/String are immutable. List/Map/struct/union and closures are ref-counted heap values; assignment/argument passing copy the handle; mutations are shared; closures capture by reference; each `let` execution and `for` iteration is a fresh binding; cycles allowed and not freed. `==` and `!=` compare structurally (maps: same keys, any order; unions: same variant and payloads; never function-containing types, KRV-E354); on a cycle `==` fails (KRV-R009). `< <= > >=` take Int or String only; `==` needs matching types (or `T | Null` against `Null`).

## Expressions

Precedence low→high: `?:` (right); `??` (right); `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` `not`; postfix `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, `?.[i]`; primary. `+` adds Ints or joins Strings, never mixed. `and`/`or` short-circuit. Conditions are Bool; no truthiness.

`a?.f`, `a?.[i]`, `a?.m(args)`: nullable `a` evaluated once; if `null`, skip index/args and rest of chain, yield `null`; else `U | Null`. `a ?? b`: `a` (`T | Null`/`Null`) once; if not `null` return `a`, else evaluate `b` (`T`/`T | Null`/`Null`, same `T`); type `T` if `b` is `T`, else `T | Null` for nullable `a`, else `b`'s type. `cond ? x : y`: Bool `cond`; one branch runs; one type (same, `T | Null` for a `Null`/`T | Null` branch, or expected); no conversion.

Literals: `42`, `"hi"`, `true`, `false`, `null`, `[1, 2]`, `{ "a": 1 }` (Map, string-literal keys), struct/variant forms above. Elements/arguments/map values use context type; `[]`/`{}` need an expected type; one element type per literal (KRV-E336).

`let name = expr` infers; `let name: Type = expr` checks. Assignment `lvalue = expr` (name with `.field`/`[i]` steps).

`match expr { pat => expr, ... }`: expression; as a statement, arms: expressions, blocks, or one `return`/`fail`/`if` statement (a block arm, optional comma). Value arms: one expression type. Patterns: `_`, binding `x`, literal, `Type.Variant`, `Type.Variant(p, ...)`, `Type.Variant { f, g: pat }` (`f` binds `f`). Union match covers every variant; literal match needs `_` or a binding. In `if`/`for`/`while`/`match` headers, `{` starts the block; parenthesize struct literals.

`fn(p: T, ...) -> R { body }` is an anonymous function value (omit `-> R` for no result; typed parameters; block body; no `needs` clause, needs inferred); `return` exits it, `break`/`continue` cannot cross it. A named function as a value has its `fn(T, ...) -> R` type and declared `needs`. Calling a function value needs its type's capabilities.

## Statements

- `for x in list { }`, `for i in a..b { }`: half-open ascending range; both ends evaluate once; list length read once; `break`/`continue` to nearest loop; `_` drops the variable.
- `while cond { }`: Bool `cond` before each iteration; return paths, `needs` as `for`.
- `if cond { } else if cond { } else { }`.
- `return expr` returns a value; bare `return` exits a no-result function; result functions return on every path (KRV-E303).
- `fail expr`: runtime error (KRV-R001), String message.
- Any expression is a statement; value dropped.

Null narrowing: local `x: T | Null` is `T` right of `x != null and ...` and `x == null or ...`, in `if`/`else` blocks for `x != null`/`x == null`, and after `if x == null { ... }` that always exits (`return`/`fail`/`break`/`continue`); ends on `x` reassignment.

## Functions and needs

`fn name(p: T, ...) -> R needs { caps } { body }`

Omit `-> R` for no result, `needs` when pure; named functions are top-level. `fn main()` is the build/run entry: no parameters or result.

Capabilities (closed order): `console`, `fs`, `http`, `net`, `random`, `time`. Lists exactly those used by calls/callees. Missing: KRV-E204, one patch adds it up the call chain to each root, across files. Unused: KRV-E205, removed. Out of order: KRV-E203, sorted. Duplicate: KRV-E202, deleted. Roots: `main`, `test` blocks (needs fakeable), functions with no caller.

## Modules

One file, one module. Imports first: `import { a, B } from "./util.kriv"`; path relative, `.kriv`, imported once; formatter sorts names; acyclic. Reserved: built-in type names, `min`, `max`, stdlib namespaces `console fs http json net random str time fake`; `main` is the entry name.

## Tests

A test is a root: `test "name" { ... }` holds setup, `expect expr` (Bool; `actual == expected` failures report test name, line, expected, actual, first difference path (KRV-T001, no fix)), `expect_fail expr, "message"` (exact message). Setup (test blocks only): `fake.clock(ms)` (`time.sleep` advances it), `fake.seed(n)`, `fake.file`, `fake.http` routes, `fake.output`, `fake.requests`, `fake.sleeps`, `fake.random` script. Isolation: clock 0, seed 0, empty temp fs, no routes, empty console/call logs. `net` has no fake; a test needing `net` fails to compile (KRV-E401). `kriv test` runs the entry file's tests and imports, twice, in reverse order; results must match.

## Errors as data

Compile errors: `code`, `file`, `line`, `column`, `state` (`fix`/`no-fix`), `message` (one template per code), `found`, `needed`, plus one patch of exact edits for `fix` (same JSON field names). All independent errors appear in one run. Every `no-fix` has a reason; a guess is `no-fix`. Runtime `KRV-Rxxx`, tests `KRV-Txxx`; catalog `spec/errors.md`.

## Formatter

`kriv fmt`: 2-space indent; one statement per line; `{` ends line; `} else {`; `while cond {`; match arms one per line, trailing comma; bare statement arms become blocks; single spaces around binary operators, `??`, `?`/`:` in `?:`, after `,`/`:`; none in `?.`, `?.[i]`; parameter/argument/list/map/struct/needs lists never wrap; type declarations one line; no column alignment; one blank line between top-level items, none in blocks; LF, final newline; statement order kept. Anonymous function bodies format as blocks; function types print canonically, with parentheses around a nullable function with a result. Formatting twice is identical.
```

## Tests

New tests live in `kriv/compiler/tests/v1_functions.rs` (new file). Update `kriv/compiler/tests/v1.rs`: its baseline test must assert the G1 plus G2 v1 state (v1 reference has function types and lambdas, v1 stdlib has the four helpers, v1 catalog has `KRV-E353` and `KRV-E354`); the v1 token budget is checked by `kriv/spec/v1/verify.mjs` and the generated v1 counts ledger. Tests assert exact error sets (code, state, found, needed, message, no-fix reason, and fix patch where present), runtime evaluation order, formatter output and idempotence, and v1 task validation. The planned list is about 45 focused tests:

- **Function types, parser, and formatter (5 tests):** type grammar with results, no result, multiple parameters, nested function results, `needs` on types, parenthesized grouping, and the three nullable forms (`fn(Int) -> Int | Null`, `(fn(Int) -> Int) | Null`, `fn(Int) | Null`); type errors (`needs {}` is `KRV-E007`; `KRV-E201`, `KRV-E202` fix, `KRV-E203` fix on a function type; `KRV-E111` for other unions; malformed type `KRV-E007`); lambda grammar (typed parameters, with and without `-> R`, block body; untyped parameter, `needs` on a lambda, and misplaced `fn` are `KRV-E007`); formatter canonical output (function types, removed redundant parentheses, kept parentheses for `(fn(Int) -> Int) | Null` and a parenthesized function result that carries the outer `needs`, lambda block format in `let`, argument, return, and struct-field positions, idempotence); type text in diagnostics (`KRV-E301` and `KRV-E323` show found types with `needs`).
- **Named function values and calls (8 tests):** named function value type and call, and reassignment to another matching function value; declared needs in a named function value type with fit failures (`KRV-E301` let annotation, `KRV-E325` assignment, `KRV-E302` return) and a pure function value fitting a needs function type; function-value call argument checks (`KRV-E322` and `KRV-E323` with `{fn}` = callee text and `function` for a lambda literal; `KRV-E339` Int-to-String argument fix); `KRV-E353` for a typed non-function callee (local, parameter, field, index element, parenthesized expression; found = type, needed = `fn(...)`) and `KRV-E330` for a type name call; field function calls `t.apply(x)` and `counter.next()` with the receiver evaluated once, safe member calls `t?.apply(x)`, and missing field `KRV-E307`; postfix calls on a parenthesized lambda, an index expression, and a call result; no-result call type `Null` in statement and value positions; lambda control flow (`KRV-E303`, `KRV-E302`, `KRV-E304`, bare `return`, nested lambda `return` exits the inner lambda, `fail` propagates, named `fn` in a lambda is `KRV-E007`).
- **Needs with function values (6 tests):** lambda inferred needs from a direct capability call and the exact `KRV-E204` fix on the enclosing named function after `kriv fix` re-checks; lambda calling a named function with needs and a function value with needs (union in canonical order; a lambda that is never called adds no need; `KRV-E205` removes a listed capability used only to create a lambda); `KRV-E204` for a call to a function value (`{callee}` = variable, field text, or `function` for a lambda literal) and a chain across two functions with fix rounds; test roots (console-needing closure allowed with fakes; `net`-needing closure gives `KRV-E401`); function-type needs list errors (`KRV-E201`, `KRV-E202` fix, `KRV-E203` fix; no `KRV-E205` on a function type); a pure function that creates and returns a needs closure, and a named function calling a needs parameter that gets the `KRV-E204` fix.
- **Closures and capture (9 tests):** capture of a parameter and a mutable local by reference, with two closures sharing one cell (`make_counter`); fresh binding per `let` execution in a `while` loop; fresh binding per `for` iteration for list and range loops; nested lambdas capturing transitively; returned closure outliving its frame with mutations visible through the captured list or struct; shadowing with a later `let` and with a lambda parameter; captured function-typed variable called by a closure, reassignment changing the call target, and the lambda type's needs including the called function value's needs; closure and cell cycle (closure captures a list that contains the closure; runs and exits without a crash); null narrowing (captured nullable local not narrowed from the enclosing function, explicit `if x == null` check inside the lambda narrows, and lambda narrowing does not flow out).
- **Comparison and operators (3 tests):** `KRV-E354` exact found and needed for `==` and `!=` on a function type, a struct with a function field, a list of functions, a map of functions, a union with a function payload, and a nullable function against another value, in both operand orders; null checks on nullable function types allowed (`f == null`, `f != null`, narrowing in `and` conditions and after an always-exit `if`; two nullable function values compare with `KRV-E354`); `KRV-E317` for ordering and `+` on function-containing types, `KRV-E319` before `KRV-E354` for mismatched operands, and unchanged equality on a struct without functions.
- **Library helpers (12 tests):** `List.sort_by` on `[[Int]]` with a named comparator (in place, stable for equal keys, empty, single, and duplicate lists; comparator argument order); `sort_by` with a capturing lambda comparator on `[Task]` and a no-result call used as a value; comparator `fail` propagating `KRV-R001` with later calls not run; `sort_by` type errors (non-function, wrong arity, wrong parameter or result type, needs comparator → `KRV-E323` needed `fn([Int], [Int]) -> Int`; helper arity `KRV-E322`; non-list receiver `KRV-E307`; `[[Int]].sort()` keeps `KRV-E332` with the updated rule text); `List.map` with a named function and a lambda (new list, receiver unchanged, order, empty list, result type inference and `KRV-E301` on an annotated mismatch); `map` errors (non-function, wrong parameter, needs callback → `KRV-E323` needed `fn(Int) -> U`; helper arity `KRV-E322`; callback `fail` stops and propagates); `List.filter` order, empty list, receiver unchanged, and errors (`KRV-E323` needed `fn(Int) -> Bool`; needs callback); `List.fold` left-fold order, empty list returning `init` without calling `f`, `U` from `init` for list and struct values, and callback `fail`; `fold` errors (`[]` init without annotation is `KRV-E328`; callback mismatch → `KRV-E323` with the concrete needed type; wrong `init` type; helper arity `KRV-E322`); needs callbacks rejected for all four helpers with the found type showing `needs { console }`; receiver and argument evaluation once, left to right, with a callback side effect through a captured counter; a callback failure after earlier successful callbacks keeps the earlier side effects.
- **Example and task validation (2 tests):** one test runs `kriv-v1 test` on temp copies of the example files below and checks the three tests pass twice in normal and reverse order; it runs `kriv-v1 fmt` on temp copies of both files, checks the output is the canonical text, and checks a second format changes nothing. Route and task checks: `validate-dev-kriv-v1`, heldout and heldout-v2 Kriv v1 validation, and v0 and TypeScript validation still pass.

Checks for the implemented set: `node check.mjs v1-feature` (whitespace, Rust tests, release build, v0 spec, v1 spec, dev validation in Kriv v1 mode), then full `node check.mjs` before the dev measurement. `node kriv/compiler/tools/gen_tables_v1.mjs` must leave the generated v1 files matching the v1 sources; `node kriv/spec/verify.mjs` must still pass unchanged; no v0 spec, catalog, fixture, v0 test, task, note, or report file may change.

## Example program

Location (added in Phase 1): `kriv/examples/v1-functions/ops.kriv` and `kriv/examples/v1-functions/app.kriv`. It is a small program with two `needs { console }` functions (`show`, `run_show`) and pure code elsewhere; it uses all set forms: function types (including `fn(Int) -> Int`, `fn([Int], [Int]) -> Int`, `fn(Int) needs { console }`, and the nullable `(fn(Int) -> Int) | Null`), named function values (`double`, `compare_rows`, `by_priority`, `show`), lambdas, capture by reference (`make_adder` captures its parameter; `make_counter` returns two closures over one mutable `let` cell), function-typed struct fields (`Transform.apply`, `Counter.next`, `Counter.reset`), a nullable function value with null checks and narrowing (`maybe_scale`), `List.sort_by` on `[[Int]]` and `[Task]`, `List.map` (`score_texts`), `List.filter` (`tasks_up_to`, with a captured parameter), and `List.fold` (`row_sum`). The three tests pass with `kriv-v1 test` (twice, in normal and reverse order), and both files are formatter-canonical and idempotent. The example test works on temp copies so it never rewrites the repository example.

`ops.kriv`:

```kriv
type Transform = { name: String, apply: fn(Int) -> Int }

type Counter = { next: fn() -> Int, reset: fn() }

type Task = { name: String, priority: Int }

fn double(x: Int) -> Int {
  return x * 2
}

fn run_transform(t: Transform, x: Int) -> Int {
  return t.apply(x)
}

fn apply_twice(f: fn(Int) -> Int, x: Int) -> Int {
  return f(f(x))
}

fn maybe_scale(f: (fn(Int) -> Int) | Null, x: Int, fallback: Int) -> Int {
  if f == null {
    return fallback
  }
  return f(x)
}

fn make_adder(step: Int) -> fn(Int) -> Int {
  return fn(x: Int) -> Int {
    return x + step
  }
}

fn make_counter() -> Counter {
  let n = 0
  let next = fn() -> Int {
    n = n + 1
    return n
  }
  let reset = fn() {
    n = 0
  }
  return Counter { next: next, reset: reset }
}

fn score_texts(numbers: [Int]) -> [String] {
  return numbers.map(fn(x: Int) -> String {
    return "n=" + str.from_int(x)
  })
}

fn row_sum(row: [Int]) -> Int {
  return row.fold(0, fn(acc: Int, n: Int) -> Int {
    return acc + n
  })
}

fn compare_rows(a: [Int], b: [Int]) -> Int {
  return row_sum(a) - row_sum(b)
}

fn by_priority(a: Task, b: Task) -> Int {
  return a.priority - b.priority
}

fn sorted_rows(rows: [[Int]]) -> [[Int]] {
  rows.sort_by(compare_rows)
  return rows
}

fn sorted_tasks(tasks: [Task]) -> [Task] {
  tasks.sort_by(by_priority)
  return tasks
}

fn tasks_up_to(tasks: [Task], level: Int) -> [Task] {
  return tasks.filter(fn(t: Task) -> Bool {
    return t.priority <= level
  })
}

fn show(n: Int) needs { console } {
  console.print(str.from_int(n))
}

fn run_show(f: fn(Int) needs { console }, n: Int) needs { console } {
  f(n)
}
```

`app.kriv`:

```kriv
import { Task, Transform, apply_twice, double, make_adder, make_counter, maybe_scale, run_show, run_transform, score_texts, show, sorted_rows, sorted_tasks, tasks_up_to } from "./ops.kriv"

fn main() {
  let t = Transform { name: "double", apply: double }
  let _ = run_transform(t, apply_twice(make_adder(3), 4))
}

test "function values and closures" {
  let scale = make_adder(3)
  expect scale(4) == 7
  expect apply_twice(scale, 1) == 7
  let t = Transform { name: "double", apply: double }
  expect run_transform(t, 5) == 10
  let maybe: (fn(Int) -> Int) | Null = scale
  expect maybe_scale(maybe, 2, 0) == 5
  expect maybe_scale(null, 2, 9) == 9
  let counter = make_counter()
  expect counter.next() == 1
  expect counter.next() == 2
  counter.reset()
  expect counter.next() == 1
  let a = make_adder(1)
  let b = make_adder(10)
  expect a(1) + b(1) == 13
}

test "types, helpers, and sorting" {
  expect score_texts([1, 4]) == ["n=1", "n=4"]
  let rows = [[3, 1], [2], [1, 1]]
  expect sorted_rows(rows) == [[2], [1, 1], [3, 1]]
  let tasks = [Task { name: "b", priority: 2 }, Task { name: "a", priority: 1 }, Task { name: "c", priority: 2 }]
  let sorted = sorted_tasks(tasks)
  expect sorted == [Task { name: "a", priority: 1 }, Task { name: "b", priority: 2 }, Task { name: "c", priority: 2 }]
  expect tasks_up_to(sorted, 1) == [Task { name: "a", priority: 1 }]
}

test "needs and lambdas" {
  let base = 5
  let add = fn(x: Int) -> Int {
    return x + base
  }
  expect add(2) == 7
  run_show(show, 4)
  expect fake.output() == ["4"]
}
```

## Cost checks (growth gate)

1. **Exact spec delta:** written above; Phase 1 follows it without rule changes. The reference replacement is the full draft above.
2. **Tests pass (Phase 1 done 2027-01-01):** 46 focused tests in `kriv/compiler/tests/v1_functions.rs` plus the updated `kriv/compiler/tests/v1.rs` baseline test pass; the example test and the route checks above pass (`node check.mjs v1-feature`, full `node check.mjs`, v1 task validation for all three suites). See the Phase 1 result section.
3. **Example program (Phase 1 done 2027-01-01):** added at `kriv/examples/v1-functions/ops.kriv` and `kriv/examples/v1-functions/app.kriv`; `kriv-v1 test` passes all 3 tests (twice, normal and reverse order), both files format canonically, and formatting twice changes nothing; the example test in `v1_functions.rs` keeps it covered by the route check.
4. **Cost fits:**
   - **Reference tokens (measured draft):** the set's reference text measures 7,643 characters, 1,183 words, and 2,248 estimated tokens by `ceil(chars / 3.4)`; the kept G1 reference measures 6,790 characters, 1,042 words, and 1,998 estimated tokens. The set adds 853 characters, 141 words, and 250 estimated tokens. The v1-only budget is 2,250 estimated tokens (maximum 7,650 characters) with the 1,500-word limit unchanged, so the draft fits with 7 characters and 2 estimated tokens to spare. Current v1 reference size and gate headroom are in [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md). Check: `node kriv/spec/v1/verify.mjs` token gate; re-measure the tokenizer counts into `kriv/spec/v1/reference-tokens.json` and regenerate the v1 counts. The budget rationale and the v1-only constant changes are in section 7; a rejected set reverts the budget to 2,000.
   - **Stdlib cost:** four new one-line helpers in [kriv/spec/v1/stdlib.md](../../../kriv/spec/v1/stdlib.md), 526 characters added (522 text characters plus four line breaks); no change to v0 stdlib. They are not part of the reference token gate.
   - **Compiler code (named, estimated size):** `kriv/compiler/src/ast.rs` (function types, parenthesized type, lambda expression, type printing); `kriv/compiler/src/parser.rs` (function type grammar, `needs` on types, parenthesized types, lambda expressions, postfix calls, call arguments); `kriv/compiler/src/checker/types.rs` (function-type fitting with needs subset, function types in structural types, type text); `kriv/compiler/src/checker/exprs.rs` (lambda typing, named function values, function-value calls including fields and postfix forms, `KRV-E353`, `KRV-E354` comparison rules, narrowing per function body); `kriv/compiler/src/checker/calls.rs` (function-value calls, the four `List` helpers with callback checks, `{fn}` text, helper error rows, `KRV-E332` wording); `kriv/compiler/src/checker/needs.rs` (lambda inferred needs, function-type capabilities at call sites, `KRV-E204`/`KRV-E205` collection skipping nested lambdas, `KRV-E401`); `kriv/compiler/src/checker/context.rs`, `model.rs`, `stmts.rs`, and `decls.rs` (capture marking side table for codegen, lambda control and return paths, `break`/`continue` boundary, type/needs rows); `kriv/compiler/src/formatter.rs` (lambda block layout, canonical function types and parentheses); `kriv/compiler/src/codegen.rs` (boxes for captured bindings from the checker capture table, closure entries, function-value calls, field and postfix calls, helper calls); `kriv/runtime/src/value.rs`, `runtime.rs`, `collections.rs`, `kriv_runtime.h` (ref-counted closure and box values, closure/box helpers, callback calls in `List.sort_by`/`map`/`filter`/`fold`, failure propagation across callbacks); `kriv/compiler/src/driver.rs` and the generated `stdlib_v1.rs` (v1 spec prints the v1 stdlib); `kriv/compiler/tools/gen_tables_v1.mjs` (writes the v1 stdlib table); `kriv/spec/v1/spec_sources.mjs` and `verify.mjs` (v1 budget constant, stdlib check, catalog checks); plus `kriv/spec/v1/reference.md`, `reference-tokens.json`, `stdlib.md`, `errors.md`, generated v1 `no-fix.md`/`counts.md`/`catalog_v1.rs`, `bench/reference/kriv-v1.md`, the new tests, and the example. Planning estimate: about 1,500-2,500 lines; Phase 1 replaces it with measured changed lines and test count.
   - **New error rows:** two no-fix rows `KRV-E353` and `KRV-E354`, plus the row text updates named in section 7 (`KRV-E201`-`KRV-E205`, `KRV-E322`, `KRV-E323`, `KRV-E330`, `KRV-E332`). No new fix class, no repair fixture, and no retired code reuse. `gen_tables_v1.mjs` writes the generated v1 files; `kriv/spec/v1/verify.mjs` passes.
5. **Design review:** before the dev measurement, a reviewer reads the delta, implementation, tests, example, and cost numbers and confirms the set keeps the Kriv strengths (explicit Bool conditions, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, structured errors, one formatter) and adds no form without a job. The review also confirms the v1-only budget change to 2,250 estimated tokens (or sends the draft back to trim wording inside the old v1 gate without dropping rules). Record the confirmation in this plan and the progress log; fix any gap before the run.
6. **No clear regression (dev measurement):**
   - **Run plan:** fixed setting only: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, `fix` patches offered; same 25 dev tasks, no task or note edits; Kriv v1 mode (`--kriv-v1`, `bench/reference/kriv-v1.md`, the `kriv-v1` binary) with kept G1 plus the full G2 set active. Three repeat runs, like the G1 baseline: reports `g2-functions-repeat1-kriv-hy4-flash-nothinking` through `g2-functions-repeat3-kriv-hy4-flash-nothinking`; work dirs `bench/runs/<report-name>`; run IDs `kriv-dev-g2-functions-repeat<N>-hy4-flash-nothinking`; results folder `bench/results/g2/` (add it to [bench/results/README.md](../../../bench/results/README.md#folder-layout) when the reports land). Raw runs stay in `bench/runs/`; full reports go to the `bench-runs` release through `run`. Task notes stay as written: the dev notes for `seeded-shuffle` and `retry-backoff` still say Kriv has no first-class functions or closures, and the notes for `json-patch-apply` and `shortest-path` still say `from` is reserved; record these caveats with the reports. Held-out v2 is not edited and stays locked.
   - **Baseline:** the kept G1 Phase 2 three dev repeats in [dev-results.md](../../progress/dev-results.md#g1-core-syntax-set-phase-2-2027-01-01): mean final pass 89.3% (range 80.0-96.0%), mean one-try 76.0%, mean first draft 50.7%, mean fix rounds 1.04, fix success 47.4%. The stable-pass set is the 21 dev tasks that passed all three G1 repeats (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`).
   - **Pass bar:** mean final pass over the three runs is at or above the low end of the G1 baseline range, 80.0% (20/25): in the baseline range or better. Every stable-pass task that fails in any run has a found cause and a fix recorded before the keep decision. Audit every new failure and recovered task from the report JSON. A flat one-try rate does not block a keep.
   - **Clear regression and revert:** mean final pass below 80.0%, or any stable-pass failure without a found cause and a fix. Fix the cause and rerun with new report names, or revert the whole set. The set is all forms and the v1-only budget change: on a reject, revert every G2 delta from the v1 files (function types, lambdas, closures, comparison, helpers, the four stdlib lines, the v1 stdlib table, the reference, catalog rows, the budget constant and label back to 2,000, tests, example), regenerate the v1 tables, sync `bench/reference/kriv-v1.md`, rebuild, run the full checks, record the reports and reason, and set the set's status in [language-target.md](../../progress/language-target.md#target-features-in-order). Do not keep a clear regression, do not split the set, and do not retry a rejected set without a new plan.
   - **Held-out v2:** stays locked and is not run by this plan; do not tune to it or to dev task names.

## Plan review and Phase 1 result (2027-01-01)

- **Review:** the draft was checked against the growth gate. The reference draft measures 7,643 characters, 1,183 words, and 2,248 estimated tokens by `ceil(chars / 3.4)` and fits the v1-only budget of 2,250 (2 tokens to spare). The four stdlib lines add 526 characters (522 text characters plus four line breaks), not 522 characters; the spec delta and cost checks are corrected. The v1 budget change touches only `kriv/spec/v1/spec_sources.mjs`, `verify.mjs`, and the v1 ledger; v0 stays at 2,000. The delta, tests, example, and scope limits are consistent with the growth gate; no rule changed.
- **Implementation:** Phase 1 implemented the full set in the v1 files: v1 spec files, generated `kriv/compiler/src/stdlib_v1.rs`, and `bench/reference/kriv-v1.md`; function types and parenthesized types in the AST, parser, checker, formatter, and diagnostics; lambdas with captured binding boxes and closures in C codegen and the runtime; `needs` inference and call-site checks for function values; `KRV-E353` and `KRV-E354`; the four `List` helpers in checker, codegen, and runtime; `kriv-v1 spec` prints the v1 stdlib.
- **Measured tokens:** `cl100k_base` 2,250 and `o200k_base` 2,254 in [reference-tokens.json](../../../kriv/spec/v1/reference-tokens.json) (re-measured with `tiktoken` 0.14.0). The CI estimate stays 2,248 of the 2,250 v1 budget.
- **Measured code (implementation; record edits excluded):** 4,695 hand-written lines added or changed: 1,558 added and 141 deleted in 28 tracked hand-written files, plus 2,996 new hand-written lines (2,818 test lines in `kriv/compiler/tests/v1_functions.rs`, 131 example lines, 47 runtime lines in `kriv/runtime/src/functions.rs`). Generated files (`catalog_v1.rs`, `stdlib_v1.rs`, `no-fix.md`, `counts.md`) and `bench/reference/kriv-v1.md` are excluded from that count.
- **Tests:** 46 tests in `kriv/compiler/tests/v1_functions.rs` passed; the updated `kriv/compiler/tests/v1.rs` baseline passed; `node check.mjs v1-feature` passed; full `node check.mjs` passed.
- **Example:** 3 tests in `kriv/examples/v1-functions/app.kriv` pass twice in normal and reverse order; both example files are formatter-canonical and idempotent.
- **Phase 2:** not started. The design review, three pre-registered dev repeats, and the keep or revert decision are next.

## Phases

- **Phase 0 — scope, spec delta, tests, example, and cost (done 2027-01-01):** this document. Docs-only; no code, spec, test, example, or run changes. Set 2 moves to `in plan` in [language-target.md](../../progress/language-target.md#target-features-in-order) with the measured draft cost.
- **Phase 1 — implement the set in v1 files (done 2027-01-01):** add the v1 budget constant and update the v1 verifier and ledger display; write the v1 reference, catalog rows, and stdlib (four lines, v1 title); extend `gen_tables_v1.mjs` and `kriv-v1 spec` for the v1 stdlib table; implement the compiler and runtime changes; add `kriv/compiler/tests/v1_functions.rs` and update `kriv/compiler/tests/v1.rs`; add the example; link the example from root [README.md](../../../README.md); update [kriv/spec/v1/README.md](../../../kriv/spec/v1/README.md), [docs/progress/README.md](../../progress/README.md), [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md) (generated), and the progress records; run `node check.mjs v1-feature` and full `node check.mjs`; record measured reference tokens, changed-line counts, test count, and example result in this plan and the progress log. v0 stays frozen.
- **Phase 2 — design review, dev measurement, and decision (next):** run the design review, then the three pre-registered repeats at the fixed setting; record the runs in [dev-results.md](../../progress/dev-results.md), the reports in `bench/results/g2/`, and the folder and report rows in [bench/results/README.md](../../../bench/results/README.md); apply the growth gate and no-regression bar. On a keep, set the set to `kept` in [language-target.md](../../progress/language-target.md#target-features-in-order), update the records, and archive this plan. On a reject, revert the whole set including the v1-only budget change, record the reason, set the set to `rejected`, and archive this plan with the reports.
- **Archive history:** the kept G1 plan is archived at [2027-01-01-g1-core-syntax-set.md](2027-01-01-g1-core-syntax-set.md); the completed v1 plan is archived at [2027-01-01-v1-syntax-familiarity.md](2027-01-01-v1-syntax-familiarity.md).

## Stage goal and gates

This section owns the active stage's bars. For this growth plan: accept set 2 only when the growth gate in [language-target.md](../../progress/language-target.md#growth-gate) passes in full (exact spec delta, tests, example program, cost fits, design review, no clear regression as defined above), with the v1 reference gate set to the v1 budget named in section 7. The standing performance keep rule and its bars stay as recorded in the archived v1 plan ([Stage goal and gates](2027-01-01-v1-syntax-familiarity.md#stage-goal-and-gates)); this plan schedules no performance experiments. The growth gate and the numeric run bar for this set are above; a flat one-try rate does not block a growth keep.

## Scope limits

- v0 stays frozen: do not edit v0 spec, reference, catalog, fixtures, v0 tests, task files, `bench/reference/kriv.md`, or kept reports.
- The set lands only in the v1 files named in [v1-scope.md](../../progress/v1-scope.md#v1-file-layout-locked), plus the new v1 example, test file, and v1 stdlib table; no new version scaffold is added. The v1 files hold the kept G1 set before Phase 1; v0 stays frozen.
- Do not split the set, add forms outside the delta, add alias layers, or add diagnostics/docs as a substitute. Do not reopen kept set 1 or retry rejected M6 work or rejected v0 fixes.
- Do not edit dev tasks, task notes, or locked held-out v2. Held-out v2 is not run by this plan.
- Fixed setting only; keep secrets out of files and raw runs out of git; link current counts to the ledgers instead of copying them.

## Next work block

1. **Review done (2027-01-01).** The spec delta, reference, tests, example, and cost checks were checked against the growth gate; one wording fix in this plan was applied.
2. **Phase 1 done (2027-01-01).** The set is implemented in the v1 files from the reviewed plan, with the tests, the example, the measured costs, and passing `node check.mjs v1-feature` and full `node check.mjs`.
3. **Then Phase 2.** Run the design review, the three pre-registered dev repeats, and the keep or revert decision.
4. **Held-out v2 stays locked and is not run.** Do not tune to it.
