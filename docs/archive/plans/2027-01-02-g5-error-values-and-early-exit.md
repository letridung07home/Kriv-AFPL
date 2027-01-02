# G5 — error values and early exit (archived)

- **Status:** archived
- **Archived:** 2027-01-02
- **Outcome:** done (set kept)
- **Replaced by:** None
- **Original location:** `docs/progress/patch-plan.md`

## Phase 2 result (2027-01-02)

The design review confirmed the set before the measurement: it found the implementation follows the locked spec delta for all forms, keeps the Kriv strengths (explicit Bool conditions with no truthiness, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, structured errors, one formatter), adds no form without a job, confirms the v1-only budget change to 2,950 estimated tokens and 1,550 words (v0 stays at 2,000), confirms prefix `try` over postfix `?`, the built-in `Result` type with unreserved `Ok`/`Err`, and the no-catching rule. It found no blocking gap; at review time no v0 file had changed versus pre-G5 commit `1e15c25`. Non-blocking notes: the v1 reference is extremely tight (2,948 of 2,950 estimated tokens and 1,536 of 1,550 words); `cond.rs` adds a union-id fallback from the scrutinee without a v1 gate, behavior-neutral for v0; the `errors.md` `KRV-E365` needed cell uses shorthand while the checker emits the concrete error type `F`. Cost facts confirmed: reference 10,023 characters, 1,536 words, 2,948 estimated tokens of the 2,950 v1 budget (max 10,030 characters and 1,550 words; measured `cl100k_base` 2,932 and `o200k_base` 2,942); stdlib unchanged at 78 signature lines and 11,216 characters; 38 focused tests in `v1_results.rs` plus the updated `v1.rs` baseline test; the 3-test example passes twice, is formatter-canonical and idempotent; `KRV-E363`-`KRV-E365` and the row updates; no v0 rule or compiler file changed.

The three pre-registered dev repeats then ran at the fixed setting in Kriv v1 mode with the kept G1, G2, G3, and G4 sets plus the full G5 set active, with report names `g5-results-repeat1-kriv-hy4-flash-nothinking` through `g5-results-repeat3-kriv-hy4-flash-nothinking` in `bench/results/g5/`.

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 80.0% (20/25) | 84.0% (21/25) | 60.0% (15/25) | 0.96 | 24 | 29.2% (7/24) | [repeat 1](../../../bench/results/g5/g5-results-repeat1-kriv-hy4-flash-nothinking.md) |
| Repeat 2 | 76.0% (19/25) | 84.0% (21/25) | 52.0% (13/25) | 1.12 | 28 | 46.4% (13/28) | [repeat 2](../../../bench/results/g5/g5-results-repeat2-kriv-hy4-flash-nothinking.md) |
| Repeat 3 | 88.0% (22/25) | 92.0% (23/25) | 56.0% (14/25) | 0.80 | 20 | 50.0% (10/20) | [repeat 3](../../../bench/results/g5/g5-results-repeat3-kriv-hy4-flash-nothinking.md) |
| **Mean** | **81.3% (20.33/25)** | **86.7% (21.67/25)** | **56.0% (14.0/25)** | **0.96** | **24.0** | **41.7% (30/72)** | |
| Baseline (kept G4 Phase 2 mean) | 66.7% (16.67/25) | 81.3% (20.33/25) | 45.3% (11.33/25) | 1.27 | 31.7 | 40.0% (38/95) | [G4 Phase 2](../../progress/dev-results.md#g4-numbers-and-text-phase-2-2027-01-01) |
| Bar | — | mean ≥ 80.0% (20/25); each stable-pass failure needs a found cause and a fix | — | — | — | — | |

- **Growth gate:** exact spec delta (Phase 1); tests pass (38 focused tests plus the updated `v1.rs`; full `node check.mjs` passed all 16 checks before the runs and after the records); example program (3 tests, canonical, idempotent); cost fits (reference inside the 2,950-token v1 budget; 3,085 hand-written changed lines; `KRV-E363`-`KRV-E365` plus the row updates); design review confirmed; and no clear regression (mean final pass 86.7% is above the G4 baseline mean 81.3% and the 80.0% pass bar; every stable-pass failure has a found cause and a verified fix in [dev-results.md](../../progress/dev-results.md#g5-error-values-and-early-exit-phase-2-2027-01-02)). Five stable-pass failure occurrences (`chess-move-validator` in repeats 1 and 2, `next-birthday` in repeats 1 and 2, and `poker-eval` in repeat 1) all have found causes and verified solution-side fixes; no set or compiler change. The other failures (`json-patch-apply` in all three repeats, `sql-select` in repeat 2, and `mini-interpreter` in repeat 3) are on the four non-stable dev tasks.
- **Risk note:** `KRV-E350` is the top class cost (mean 6.77; 5.53 / 9.41 / 5.38). The new G5 codes `KRV-E363`-`KRV-E365` did not appear in any run. No final solution used the built-in `Result<T, E>` type or `try` (existing task unions such as `PatchResult` stay distinct); the one coherent pair was not exercised in final solutions. The mean final pass 86.7% is above the G4 mean 81.3%; repeat final passes are 84.0%, 84.0%, and 92.0%.
- **Decision:** keep the set. All forms stay in the v1 files with the 2,950-token v1 reference budget, the 1,550-word limit, and prefix `try`; set 5 is `kept` in [language-target.md](../../progress/language-target.md#target-features-in-order); the kept G5 Phase 2 mean is the current dev baseline (mean final pass 86.7%, mean one-try 81.3%, first draft 56.0%, mean fix rounds 0.96, fix success 41.7%), and the kept G4 Phase 2 mean is the prior baseline; held-out v2 was not run and stays locked.
- **Records:** [dev-results.md](../../progress/dev-results.md#g5-error-values-and-early-exit-phase-2-2027-01-02), [bench/results/README.md](../../../bench/results/README.md), [progress-log.md](../../progress/progress-log.md), [language-target.md](../../progress/language-target.md#target-features-in-order).

## Original plan text

# Active plan: G5 — error values and early exit (growth)

Status: Phase 0 draft done and Phase 1 implemented (2027-01-02); Phase 2 next (design review and dev measurement pending). Growth track, set 5 in [language-target.md](../../progress/language-target.md#target-features-in-order): a standard result type (`Result<T, E>`) and a propagation operator (`try expr`) for error values and early exit. This plan starts from the kept G1 core syntax set, the kept G2 functions and closures set, the kept G3 generics, interfaces, and type aliases set, and the kept G4 numbers and text set in the v1 files and does not reopen them. All set work lands in the v1 files (`kriv/spec/v1/`, the `kriv-v1` binary, `bench/reference/kriv-v1.md`, new v1 tests and example); v0 stays frozen, and no task, note, or run file changes in Phase 0 or Phase 1. Phase 0 is docs-only.

## Why this set

- **Set 5 of the growth order.** `fail` takes a `String` message and ends the program path. Tagged unions can model a result by hand, but there is no standard result type or early-exit operator. Programs need typed recoverable errors next to `fail` and `T | Null`; this builds on `match`, unions, and generics. Sets 1-4 are kept, so no dependency blocks this set.
- **One coherent pair, not two unrelated additions.** A built-in generic tagged union `Result<T, E> = Ok(T) | Err(E)` is the standard value type; the prefix operator `try expr` unwraps `Ok(v)` to `v` and otherwise returns `Err(e)` from the nearest enclosing function or lambda that declares a `Result` result. Both reuse the kept G1-G4 rules: generic types and functions, aliases, exhaustive `match`, structural equality, `needs`, and the existing union runtime representation. No new literal syntax and no runtime representation are added.
- **Prefix `try`, not postfix `?`.** G1 already uses `?` for `?:`, `?.`, and `??`; a postfix `?` would collide in parsing and formatting. `try` is an unambiguous prefix keyword at unary precedence and reads as an explicit early-exit step. It is a v1-only keyword: `try` stays an identifier in frozen v0, and no Kriv task file or example uses `Result` or `try`.
- **A standard type, not a reserved everyday name.** `Result` is a reserved built-in type name (`KRV-E107`), like `Json`. `Ok` and `Err` are not reserved words or reserved names, so existing task unions such as `CreateOrderResult`/`RunResult` that declare `Ok`/`Err` variants stay valid; variants are qualified by the type or alias (`Result<Int, String>.Ok(1)`, `IntResult.Ok(1)`). Patterns omit type arguments and infer them from the scrutinee (`Result.Ok(v)`, `Result.Err(e)`).
- **Early exit stays explicit and safe.** `try` runs its operand once, yields the `Ok` payload, or returns the `Err` payload from the nearest Result-returning named function or lambda when the error type fits the declared error type. It never catches `fail` or runtime failures, it adds no capability, `needs` stay statically collected, and `try` never counts as a normal return path for `KRV-E303`.
- **Risks to close.** The v1 reference is nearly full (2,848 of 2,850 estimated tokens and 1,482 of 1,500 words), so the draft is measured and a v1-only budget raise is planned before code. Built-in `Result` monomorphization uses the existing 64-instance `KRV-E360` cap. Prefix parsing and formatter parentheses need exact rules. The draft adds three compile `no-fix` rows (`KRV-E363`-`KRV-E365`) with no runtime failure code.

## Set forms

1. **Standard result type `Result<T, E>`:** built-in nominal generic tagged union with variants `Ok(T)` and `Err(E)`; construction with type arguments or an alias; exhaustive patterns that infer type arguments; use in all normal type positions; aliases expand; structural equality; the existing 64-instance generic cap; reserved type name `Result`; wrong arity reports `KRV-E112`.
2. **Propagation operator `try expr`:** prefix keyword at unary precedence; operand must be built-in `Result<T, E>` after alias expansion (not nullable, `Json`, a type parameter, or a user union); yields `T` on `Ok(v)`; on `Err(e)` immediately returns the enclosing Result's `Err` value carrying `e` from the nearest named function or lambda whose declared result is `Result<U, F>` with `E` fitting `F`; evaluates the operand once; skips the rest of the containing expression and function path; never catches `fail` or runtime failures; `needs` stay static; not a return path for `KRV-E303`.
3. **Formatter, keywords, and error rows:** `try` keyword after `fail`; spacing and parentheses rules for `try`; Result generic syntax follows existing generic formatting; `Result` reserved; three new compile `no-fix` rows and five row rule updates; reference draft and v1-only budget update.

The set is scoped, tested, and judged as one unit. Do not split it into single forms.

## Spec delta

The rules below are the exact delta on top of the kept G1 plus G2 plus G3 plus G4 v1 spec. They use the current v1 reference, catalog, and stdlib as the base. A rule change needs an update to this plan before code.

### 1. `Result<T, E>` type, construction, and patterns

- **Built-in type:** `Result<T, E> = Ok(T) | Err(E)` is a built-in nominal generic tagged union with exactly two type parameters. It fits all normal type positions: annotations, parameters, results, struct and interface fields, lists, maps, nullable types, unions, generics, aliases, and function types. It is not `Json`: converting a Result to or from `Json` is user code.
- **Reserved name:** `Result` is a reserved built-in type name, so declaring a top-level type or type parameter named `Result` reports `KRV-E107` (rule updated). `Ok` and `Err` are not keywords and not reserved names; another union may declare variants named `Ok` or `Err`. No new literal syntax is added.
- **Construction:** generic literal rules apply. A Result value is built with explicit type arguments or with an alias: `Result<Int, String>.Ok(1)`, `Result<Int, String>.Err("bad")`, and, with `type IntResult = Result<Int, String>`, `IntResult.Ok(1)` and `IntResult.Err("bad")`. Inside generic code, type parameters are valid type arguments, for example `Result<U, E>.Ok(f(v))` and `Result<T, String>.Err("bad")`. Bare `Result.Ok(1)` is not valid construction: it reports `KRV-E112` (`Result takes 2 type argument(s)`; found = `Result`, needed = `Result<T, E>`, place = the `Result` type name), and its payload arguments still type-check; add the type arguments or use an alias. Type-position `Result`, `Result<Int>`, and `Result<Int, String, Bool>` report the same `KRV-E112` family (found = the whole written type form; needed = `Result<T, E>`; place = that written form).
- **Patterns:** patterns omit type arguments and infer them from the scrutinee, like other generic unions: `Result.Ok(v)` binds the `T` payload and `Result.Err(e)` binds the `E` payload. Aliases expand in patterns, so an alias-qualified pattern such as `IntResult.Ok(v)` is equivalent to `Result.Ok(v)`. Pattern forms include `Result.Ok(_)`, nested patterns, and struct-variant payload patterns when `T` or `E` is a struct or another union. `match` on a Result is exhaustive only with both variants (alias patterns cover the same two variants); a missing variant reports `KRV-E313` (rule note updated).
- **Order, equality, and runtime value:** construction evaluates payload arguments left to right once. `==` and `!=` compare structurally like other unions: same variant and equal payloads; a Result containing a function type in `T` or `E` reports `KRV-E354` as usual. A Result value is a normal union value in the existing runtime representation: no new runtime tag, allocation rule, or helper.
- **Arity and monomorphization:** `Result` expects two type arguments; wrong arity reports `KRV-E112` (rule updated) with message `Result takes 2 type argument(s)` and needed `Result<T, E>`. Distinct `Result<T, E>` instantiations monomorphize like user generic types. In the checker, built-in `Result` is a synthetic `GenericTypeDecl` entry in `Env::generic_types` (`result_idx`) with parameters `T` and `E`, template variants `Ok(T)` and `Err(E)`, `validated = true`, and no source declaration or module binding; its instances use the same `instances` cache, `concrete_count`, `fill_instance`, and `cap_reported` fields as user generic types, and `resolve_named_generic` special-cases the v1 reserved name `Result` to resolve its arguments and call `instantiate_generic_type(result_idx, args)`. `Result` also joins built-in name recognition (`is_reserved_name`, `known_type_name`, and bound lookup, where it is a non-interface built-in) under v1. Aliases and patterns expand to the same instance. The existing cap of 64 concrete instances (`KRV-E360`) applies to built-in `Result` with declaration name `Result` (rule updated). For `Result`, report `KRV-E360` once per checker run, at the written type form or literal type-name base whose resolution first requests the 65th distinct concrete instance (for an alias or generic substitution, the enclosing written type or literal form at the use site), with found = that written form's source text (for example `Result<Int, String>` or `IntResult`), needed = `at most 64 distinct instantiations`, message `generic instantiation limit exceeded for Result`, and state `no-fix`; the rejected instantiation becomes `Type::Error` and later over-cap requests do not report again. Existing user generic type and function `KRV-E360` place, found, and needed rules stay unchanged.
- **Aliases:** a Result alias is transparent (`type ParseResult = Result<Int, ParseError>`), prints expanded as a type, and expands in types, literals, and patterns under the kept G3 alias rules. Cycles through Result aliases report `KRV-E357` as for any alias cycle.

### 2. `try expr` propagation operator

- **Keyword and grammar:** `try` is a v1-only keyword, placed after `fail` in the keyword list (27 entries in the reference list). It stays an identifier in v0. `try expr` is a prefix unary expression at the same precedence as `-` and `not`, higher than `* / %` and lower than primary and postfix forms. Unary operators nest right to left: `try try f()` is `try (try f())`, `try -x` is `try (-x)`, and `try f().x` is `try (f().x)`; use `(try f()).x` to access a field on the unwrapped payload. No new parse error code is added.
- **Operand type:** the operand must have the built-in `Result<T, E>` type after aliases expand and generic type arguments resolve. Nullable `Result<T, E> | Null`, `Null`, `Json`, a user tagged union (even one with `Ok`/`Err` variants), a bare type parameter, and any other type report `KRV-E363` (`try needs a Result, found {found}`; found = the operand type, needed = `Result<T, E>`, place = the operand, state = `no-fix`). A missing or wrong operand type does not add a second `try` error.
- **Ok result:** on `Ok(v)`, `try expr` yields `v` with type `T`. The operand is evaluated once. The result can be used anywhere a `T` value fits (binding, argument, condition, match scrutinee, nested `try`).
- **Enclosing boundary:** the nearest enclosing named function or lambda is the boundary. To early-return an error, that boundary's declared result, after aliases expand, must be `Result<U, F>`. A lambda with declared `-> Result<...>` is its own boundary, even when nested inside another Result-returning function; a lambda with no declared result or a non-Result result is a boundary that rejects `try`, and analysis does not skip outward to an outer function. `main`, `test` blocks, no-result functions and lambdas, and functions or lambdas with a non-Result declared result report `KRV-E364` (`try needs a function returning Result, found {found}`; found = `no result` or the declared result type, needed = `a function returning Result`, place = the `try` token, state = `no-fix`).
- **Error type fit:** the operand's error type `E` must fit the boundary's declared error type `F` by the normal `fits` rules (aliases expand; no implicit conversion; for example `String` fits `String | Null`, but `String | Null` does not fit `String`). If `E` does not fit `F`, report `KRV-E365` (`try error type {found} does not fit function error type {needed}`; found = `E`, needed = `F`, place = the `try` token, state = `no-fix`). If the operand is not a Result, `KRV-E363` is reported instead; if the boundary is not Result-returning, `KRV-E364` is reported instead. One bad `try` reports one of `KRV-E363`, `KRV-E364`, or `KRV-E365`, in that checking order, with no cascade.
- **Early return:** on `Err(e)`, `try expr` constructs the boundary's declared `Result<U, F>` error value carrying `e` (the payload fits `F` by the rule above, with no conversion) and immediately returns it from that function or lambda. Evaluation stops there: remaining operands of the containing expression, arguments of an enclosing call, later branches, loop iterations, and later statements in that function or lambda do not run. The expression does not yield a value on this path. `try` inside a loop returns from the enclosing function or lambda, not just the loop; `break` and `continue` are unchanged.
- **No catching:** `try` handles only a `Result` value. `fail expr` still raises `KRV-R001` and runtime failures still raise their `KRV-Rxxx` codes; neither becomes a `Result.Err`, and `try` does not catch them. A `test` can check that a `fail` inside a `try` operand still fails with its exact message.
- **Return paths:** `try` is not a normal return path for `KRV-E303`. A result function still needs an explicit normal return on every path; for example `fn f() -> Result<Int, String> { try g(); }` has no normal return path and reports `KRV-E303` (rule note updated), while `fn f() -> Result<Int, String> { let x = try g(); return Result<Int, String>.Ok(x) }` is valid. A function whose result is `Result<U, F>` can satisfy `KRV-E303` through normal `return` statements and exiting control flow as before; `try` only adds an early error return at runtime.
- **Evaluation order and side effects:** the operand evaluates left to right once. On `Ok(v)`, only the operand ran; the value continues through the rest of the containing expression. On `Err(e)`, operations to the right, inside skipped argument lists, in untaken branches, or after the statement do not run. A `try` nested inside an operand runs in order; if the inner `try` returns early from the boundary, the outer `try` never runs.
- **`needs` and tests:** `needs` are collected statically from the whole function or lambda, including `try` operands and code after an early return that may be skipped at runtime. `try` adds no capability, catches nothing, and changes no fake or test isolation rule. Capability errors and patches stay `KRV-E202`-`KRV-E205`.

### 3. Formatter, keywords, catalog, reference, and budget changes

- **Formatter:** `try expr` prints with one space between `try` and its operand. Parenthesize a `try` operand that is a binary expression (including `and`, `or`, comparisons, and arithmetic), a `??` expression, or a `?:` expression: `try (a + b)`, `try (a ?? b)`, `try (c ? x : y)`. No parentheses are added around a postfix, primary, or unary operand: `try f()`, `try r`, `try -x`, `try not x`, `try try f()`. Parenthesize a `try` expression when it is the base of postfix access or a call: `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, or `?.[i]`, for example `(try f()).x`, `(try f())(1)`, `(try f())[0]`, and `(try f())?.x`. These parentheses preserve the parse and are removed only where precedence makes them redundant. Result types, literals, and aliases use the existing generic type-argument and alias formatting rules; patterns omit type arguments. All other spacing, indentation, and blank-line rules stay unchanged; formatting twice is identical.
- **Keyword list:** add `try` after `fail` in the Lexical keyword list. `try` is v1-only: the v0 lexer and parser keep it as an identifier, and no v0 rule changes. `Result` is a built-in type name, not a keyword; `Ok` and `Err` are not keywords.
- **Reference change:** the v1 reference replacement is the full draft at the end of this plan ("Reference draft (full v1 reference with G5)"). It adds `try` to the keyword list; adds `Result<T, E> = Ok(T) | Err(E)` to the Built in line; adds `try` to the unary precedence list; adds the `try expr` rule sentence after the Bool-conditions sentence; and updates the Formatter rule for `try` spacing and parentheses. The Modules reserved line already reserves built-in type names, so `Result` is covered there without new words.
- **Reference and budget measurement:** the draft, measured including the final newline, is **10,023 characters, 1,536 words, and 2,948 estimated tokens** by `ceil(chars / 3.4)`. The kept G4 reference measures 9,682 characters, 1,482 words, and 2,848 estimated tokens. Delta: **+341 characters, +54 words, +100 estimated tokens**. Current v1 reference size and gate headroom are in [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md).
- **Token gate change (v1 only):** raise the v1 reference budget from 2,850 to **2,950 estimated tokens** (maximum 10,030 characters) and raise the v1 word limit from 1,500 to **1,550 words**. The draft fits with 7 characters, 14 words, and 2 estimated tokens to spare. Reason: the set needs 341 more characters for `Result` and `try` rules; the old budget would require cutting 333 characters (about 98 estimated tokens) and 36 words from the draft, which would drop or blur rules. The cap is v1-only; the v0 gate stays at 2,000 estimated tokens and its word limit stays. Phase 1 changes `V1_TOKEN_BUDGET = 2950` and adds `V1_WORD_LIMIT = 1550` in [kriv/spec/v1/spec_sources.mjs](../../../kriv/spec/v1/spec_sources.mjs), updates the v1 reference budget and word-limit checks and labels in [kriv/spec/v1/verify.mjs](../../../kriv/spec/v1/verify.mjs), updates the ledger display and v1 README budget sentence, and updates the current v1 README text; v0 files do not change. Phase 1 also re-measures `cl100k_base` and `o200k_base` into `kriv/spec/v1/reference-tokens.json`. If set 5 is rejected, Phase 2 reverts the budget and word limit to 2,850 and 1,500.
- **Error catalog:** [kriv/spec/v1/errors.md](../../../kriv/spec/v1/errors.md) gets three new compile `no-fix` rows after `KRV-E362` (no number reuse; `KRV-E343`-`KRV-E348` stay absent). No new runtime row is added:
  - `KRV-E363`: message `try needs a Result, found {found}`; found: the operand type; needed: `Result<T, E>`; place: the operand; state `no-fix`; reason: `try` propagates only a built-in `Result<T, E>` value; aliases expand, and nullable, `Json`, and user unions are not accepted. No fix class, no repair fixture.
  - `KRV-E364`: message `try needs a function returning Result, found {found}`; found: `no result` for a resultless function or lambda (including `main` and `test` blocks) or the declared result type; needed: `a function returning Result`; place: the `try` token; state `no-fix`; reason: an early error returns from the nearest enclosing function or lambda, whose declared result must be `Result<U, F>`. No fix class, no repair fixture.
  - `KRV-E365`: message `try error type {found} does not fit function error type {needed}`; found: the operand error type `E`; needed: the boundary's declared error type `F`; place: the `try` token; state `no-fix`; reason: the early `Err` value must fit the enclosing result's error type; no implicit conversion is added. No fix class, no repair fixture.
  - Row updates (templates and states unchanged unless named):
    - `KRV-E107`: reason notes `Result` is a reserved built-in type name; declaring a type or type parameter named `Result` is rejected. `Ok` and `Err` are not reserved names.
    - `KRV-E112`: rule notes `Result` expects exactly two type arguments; bare `Result`, `Result<Int>`, `Result<Int, String, Bool>`, and bare construction `Result.Ok(...)` report `KRV-E112` with message `Result takes 2 type argument(s)`, found = the whole written type form (or the `Result` type-name base), needed = `Result<T, E>`, place = that written form (or base).
    - `KRV-E360`: rule notes the 64-instance cap applies to built-in `Result` monomorphizations with declaration name `Result`; aliases expand before counting. For built-in `Result` only, the single report is at the written type form or literal type-name base that first requests the 65th distinct concrete instance (or the enclosing written form at the use site for an alias or generic substitution), with found = that written form and needed = `at most 64 distinct instantiations`; the rejected instance is `Type::Error`, and existing user generic type and function reporting stays unchanged.
    - `KRV-E303`: rule notes `try` is not a normal return path; a result function still needs explicit return paths, while a `try` statement does not satisfy them.
    - `KRV-E313`: rule notes built-in `Result` is a tagged union; an exhaustive match needs the `Ok` and `Err` variants, and aliases expand to the same variants.
  - No new fix class, no repair fixture, no runtime row, and no retired code reuse. `gen_tables_v1.mjs` writes the generated v1 files; `kriv/spec/v1/verify.mjs` passes.
- **Generated files and sync:** `gen_tables_v1.mjs` writes `catalog_v1.rs`, `kriv/spec/v1/no-fix.md`, and `kriv/spec/v1/counts.md`; `stdlib_v1.rs` stays unchanged because stdlib is unchanged. `bench/reference/kriv-v1.md` is synced to the v1 reference plus the v1 stdlib. v0 generated files (`catalog.rs`, `stdlib.rs`, v0 no-fix list, and counts ledger) do not change.
- **Scope limits inside the delta:** no postfix `?` propagation operator; no syntax sugar beyond prefix `try expr`; no catching `fail` or runtime failures; no automatic error conversion, no `From`-like rule, no `map_err` implicit behavior; no `try` on nullable, `Json`, user unions, or bare type parameters; no user-declared `Result`; no `Result` methods (`unwrap`, `map`, and so on) or stdlib helpers; no prelude or error interface; no `throws`/exceptions; no multi-error union type; no error stack traces; no new runtime tag or runtime failure code; no formatting changes outside the `try` and generic Result rules; no v0 edits; no task, note, or held-out edits.

## Stdlib

Stdlib is unchanged. [kriv/spec/v1/stdlib.md](../../../kriv/spec/v1/stdlib.md) gets **0 new signature lines and 0 updated lines**: it stays at 78 signature lines and 11,216 characters. No capability, fake, or `stdlib_v1.rs` change is needed; the example defines its own generic `map_ok` helper to show that user code can build on `Result` without a standard library addition. The v1 stdlib check in [kriv/spec/v1/verify.mjs](../../../kriv/spec/v1/verify.mjs) keeps its current G1-G4 expectations.

## Tests

New tests live in `kriv/compiler/tests/v1_results.rs` (new file). Update `kriv/compiler/tests/v1.rs`: its baseline test must assert the G1 plus G2 plus G3 plus G4 plus G5 v1 state (v1 reference has `Result<T, E>` and `try`; the v1 keyword list has 27 entries including `try`; the v1 catalog has `KRV-E363`, `KRV-E364`, and `KRV-E365`; the v1 stdlib still has 78 signature lines; the v1 budget is 2,950 estimated tokens and 1,550 words); the reference budget and word limit are checked by `kriv/spec/v1/verify.mjs` and the generated v1 counts ledger. Tests assert exact error sets (code, state, found, needed, message, no-fix reason, and fix patch where present), runtime evaluation order, formatter output and idempotence, and v1 task validation. The planned list is 38 focused tests:

- **Result type, construction, patterns, and generics (9 tests):** basic `Result<Int, String>` values and structural equality (both `Ok` and `Err`, different variants not equal); `Result.Ok(v)`/`Result.Err(e)` patterns infer type arguments from the scrutinee, including wildcard, nested, and struct-variant payload patterns; exhaustive match with both variants and exact `KRV-E313` when either arm is missing; `type IntResult = Result<Int, String>` alias construction and alias patterns expand; generic functions returning `Result<T, String>` and constructing `Result<T, String>.Ok`/`Err` across multiple monomorphizations; Result in structs, interfaces, lists, maps, nullable types, function types, and other unions, with function-containing payload equality as `KRV-E354`; reserved name `KRV-E107` for a type or type parameter named `Result` while another union may still declare `Ok`/`Err` variants; wrong arity `KRV-E112` for bare `Result`, `Result<Int>`, and `Result<Int, String, Bool>`, plus bare `Result.Ok(1)` with exact found/needed/place; the 64-instance `KRV-E360` cap with declaration name `Result`, including alias-expanded instances at the boundary and over the cap, with the single report at the first over-cap use and its exact found/needed/place.
- **Propagation typing and errors (9 tests):** `try` yields `Ok` payload type `T` in bindings, arguments, conditions, and nested expressions; non-Result operands (`Int`, `String`, `Null`, `Json`, custom `Ok`/`Err` union, `Result<T, E> | Null`, bare type parameter) report exact `KRV-E363` found/needed/place/reason while a Result alias operand is accepted; error type mismatch reports exact `KRV-E365` found/needed/place/reason; no enclosing Result boundary reports exact `KRV-E364` with found `no result` or the declared result type in a non-Result function, a no-result function, `main`, a `test`, and a lambda with no or non-Result declared result; a lambda with declared `-> Result<...>` is its own boundary and mismatches against the lambda's error type, not an outer function's; error-type fit uses normal `fits` rules, including alias expansion, `String` fitting `String | Null`, and nullable not fitting non-nullable; `try` does not satisfy `KRV-E303` return paths in result functions, while an explicit return after `try` compiles; checking order and no cascades (`KRV-E363` before `KRV-E364` before `KRV-E365`, one error per bad `try`); generic `try` inside functions over `Result<T, E>` and generic boundaries checks symbolic fits and reports `KRV-E363` for a bare type parameter operand.
- **Runtime, early exit, control flow, and `needs` (9 tests):** `try` evaluates its operand exactly once on both `Ok` and `Err` paths; `Err` returns early from the nearest Result function with the error payload preserved and later statements skipped; `Err` skips remaining binary operands, call arguments, and nested calls; `Err` exits through `for`/`while` loops, `if` branches, and `match` arms (no later iterations or branches) while `break`/`continue` behavior stays unchanged; a Result-returning lambda returns `Err` from the lambda and the outer function continues; nested `try try f()` unwraps nested Results and inner early return exits the boundary once; `needs` are collected statically from `try` operands and code after an early return, `try` adds no capability, and pure functions with `try` stay pure; `fail` and runtime failures inside a `try` operand still fail with exact `KRV-R001`/runtime messages and are not converted to `Err`; Result values composed with `match` and a user generic `map_ok` keep Ok/Err payloads, equality, and non-propagation as values.
- **Formatter, parser, and idempotence (5 tests):** `try` prints with one space and parenthesizes binary, `??`, and `?:` operands while leaving postfix/primary/unary operands unparenthesized; `try` as a postfix base prints parentheses for `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, and `?.[i]`; generic Result types, literals, aliases, and patterns format under existing generic rules and format twice identically; parser precedence covers `try f() + g()`, `try (a + b)`, `try try f()`, `try -x`, `try not x`, `try f().x`, and `(try f()).x`, with v1 treating `try` as a keyword; v0 keeps `try` as an identifier and has no built-in `Result` or `try` propagation (v0 gating unchanged).
- **Catalog, baseline, example, and validation (6 tests):** exact new rows `KRV-E363`, `KRV-E364`, and `KRV-E365` (message, found, needed, place, state, reason, no fix patch or fixture); updated rows `KRV-E107`, `KRV-E112`, `KRV-E360`, `KRV-E303`, and `KRV-E313` keep templates and states and update rules; generated v1 tables match, `node kriv/spec/v1/verify.mjs` passes with the 2,950-token and 1,550-word gates, `node kriv/spec/verify.mjs` still passes, stdlib stays 78 lines, and no v0 spec/catalog/fixture/v0 test changes; the updated `v1.rs` baseline asserts the G1-G5 v1 state; the `v1-results` example tests below pass twice in normal and reverse order and are formatter-canonical and idempotent; task validation and route checks pass (`validate-dev-kriv-v1`, dev Kriv v0 validation, held-out Kriv v1 validation, held-out v2 Kriv v1 validation, and the full check set; held-out v2 is validated only as part of the checks and is not benchmark-run).

Checks for the implemented set: `node check.mjs v1-feature` (whitespace, Rust tests, release build, v0 spec, v1 spec, dev validation in Kriv v1 mode), then full `node check.mjs` before the dev measurement. `node kriv/compiler/tools/gen_tables_v1.mjs` must leave the generated v1 files matching the v1 sources; `node kriv/spec/verify.mjs` must still pass unchanged; no v0 spec, catalog, fixture, v0 test, task, note, or report file may change.

## Example program

Location (added in Phase 1): `kriv/examples/v1-results/config.kriv` and `kriv/examples/v1-results/app.kriv`. It is a small configuration parser that uses the set together: `Result<T, E>` and aliases, `Result.Ok`/`Result.Err` construction and patterns, `try` propagation across `parse_required`, `parse_port`, and `load_config`, typed `ParseError` payloads, a user generic `map_ok` helper, and error text formatting. The three tests pass with `kriv-v1 test` (twice, in normal and reverse order), and both files are formatter-canonical and idempotent. The example test works on temp copies so it never rewrites the repository example.

`config.kriv`:

```kriv
type ParseError = Missing { key: String } | Invalid { key: String, detail: String }

type ParseResult = Result<Int, ParseError>

type Config = { host: String, port: Int, retries: Int }

type ConfigResult = Result<Config, ParseError>

fn parse_required(cfg: Map<String>, key: String) -> ParseResult {
  let raw = cfg.get(key)
  if raw == null {
    return ParseResult.Err(ParseError.Missing { key: key })
  }
  let n = str.parse_int(raw)
  if n == null {
    return ParseResult.Err(ParseError.Invalid { key: key, detail: "not an integer" })
  }
  return ParseResult.Ok(n)
}

fn parse_port(cfg: Map<String>, key: String) -> ParseResult {
  let n = try parse_required(cfg, key)
  if n < 1 or n > 65535 {
    return ParseResult.Err(ParseError.Invalid { key: key, detail: "out of range" })
  }
  return ParseResult.Ok(n)
}

fn load_config(cfg: Map<String>) -> ConfigResult {
  let raw_host = cfg.get("host")
  if raw_host == null {
    return ConfigResult.Err(ParseError.Missing { key: "host" })
  }
  let host = raw_host.trim()
  if host.len == 0 {
    return ConfigResult.Err(ParseError.Missing { key: "host" })
  }
  let port = try parse_port(cfg, "port")
  let retries = try parse_port(cfg, "retries")
  return ConfigResult.Ok(Config { host: host, port: port, retries: retries })
}

fn map_ok<T, U, E>(r: Result<T, E>, f: fn(T) -> U) -> Result<U, E> {
  let out: Result<U, E> = match r {
    Result.Ok(v) => Result<U, E>.Ok(f(v)),
    Result.Err(e) => Result<U, E>.Err(e),
  }
  return out
}

fn inc(n: Int) -> Int {
  return n + 1
}

fn error_text(e: ParseError) -> String {
  let text: String = match e {
    ParseError.Missing { key } => "missing " + key,
    ParseError.Invalid { key, detail } => "invalid " + key + ": " + detail,
  }
  return text
}
```

`app.kriv`:

```kriv
import { ConfigResult, ParseError, ParseResult, error_text, inc, load_config, map_ok, parse_port, parse_required } from "./config.kriv"

fn main() {
  let cfg: Map<String> = { "host": " localhost ", "port": "8080", "retries": "3" }
  let _ = load_config(cfg)
}

test "result values and propagation" {
  let cfg: Map<String> = { "host": " localhost ", "port": "8080", "retries": "3" }
  let loaded = load_config(cfg)
  let host = ""
  let port = 0
  let retries = 0
  match loaded {
    Result.Ok(value) => {
      host = value.host
      port = value.port
      retries = value.retries
    },
    Result.Err(e) => {
      fail error_text(e)
    },
  }
  expect host == "localhost"
  expect port == 8080
  expect retries == 3
  let parsed_port = parse_port(cfg, "port")
  expect parsed_port == ParseResult.Ok(8080)
  expect map_ok(ParseResult.Ok(4), inc) == ParseResult.Ok(5)
}

test "result errors are values" {
  let cfg: Map<String> = { "host": "localhost", "retries": "3" }
  let loaded = load_config(cfg)
  let message = ""
  match loaded {
    Result.Ok(_) => {
      fail "expected an error"
    },
    Result.Err(e) => {
      message = error_text(e)
    },
  }
  expect message == "missing port"
  let bad_port: Map<String> = { "host": "localhost", "port": "70000", "retries": "3" }
  expect load_config(bad_port) == ConfigResult.Err(ParseError.Invalid { key: "port", detail: "out of range" })
  let mapped = map_ok(ParseResult.Err(ParseError.Missing { key: "x" }), inc)
  expect mapped == ParseResult.Err(ParseError.Missing { key: "x" })
}

test "propagation stops at the first error" {
  let cfg: Map<String> = { "host": "localhost", "port": "not-a-number" }
  expect load_config(cfg) == ConfigResult.Err(ParseError.Invalid { key: "port", detail: "not an integer" })
  let partial: Map<String> = { "host": "localhost" }
  expect parse_required(partial, "retries") == ParseResult.Err(ParseError.Missing { key: "retries" })
}
```

## Cost checks (growth gate)

1. **Exact spec delta:** written above; Phase 1 follows it without rule changes. The reference replacement is the full draft below.
2. **Tests pass (done 2027-01-02):** 38 focused tests in `kriv/compiler/tests/v1_results.rs` plus the updated `kriv/compiler/tests/v1.rs` baseline test pass (266 workspace Rust tests pass in total); the example test passes. `node check.mjs v1-feature` passes all 6 checks, including `validate-dev-kriv-v1`; dev Kriv v0 validation passes, held-out Kriv v1 validation passes, held-out v2 Kriv v1 validation passes, and the full 16-check `node check.mjs` set passes. Held-out v2 task inputs stay frozen and it is not benchmark-run. Phase 1 records the actual results here and in the progress log.
3. **Example program (done 2027-01-02):** `kriv/examples/v1-results/config.kriv` and `app.kriv` pass all three tests with `kriv-v1 test` (twice, normal and reverse order), both files format canonically, and formatting twice changes nothing; the example test in `v1_results.rs` keeps it covered by the route check. The draft example compiled and passed exactly as written; no line needed a change for kept G1-G4 rules.
4. **Cost fits:**
   - **Reference tokens (measured in Phase 0):** the set's reference text measures 10,023 characters, 1,536 words, and 2,948 estimated tokens by `ceil(chars / 3.4)`; the kept G4 reference measures 9,682 characters, 1,482 words, and 2,848 estimated tokens. The set adds 341 characters, 54 words, and 100 estimated tokens. The planned v1-only budget is 2,950 estimated tokens (maximum 10,030 characters) with the 1,550-word limit, so the draft fits with 7 characters, 14 words, and 2 estimated tokens to spare. Current v1 reference size and gate headroom are in [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md). Check: `node kriv/spec/v1/verify.mjs` token and word gates; Phase 1 re-measures `cl100k_base` and `o200k_base` into `kriv/spec/v1/reference-tokens.json` and regenerates the v1 counts. The budget rationale and the v1-only constant changes are in section 3; a rejected set reverts the budget to 2,850 and the word limit to 1,500.
   - **Stdlib cost:** 0 new signature lines and 0 updated lines; stays 11,216 characters and 78 signature lines. No capability or fake changes; `stdlib_v1.rs` is unchanged.
   - **Compiler code (named, estimated size):** about 2,100-3,100 hand-written lines added or changed, including 38 focused tests and the example, generated files excluded. Core compiler work is about 350-550 lines; the estimate allows roughly 1,500-2,200 test lines (the kept v1 test files average about 38-61 lines per focused test: G4 2,237 test lines for 58 tests, G3 2,572 for 48, G2 2,818 for 46), about 150-200 example lines, and about 100-150 spec and verifier lines. Files: `kriv/compiler/src/lexer.rs` (`try` keyword in v1, identifier in v0); `kriv/compiler/src/ast.rs` (try expression; Result typing reuses generic named types); `kriv/compiler/src/parser.rs` (prefix `try` at unary precedence, v1 keyword gate); `kriv/compiler/src/checker/model.rs`, `mod.rs`, `context.rs`, `decls.rs`, `types.rs`, `exprs.rs`, `cond.rs`, `stmts.rs`, and `needs.rs` (built-in `Result` type and reserved name, arity and 64-instance cap, alias expansion and patterns, `try` operand and boundary checks, error-type fit, `KRV-E363`-`KRV-E365`, return-path rule, static needs); `kriv/compiler/src/formatter.rs` (`try` spacing and parentheses, Result generic formatting); `kriv/compiler/src/codegen.rs` (`Result` uses the existing union representation; `try` checks the variant and branches to an early `Err` return); the runtime is unchanged. Spec and sync files: `kriv/spec/v1/spec_sources.mjs` (budget 2,950 and word limit 1,550), `verify.mjs`, `README.md`, `reference.md`, `errors.md`, `reference-tokens.json`, generated `counts.md`, `no-fix.md`, `catalog_v1.rs`, and `bench/reference/kriv-v1.md`; tests and example: `kriv/compiler/tests/v1_results.rs`, `kriv/compiler/tests/v1.rs`, `kriv/examples/v1-results/config.kriv`, and `app.kriv`. Phase 1 measures the actual hand-written line count.
   - **New error rows:** three compile `no-fix` rows `KRV-E363`, `KRV-E364`, and `KRV-E365`; row rule updates `KRV-E107`, `KRV-E112`, `KRV-E360`, `KRV-E303`, and `KRV-E313` (templates and states unchanged). No new runtime row, no new fix class, no repair fixture, and no retired code reuse. `gen_tables_v1.mjs` writes the generated v1 files; `kriv/spec/v1/verify.mjs` passes.
5. **Design review:** before the dev measurement, a reviewer reads the delta, implementation, tests, example, and cost numbers and confirms the set keeps the Kriv strengths (explicit Bool conditions, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, structured errors, one formatter) and adds no form without a job. The review also confirms the v1-only budget change to 2,950 estimated tokens and 1,550 words, the prefix `try` choice over postfix `?`, the built-in `Result` type with unreserved `Ok`/`Err`, and the no-catching rule (or sends the draft back to trim wording without dropping rules). Record the confirmation in this plan and the progress log; fix any gap before the run.
6. **No clear regression (dev measurement):**
   - **Run plan:** fixed setting only: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, `fix` patches offered; same 25 dev tasks, no task or note edits; Kriv v1 mode (`--kriv-v1`, `bench/reference/kriv-v1.md`, the `kriv-v1` binary) with kept G1 plus kept G2 plus kept G3 plus kept G4 plus the full G5 set active. Three repeat runs, like the G1-G4 baselines: reports `g5-results-repeat1-kriv-hy4-flash-nothinking` through `g5-results-repeat3-kriv-hy4-flash-nothinking`; work dirs `bench/runs/<report-name>`; run IDs `kriv-dev-g5-results-repeat<N>-hy4-flash-nothinking`; results folder `bench/results/g5/` (add it to [bench/results/README.md](../../../bench/results/README.md#folder-layout) when the reports land). Raw runs stay in `bench/runs/`; full reports go to the `bench-runs` release through `run`. Task notes stay as written: existing notes may still say Kriv has no result type or early-exit operator; record these caveats with the reports. Held-out v2 task inputs are not edited and stay locked.
   - **Baseline:** the kept G4 Phase 2 three dev repeats in [dev-results.md](../../progress/dev-results.md#g4-numbers-and-text-phase-2-2027-01-01): mean final pass 81.3% (20.33/25; repeat finals 84.0%, 80.0%, and 80.0%, range 80.0-84.0%), mean one-try 66.7%, mean first draft 45.3%, mean fix rounds 1.27, fix success 40.0%. The stable-pass set stays the 21 dev tasks used by the G1-G4 baselines (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`); a stable-pass failure is a failure on one of these tasks in any G5 repeat, even if the task also failed in the G4 repeats.
   - **Pass bar:** mean final pass over the three runs is at or above the low end of the G4 baseline range, 80.0% (20/25): in the baseline range or better. Every stable-pass task on the 21-task set that fails in any run has a found cause and a fix recorded before the keep decision, even if it also failed in the G4 repeats. Audit every new failure and recovered task from the report JSON. A flat one-try rate does not block a keep.
   - **Clear regression and revert:** mean final pass below 80.0%, or any stable-pass failure on the 21-task set without a found cause and a fix. Fix the cause and rerun with new report names, or revert the whole set. The set is all forms, `Result`, `try`, and the v1-only budget and word-limit changes: on a reject, revert every G5 delta from the v1 files (the built-in `Result` type, `try` keyword and operator, the reference, catalog rows `KRV-E363`-`KRV-E365` and row updates, the budget constant and label back to 2,850 and the word limit back to 1,500, tests, and example), regenerate the v1 generated files, sync `bench/reference/kriv-v1.md`, rebuild, run the full checks, record the reports and reason, and set the set's status in [language-target.md](../../progress/language-target.md#target-features-in-order). Do not keep a clear regression, do not split the set, and do not retry a rejected set without a new plan.
   - **Held-out v2:** task inputs stay locked and it is not benchmark-run by this plan; validation runs only through the full check set. Do not tune to it or to dev task names.

## Phases

- **Phase 0 — scope, spec delta, tests, example, and cost (done 2027-01-02):** this document. Docs-only; no code, spec, test, example, or run changes. Set 5 moves to `in plan` in [language-target.md](../../progress/language-target.md#target-features-in-order) with the measured draft cost.
- **Phase 1 — implement the set in v1 files (done 2027-01-02):** update the v1 verifier, budget constant, word limit, and ledger display; write the v1 reference, catalog rows, and row rule updates; regenerate the v1 tables and sync the benchmark reference; implement the lexer, AST, parser, checker, formatter, and codegen changes (runtime unchanged); add `kriv/compiler/tests/v1_results.rs` (38 tests) and update `kriv/compiler/tests/v1.rs`; confirm the kept v1 examples, tests, and dev task files compile under v1 without task edits (Phase 0 checked that no Kriv task or example uses `Result` or `try`); add the two example files and link the example from root [README.md](../../../README.md); update [kriv/spec/v1/README.md](../../../kriv/spec/v1/README.md), [docs/progress/README.md](../../progress/README.md), [docs/progress/context.md](../../progress/context.md) (file map: add `v1_results.rs` and `v1-results`), [docs/progress/patch-plan.md](../../progress/patch-plan.md), and the progress records. Measure the Phase 1 reference (characters, words, estimated tokens, `cl100k_base`, `o200k_base`), hand-written lines, example results, and checks in this plan. Phase 1 results (2027-01-02): reference 10,023 characters, 1,536 words, 2,948 estimated tokens, measured `cl100k_base` 2,932 and `o200k_base` 2,942; stdlib unchanged at 78 signature lines and 11,216 characters; generated `catalog_v1.rs`, `no-fix.md`, `counts.md` regenerated and `bench/reference/kriv-v1.md` synced; example added exactly as drafted with no line change (3 tests pass twice normal and reverse, both files formatter-canonical and idempotent); 38 focused tests added in `v1_results.rs` and `v1.rs` updated; hand-written lines measured before final record edits: 3,085 lines added/changed (295 core compiler, 56 spec/verifier, 2,561 new `v1_results.rs`, 41 `v1.rs`, 117 example, 15 docs; generated files excluded), inside the plan's 2,100-3,100 estimate. Post-audit fix: E360 under generic substitution now reports at the use site (generic function return substitution reports at the call; generic type substitution at the written generic form), with cap-test coverage for both. Checks: `node check.mjs v1-feature` passed all 7 checks (whitespace, Rust workspace tests, release build, v0 spec 29/29, v1 spec 29/29, dev Kriv v1 validation 25/25); full `node check.mjs` passed all 16 checks, including dev Kriv 25/25, held-out Kriv v1 25/25, and held-out v2 Kriv v1 12/12 (held-out v2 task inputs stayed frozen and were not benchmark-run). All edits stay in v1 files; v0 stays frozen; no task, note, or run file changed.
- **Phase 2 — design review, dev measurement, and decision (after Phase 1):** run the design review, then the three pre-registered repeats at the fixed setting; record the runs in [dev-results.md](../../progress/dev-results.md), the reports in `bench/results/g5/`, and the folder and report rows in [bench/results/README.md](../../../bench/results/README.md); apply the growth gate and no-regression bar. On a keep, set the set to `kept` in [language-target.md](../../progress/language-target.md#target-features-in-order); refresh the current dev baseline when the kept score differs from the G4 baseline by recording the kept G5 three repeats as the new current dev baseline in [dev-results.md](../../progress/dev-results.md) and [bench/results/README.md](../../../bench/results/README.md) and updating the baseline pointers, or keep the G4 baseline and say so when the score is unchanged; update the records and archive this plan. On a reject, revert the whole set including the v1-only budget and word-limit changes, record the reason, set the set to `rejected`, and archive this plan with the reports.
- **Archive history:** the kept G4 plan is archived at [2027-01-01-g4-numbers-and-text.md](2027-01-01-g4-numbers-and-text.md), the kept G3 plan is archived at [2027-01-01-g3-generics-interfaces-and-aliases.md](2027-01-01-g3-generics-interfaces-and-aliases.md), the kept G2 plan is archived at [2027-01-01-g2-functions-and-closures.md](2027-01-01-g2-functions-and-closures.md), the kept G1 plan is archived at [2027-01-01-g1-core-syntax-set.md](2027-01-01-g1-core-syntax-set.md), and the completed v1 plan is archived at [2027-01-01-v1-syntax-familiarity.md](2027-01-01-v1-syntax-familiarity.md).

## Stage goal and gates

This section owns the active stage's bars. For this growth plan: accept set 5 only when the growth gate in [language-target.md](../../progress/language-target.md#growth-gate) passes in full (exact spec delta, tests, example program, cost fits, design review, no clear regression as defined above), with the v1 reference gate set to the v1 budget and word limit named in section 3. The standing performance keep rule and its bars stay as recorded in the archived v1 plan ([Stage goal and gates](2027-01-01-v1-syntax-familiarity.md#stage-goal-and-gates)); this plan schedules no performance experiments. The growth gate and the numeric run bar for this set are above; a flat one-try rate does not block a growth keep.

## Scope limits

- v0 stays frozen: do not edit v0 spec, reference, catalog, fixtures, v0 tests, task files, `bench/reference/kriv.md`, or kept reports.
- The set lands only in the v1 files named in [v1-scope.md](../../progress/v1-scope.md#v1-file-layout-locked), plus the new v1 example and test file; no new version scaffold is added. The v1 files hold the kept G1, G2, G3, and G4 sets plus the G5 set after Phase 1; v0 stays frozen.
- Do not split the set, add forms outside the delta, add alias layers, or add diagnostics/docs as a substitute. Do not reopen kept set 1, set 2, set 3, or set 4, or retry rejected M6 work or rejected v0 fixes.
- Do not edit dev tasks, task notes, or locked held-out v2 task inputs. Held-out v2 is not benchmark-run by this plan. Phase 0 checked that no Kriv task or example uses `Result` or `try` as an identifier; existing task unions with `Ok`/`Err` variants stay valid because `Ok` and `Err` are not reserved. If Phase 1 validation finds a task compatibility issue, stop and record a narrow validation-only exception in this plan before editing.
- Fixed setting only; keep secrets out of files and raw runs out of git; link current counts to the ledgers instead of copying them.

## Next work block

1. **Phase 2 design review and dev measurement next.** Phase 1 is complete (2027-01-02): the full G5 delta is implemented in the v1 files, the 38 focused tests and `v1-results` example pass, and the measured cost is recorded here. Run the design review, the three pre-registered dev repeats, and the growth-gate decision.
2. **Held-out v2 task inputs stay locked and it is not benchmark-run.** Do not tune to it; validation runs only through the full check set.

## Reference draft (full v1 reference with G5)

Phase 1 writes this text to `kriv/spec/v1/reference.md`. It measures 10,023 characters, 1,536 words, and 2,948 estimated tokens (including the final newline).

```markdown
# Kriv v1 reference

Kriv compiles to C and a native binary. Pure unless `needs`. Stdlib: `spec/stdlib.md`.

## Lexical

UTF-8, LF; comments `#` to line end. Names `[A-Za-z_][A-Za-z0-9_]*` (`_` wildcard). Keywords are reserved except `from`: field, parameter or local name (not top-level). Int literals decimal digits; Float literals: digits, optional `.` fraction, optional `e`/`E` exponent, at least one (`1.5`, `1e3`; no `1.`/`.5`); non-finite KRV-E362. Strings: double quotes, escapes `\" \\ \n \t \r`; single quotes not strings (KRV-E002). No semicolons (KRV-E006); one statement per line.

Keywords: `fn` `type` `interface` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in` `break` `continue` `return` `fail` `try` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`

## Types

`Int` (64-bit signed, wrapping; `/` truncates to zero, `%` keeps dividend sign; `/0`/`%0` fail), `Float` (finite IEEE binary64; no NaN/Infinity; `/0` KRV-R002; overflow KRV-R010), `Bool`, `String` (immutable Unicode scalars, scalar order), `Null` (`null`), `[T]` mutable list, `Map<V>` (String keys, insertion order), structs, tagged unions, `T | Null` (nullable; only union), function types `fn(T, ...) -> R` (omit `-> R` for no result; optional `needs { caps }`, pure if omitted; a value fits an expected function type when its needs are a subset; `(fn(T) -> R) | Null` and `fn(T) | Null` are nullable). Generic types (`type Box<T> = { value: T }`), `interface I<T> { f: T }`, and type arguments `Box<Int>` are nominal; bare `T` is a type parameter. Alias `type A = T` is transparent (printed expanded; cycles KRV-E357); a `type` RHS of form `T | Null` is an alias, any other `|` a union. Interface `I` is a field set usable only as a generic function type-parameter bound `T: I` (as a type KRV-E356); a struct fits `I` when all `I` fields fit. Duplicate/reserved type parameters: KRV-E108/KRV-E107; wrong arity: KRV-E112.

Built in: `Json = Null | Bool(Bool) | Int(Int) | Float(Float) | Str(String) | Arr([Json]) | Obj(Map<Json>)`, `Result<T, E> = Ok(T) | Err(E)`. Stdlib types: `HttpRequest`, `HttpResponse`, opaque `Tcp`. `Json.Null` is JSON null; `null` has type `Null`.

Exported top-level `type`/`interface`/`fn` may refer to each other in any order. Struct `type P = { x: Int, y: Int }`: `P { x: 1, y: 2 }`. Union `type Side = White | Black` or `type Res = Ok { value: Json } | Err(String)`: qualified variants `Side.White`, `Res.Ok { value: v }`, `Res.Err("bad")`. Generic literals take type arguments (`Box<Int> { value: 1 }`, `Maybe<Int>.Some(x)`); patterns omit them (`Maybe.Some(x)`), by the scrutinee. Aliases expand in types, literals, patterns. Generic types and functions memoize; max 64 per declaration (KRV-E360).

## Memory

Int/Float/Bool/Null/String are immutable. List/Map/struct/union and closures are ref-counted heap values; assignment/argument passing copy the handle; mutations are shared; closures capture by reference; each `let` execution and `for` iteration is a fresh binding; cycles allowed and not freed. Generic code monomorphizes; aliases/bounds have no runtime form. `==` and `!=` compare structurally (maps: same keys, any order; unions: same variant and payloads; never function-containing types, KRV-E354); on a cycle `==` fails (KRV-R009). `< <= > >=` take two Ints, two Floats, or two Strings; `==` needs matching types (or `T | Null` against `Null`); Float `==` is numeric and renders via `str.from_float`.

## Expressions

Precedence low→high: `?:` (right); `??` (right); `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` `not` `try`; postfix `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, `?.[i]`; primary. `+ - * /` take matching Ints or Floats (`+` joins Strings too); `%` is Int only; unary `-` takes Int or Float; no implicit conversion (`math.to_float`, `math.to_int`). `and`/`or` short-circuit. Conditions are Bool; no truthiness. `try expr`: `expr` is `Result<T, E>` and runs once; `Ok(v)` yields `v`; `Err(e)` returns `Err(e)` from the nearest function or lambda, whose result is `Result<U, F>` with `E` fitting `F`.

`a?.f`, `a?.[i]`, `a?.m(args)`: nullable `a` evaluated once; if `null`, skip index/args and rest of chain, yield `null`; else `U | Null`. `a ?? b`: `a` (`T | Null`/`Null`) once; if not `null` return `a`, else evaluate `b` (`T`/`T | Null`/`Null`, same `T`); type `T` if `b` is `T`, else `T | Null` for nullable `a`, else `b`'s type. `cond ? x : y`: Bool `cond`; one branch runs; one type (same, `T | Null` for a `Null`/`T | Null` branch, or expected); no conversion.

Literals: `42`, `1.5`, `"hi"`, `true`, `false`, `null`, `[1, 2]`, `{ "a": 1 }` (Map, string-literal keys), struct/variant forms above. Elements/arguments/map values use context type; `[]`/`{}` need an expected type; one element type per literal (KRV-E336).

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

Omit `-> R` for no result, `needs` when pure; named functions are top-level. `fn main()` is the build/run entry: no type parameters, parameters, or result. Generic functions `fn name<T: I, U>(p: T, ...) -> R` allow one interface bound per type parameter. Infer type arguments from arguments, or an expected function type for a value; unresolved KRV-E359, bound failure KRV-E358. Calls and values monomorphize; no explicit type arguments. Unbounded `T` is opaque: `==`/`!=` on types with a type parameter is KRV-E355, except `null` checks; operators, members, indexing, iteration, and calls on bare `T` keep existing errors. A bounded `T` reads bound fields (`x.f`), not assigns (KRV-E326).

Capabilities (closed order): `console`, `fs`, `http`, `net`, `random`, `time`. Lists exactly those used by calls/callees. Missing: KRV-E204, one patch adds it up the call chain to each root, across files. Unused: KRV-E205, removed. Out of order: KRV-E203, sorted. Duplicate: KRV-E202, deleted. Roots: `main`, `test` blocks (needs fakeable), functions with no caller.

## Modules

One file, one module. Imports first: `import { a, B } from "./util.kriv"`; path relative, `.kriv`, imported once; formatter sorts names; acyclic. Reserved: built-in type names, `min`, `max`, stdlib namespaces `console fs http json math net random str time fake`; `main` is the entry name.

## Tests

A test is a root: `test "name" { ... }` holds setup, `expect expr` (Bool; `actual == expected` failures report test name, line, expected, actual, first difference path (KRV-T001, no fix)), `expect_fail expr, "message"` (exact message). Setup (test blocks only): `fake.clock(ms)` (`time.sleep` advances it), `fake.seed(n)`, `fake.file`, `fake.http` routes, `fake.output`, `fake.requests`, `fake.sleeps`, `fake.random` script. Isolation: clock 0, seed 0, empty temp fs, no routes, empty console/call logs. `net` has no fake; a test needing `net` fails to compile (KRV-E401). `kriv test` runs the entry file's tests and imports, twice, in reverse order; results must match.

## Errors as data

Compile errors: `code`, `file`, `line`, `column`, `state` (`fix`/`no-fix`), `message` (one template per code), `found`, `needed`, plus one patch of exact edits for `fix` (same JSON field names). All independent errors appear in one run. Every `no-fix` has a reason; a guess is `no-fix`. Runtime `KRV-Rxxx`, tests `KRV-Txxx`; catalog `spec/errors.md`.

## Formatter

`kriv fmt`: 2-space indent; one statement per line; `{` ends line; `} else {`; `while cond {`; match arms one per line, trailing comma; bare statement arms become blocks; single spaces around binary operators, `??`, `?`/`:` in `?:`, after `try` and `,`/`:`; none in `?.`, `?.[i]`; parenthesize a `try` operand that is binary/`??`/`?:` and a `try` base under postfix access/call; parameter/argument/list/map/struct/needs lists never wrap; type declarations one line; no column alignment; one blank line between top-level items, none in blocks; LF, final newline; statement order kept. Anonymous function bodies format as blocks; function types print canonically, with parentheses around a nullable function with a result. Generic parameter/argument lists, interfaces, and aliases stay on one line; patterns omit type arguments. Float literals/patterns print canonically as `str.from_float`. Formatting twice is identical.
```
