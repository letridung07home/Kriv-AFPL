# Active plan: v1 — syntax familiarity and adaptation

Status: active plan, Phase 0 locked (2026-12-24). Phase 1 (`while`) is next. M6 is complete with no kept change and v0 is unchanged. No v1 code, spec, task, or benchmark change has started, and no v1 report exists. The [Stage goal and gates](#stage-goal-and-gates) section owns the current v1 gates and keep rule; Phase 0 below owns the locked scope, spec delta, reference draft, benchmark layout, and experiments.

M6 closed under its Phase 3 fallback. The M6 plan, including the Phase 3 decision and its evidence, is archived at [2026-12-24-m6-translation-errors.md](../archive/plans/2026-12-24-m6-translation-errors.md); earlier plans stay in the [archive index](../archive/plans/README.md). Do not retry the rejected M6 diagnostics, the TypeScript habits guide, the rejected v0 fixes, or error detail without a new plan. This plan is the new plan: it changes v1, not frozen v0.

## Why v1 — the M6 Phase 3 decision

The Phase 3 fallback applies: stop v0 micro-fixes and plan v1 around syntax familiarity and adaptation. The evidence:

- **The dev gates were not met.** The [Phase 0 baseline](dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) is Kriv one-try 61.3% (15.3/25), final pass 90.7% (22.7/25), first draft 37.3% (9.3/25), against TypeScript one-try 90.7% (22.7/25), final pass 97.3% (24.3/25), first draft 82.7% (20.7/25). The gates are dev mean one-try at least 76.0% (19/25) and mean final pass at least 96.0% (24/25). Phase 1 averaged one-try 64.0% and final pass 85.0% over four runs. [Phase 2](dev-results.md#m6-phase-2-typescript-habits-guide-2026-12-24) averaged one-try 66.0% (33/50) and final pass 86.0% (43/50) over two runs, with first draft 38.0% (19/50).
- **Both micro-fix approaches failed the keep rule.** The Phase 1 diagnostics (`KRV-E346`/`KRV-E347` arrow/`as`, `KRV-E348` statement `match` arms) and the Phase 2 guide were rejected and reverted. Phase 2 cut mean `KRV-E007` cost to 3.13 against 5.8 and removed `?` errors, but final pass fell and `KRV-T001` cost rose to 8.4 against 2.7. No change was kept, so M6 did not change compiler or spec behavior.
- **The gap starts at the first draft.** Across the nine Kriv dev reports (three Phase 0 repeats, four Phase 1 runs, two Phase 2 runs), 134 of 225 task-runs missed the first draft; 123 of those 134 misses were `compile-error-no-fix`. The top primary classes were `KRV-E344` (47), `KRV-E007` (45), `KRV-E332` (9), `KRV-E324` (7), `KRV-E001` (7), `KRV-T001` (5), `KRV-E319` (4), and `KRV-E348` (4); six other task-runs had other primary classes. In the Phase 0 repeats alone, 47 of 75 first drafts missed: `KRV-E344` (18), `KRV-E007` (17), `KRV-E324` (3), `KRV-E332` (3), `KRV-E001` (3), `KRV-E319` (2), and `KRV-T001` (1).
- **Familiar forms are the main first-draft blockers.** `KRV-E344` (`while`) appears in 57 of 225 task-runs across the nine reports, and `while` was in 7–8 of the 25 dev tasks in each Phase 0 repeat. Before Phase 2, the seven reports had 76 `?` errors (`KRV-E001`), 61 `from` name errors (`KRV-E007`), and 106 errors from statement `match` arm keywords (`return`, `fail`, `if`). Statement `match` arms hit 10 task-runs in Phase 1; `expected newline, found =>` and `expected newline, found as` messages (116 and 46 in the seven reports) overstate those forms: the Phase 1 `KRV-E346` diagnostic found only leftover match-arm cascades, and `KRV-E347` cleared after one edit in its three task hits.
- **Nullable and type-rule adaptation also costs rounds.** Phase 0 mean costs are `KRV-E324` nullable checks 4.3, `KRV-E303` missing returns 4.2, `KRV-E319` nullable compares 2.8, and `KRV-E313` match coverage 2.4. Across the nine reports these classes appear in 27, 60, 22, and 47 task-runs. `KRV-E332` (`sort` not available on `[[Int]]`) is the primary first-draft error in 9 task-runs, all in one task. The reference is at the token gate, and Phase 2 showed that more prose does not close the gap (see [counts.md](../../kriv/spec/counts.md)).

**Decision:** v1 changes the language forms agents write first and the rules they must adapt to, then measures each change with the keep rule. It does not add v0 micro-fixes, docs, or diagnostics to compensate for unfamiliar syntax.

## Stage goal and gates

This section owns the current v1 gates and keep rule. The [archived M6 plan](../archive/plans/2026-12-24-m6-translation-errors.md#stage-goal-and-gates) keeps the historical M6 copy.

Goal: raise the first-draft and one-try rates by accepting the familiar TypeScript forms that cause top first-draft errors and by adapting Kriv rules where the data shows an avoidable cost. Keep the Kriv strengths: explicit Bool conditions and no truthiness, explicit `T | Null`, exhaustive `match`, `needs` effects, deterministic tests, structured errors, and one formatter. v1 accepts the forms below as language features; it does not weaken type or effect rules.

Final gates (the M6 gates, kept so v1 is measured against the same bar):

- **Dev:** three repeat runs at the fixed setting with mean one-try at least 76.0% (19/25) against the 61.3% v0 baseline (range 60.0–64.0%); mean final pass at least 96.0% (24/25) against the 90.7% v0 baseline (range 88.0–92.0%); no gate run below 92.0% (23/25); no stable-pass task failure. Stable-pass tasks are the 21 dev tasks that passed all three Phase 0 repeats (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`).
- **Held-out v2 (12 tasks):** v1 one-try at least 11/12 and final pass at least 11/12, matching the TypeScript ceiling check. Run once per language after the dev gates pass. Held-out v2 stays locked; its task notes include v0-only wording (for example `unified-diff-apply` says Kriv has no `while` loops), so record that caveat and do not edit the suite.
- **Keep rule for each v1 feature (carried from M6, 2026-12-24; see the [archived M6 bars](../archive/plans/2026-12-24-m6-translation-errors.md#stage-goal-and-gates)):** test one feature at a time and pre-register its target class, minimum one-try lift L in tasks per run (integer at least 1; do not change it after a run), and run plan: **sequential** (run 1 and run 2, with a third tie-breaker run if they split) or **three-run pooled** from the start. For a lift L, the single-run one-try bar is rounded up from the baseline single-run mean plus L (17/25 for L = 1 on the 15.33/25 v0 baseline). A single run passes only with its target-class cost below the baseline mean, one-try at least that bar, final pass at least 23/25 (92.0%), and no stable-pass task failure. Sequential plans keep if both runs pass, reject if neither passes, and use the third run only on a split. Pooled three-run bars (75 task-runs) are: mean target-class cost below the baseline mean; pooled one-try at least the baseline pooled count plus 3L (49/75 for L = 1 on the 46/75 v0 baseline); pooled final pass not below the baseline pooled count (68/75 = 90.7%); and no stable-pass task fails in two or more runs. Do not add, drop, or swap runs after seeing results. The first feature uses the v0 Phase 0 repeat baseline; after each kept feature, record a new three-repeat v1 baseline with new report names and use it for the next feature, recomputing the bars by the same rule before run 1. The stable-pass set stays these 21 v0 tasks for every v1 experiment; do not redefine it from a new baseline. Reject and revert any feature that fails the keep rule; do not retry it without a new plan. Phase 0 locks L = 1 and a sequential run plan for all four experiments in [Locked experiments](#locked-experiments).
- **Run protocol:** fixed setting only: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, `fix` patches offered. Each run gets a new report name, work directory, and run ID. Use new folders under `bench/results/v1/` for v1 reports; raw runs stay in `bench/runs/`. Do not run held-out v2 to choose or tune a feature.

## Phase 0 — Scope and lock the v1 plan (locked 2026-12-24)

Status: complete, docs-only (2026-12-24). Phase 0 changed planning docs only: it did not create v1 compiler, spec/reference, catalog, counts, fixture, task, benchmark, or report files. The held-out v2 tasks were not read for evidence and stay locked.

### Phase 0 evidence

Recomputed from the nine Kriv dev reports: `repeat1-kriv-hy4-flash-nothinking`, `repeat2-kriv-hy4-flash-nothinking`, and `repeat3-kriv-hy4-flash-nothinking` (M6 Phase 0); `arrow-as-hy4-flash-nothinking`, `arrow-as-repeat2-hy4-flash-nothinking`, `match-arms-hy4-flash-nothinking`, and `match-arms-repeat2-hy4-flash-nothinking` (M6 Phase 1); `ts-guide-hy4-flash-nothinking` and `ts-guide-repeat2-hy4-flash-nothinking` (M6 Phase 2). No held-out set was used. Across the nine reports, 134 of 225 first drafts missed; 123 of the 134 misses were `compile-error-no-fix`; the primary classes were `KRV-E344` (47), `KRV-E007` (45), `KRV-E332` (9), `KRV-E324` (7), `KRV-E001` (7), `KRV-T001` (5), `KRV-E319` (4), and `KRV-E348` (4), with six other primary misses (`KRV-R003` 2, `KRV-E205` 2, `KRV-E006` 1, `KRV-E317` 1). The Phase 0 repeats alone had 47 of 75 first drafts miss: `KRV-E344` (18), `KRV-E007` (17), `KRV-E324` (3), `KRV-E332` (3), `KRV-E001` (3), `KRV-E319` (2), and `KRV-T001` (1).

| Feature | Exact form | First-draft primary misses | Class task-runs (nine reports) | Cost and form counts | Root cause |
| --- | --- | --- | --- | --- | --- |
| 1. `while` | `while <cond> { ... }` → `KRV-E344` (`Kriv uses for loops, not while`) | 47/225; 18/75 in Phase 0 | 57/225; 7, 8, 7 tasks in the Phase 0 repeats | Phase 0 cost 4.65 / 3.79 / 3.87, mean 4.10; 241 `KRV-E344` messages in the seven reports before Phase 2 | `for` is the only loop form. Every `while` forces a rewrite, and the no-fix recovery still costs one edit on each affected task. |
| 2. Bare statement `match` arms | `return`, `fail`, or `if` arm in a statement `match` → `KRV-E007` `expected expression, found return\|fail\|if` | 45/225 for all `KRV-E007` primaries (not only this form); this form hit 5, 7, 5 first checks in the Phase 0 repeats | Statement-arm checks: 17/75 first checks and 19/75 all checks in the Phase 0 repeats | Phase 0 first-check messages 10 / 21 / 9 (40); all-check messages 24 / 29 / 13 (66), mean 22.0 per run; 106 messages in the seven reports before Phase 2 (57 `return`, 34 `fail`, 15 `if`) | The parser expects an arm expression; a statement `match` accepts only expression or block arms. The M6 `KRV-E348` recovery cleared after one edit in five tasks of run 1, but run 2 failed the keep rule on final pass and stable tasks. A language rule saves the round. |
| 3. `from` name | `from` as a field, struct-literal field, parameter, local, or binding → `KRV-E007` `... found from` | Not a separate primary class; `KRV-E007` primaries total 45/225 | 12/225; 1, 2, 1 tasks in the Phase 0 repeats | Phase 0 failed-check messages 7 / 10 / 8 (25); 61 messages in the seven reports before Phase 2: 45 `expected expression, found from`, 10 `expected variable name, found from`, and 6 other `found from` forms | `from` is tokenized as a keyword everywhere, although only `import ... from` needs it. Dev notes already rename `from_path` and edge `from` fields around the rule. |
| 4. `?.`, `??`, `?:` | `?` starts `?.`, `??`, `?:`; plain `?` currently hits `KRV-E001` `unexpected character ?`; nullable access and null checks hit `KRV-E324`/`KRV-E319` | `KRV-E001` 7/225; `KRV-E324` 7/225; `KRV-E319` 4/225 | `KRV-E001` `?` 7 task-runs (3 in Phase 0); `KRV-E324` 27/225; `KRV-E319` 22/225 | Phase 0 `?` messages 2 / 8 / 0 (10); 76 `?` messages in the seven reports before Phase 2; Phase 0 `KRV-E324` cost 1.33 / 4.71 / 6.78, mean 4.27; `KRV-E319` cost 3.33 / 3.50 / 1.58, mean 2.80 | `?` is not a character and Kriv has no safe access, coalescing, or conditional expression. Agents write TypeScript null handling, then adapt to explicit checks. Phase 2's guide removed `?` errors but failed the keep rule, so the syntax belongs in the language. |

Deferred classes stay out of this plan's Phase 1-2 scope: `KRV-E346` had two task-runs in Phase 1 run 1, both leftover statement-arm cascades and neither a real arrow function; `KRV-E347` had three task-runs total and cleared after one edit; `KRV-E332` hit one task (`merge-intervals`, `sort is not available on [[Int]]`) at cost 1.0 per repeat; `KRV-E303` and `KRV-E313` remain Phase 3 items.

### v1 spec delta

This is the complete locked language scope for Phases 1-2. Each feature is implemented and tested only in its experiment, one at a time. The v1 rules live in v1 files; frozen v0 files and rows are not edited. Error codes `KRV-E343`, `KRV-E345`, `KRV-E346`, `KRV-E347`, `KRV-E348`, and `KRV-E344` are not reused: `KRV-E344` is removed from the v1 catalog, and the new v1 codes start at `KRV-E349`.

#### 1. `while` loops

- **Grammar:** add `while` to the v1 keyword list. Statement form: `while <expr> <block>`, with the same block grammar as `if` and `for`. In the header, `{` starts the block; parenthesize a struct literal condition as in the other headers. No `do ... while`, no C-style `for`, no loop `else`. `while` is reserved and is not an identifier.
- **Types and return paths:** the condition must have type `Bool`; nullable condition gets `KRV-E306` with the fix `expr != null`, and any other type gets `KRV-E305`. No truthiness. `break` and `continue` name the nearest enclosing loop (`for` or `while`); outside a loop they keep `KRV-E333`. Return paths follow the `for` rule: the loop may run zero times, so the function must still return (`KRV-E303`) on paths that can finish after the loop; there is no special `while true` rule.
- **Evaluation order and `needs`:** evaluate the condition once before the first iteration and after each `continue` or completed body; enter the body when true and exit when false. `break` exits the loop; `continue` goes to the condition; `return` and `fail` leave immediately. Collect `needs` from the condition and body exactly as for a `for` loop, including code after `break`, `return`, or `fail`, and apply the same `KRV-E204`/`KRV-E205`/`KRV-E203`/`KRV-E202` rules.
- **Formatter:** print `while cond {` on one line with one space before the condition, indent the body two spaces, and align the closing `}` with `while`; use the normal block comment and blank-line rules. Formatting twice gives the same text.
- **Error-code changes:** remove `KRV-E344` from the v1 catalog; its number is not reused. Reuse `KRV-E305`/`KRV-E306` for conditions. Update the `KRV-E333` found→needed cell from "inside `for`" to "inside `for` or `while`"; its message template (`{keyword} is only allowed inside a loop`) and reason ("There is no loop to break or continue.") stay unchanged. `KRV-E327` stays a `for` iterable error. No new code.
- **Tests:** `while` condition true/false paths; non-Bool `KRV-E305` and nullable `KRV-E306` with exact fix and error sets; nested `for`/`while` with `break` and `continue`; missing and present returns (`KRV-E303`); condition evaluated once per iteration via a side effect; `needs` from condition and body, including unreachable code, and unused `KRV-E205`; mutation across iterations; formatter idempotence; `KRV-E344` absent, and malformed `while` headers report `KRV-E007`; v1 task validation.

#### 2. Bare statement `match` arms

- **Grammar:** in statement position, after `pat =>`, a `return`, `fail`, or `if` token starts a single statement arm. Parse that one statement (for `if`, the full `if`/`else if`/`else` chain) as a block arm containing the statement. A `return`/`fail` statement ends at its normal line end; allow an optional trailing comma after the statement arm. Block arms and expression arms keep v0 grammar, and a statement `match` may mix arm forms. Later arms and following declarations must parse normally. Value-position `match` arms stay expressions only; a block arm stays `KRV-E316`, and a bare `return`/`fail`/`if` in value position stays a syntax error (`KRV-E007`).
- **Types:** a bare statement arm is checked as a one-statement block arm in statement position; its statement has no value. Return-path analysis sees `return`/`fail` as exiting and an `if` arm as its normal statement paths. Exhaustiveness and the type rules for existing expression arms do not change; no new common-type rule applies to statement arms.
- **Evaluation order:** evaluate the scrutinee once, test patterns in order as in v0, and run only the chosen arm. A `return` returns from the enclosing function, `fail` raises, and an `if` runs its chosen branch or does nothing. The optional comma has no runtime effect.
- **Formatter:** in statement matches, print every bare statement arm as a block arm on several lines (`pat => {`, the statement indented two spaces, `},`); print existing block arms the same way, and expression arms as `pat => expr,`. One arm per line, trailing comma on every arm. Value-position matches keep v0 formatting. Formatting twice gives the same text.
- **Error-code changes:** no new code; `KRV-E348` stays retired and is not reused. Value-position block arms keep `KRV-E316`; other invalid arm syntax keeps `KRV-E007`.
- **Tests:** `return expr`, bare `return`, `fail expr`, and `if`/`else if`/`else` arms; mixed arm forms; optional trailing comma present and absent; nested blocks; later arms and top-level declarations; exhaustiveness and return paths; `KRV-E316` for a block arm in value position and `KRV-E007` for a bare keyword arm in value position; formatter canonical output and idempotence.

#### 3. `from` as a field, parameter, or local name

- **Grammar and names:** `from` remains a keyword token, and import clauses keep `import { ... } from "..."`. In v1, accept `from` as an identifier in these positions: struct and variant field declarations; struct-literal field names (`from: value`); field access `.from`; function parameter names; local names in `let`, `for` loop variables, and `match` bindings; and assignments to those locals. Name resolution treats it as an ordinary local or field, including normal `let` shadowing. Top-level declaration names stay reserved (`fn from` and `type from` keep the existing reserved/syntax error; no top-level `from` is added). Imports, union variant names, and type positions do not gain `from`.
- **Types:** no type-system change; `from` has the declared or inferred type of the field, parameter, or local it names.
- **Evaluation order:** none; this is a name-resolution and grammar change only. Import resolution and evaluation are unchanged.
- **Formatter:** print `from` as written in fields, parameters, locals, patterns, and `.from` access; print struct-literal `from:` normally; imports keep their existing formatting and sort order. Do not rename any identifier.
- **Error-code changes:** no new code. Update the `KRV-E107` rule text to note the v1 `from` exception for field, parameter, local, binding, and struct-literal names while top-level names remain reserved: "Reserved keywords (`from` is allowed as a field, parameter, local, binding, or struct-literal name), built-in type names, `min`, `max`, and stdlib namespaces cannot be declared; `main` is reserved for the entry function." Malformed imports keep their existing `KRV-E007`/`KRV-E104` errors.
- **Tests:** `from` as a struct field and variant field, struct literal `from:`, field access, parameter, local `let` with reassignment and shadowing, `for` loop variable, and `match` binding; imports still parse and missing-`from` import recovery is unchanged; `fn from`, `type from`, variant `from`, and import item `from` still fail; formatter idempotence and no renaming.

#### 4. `?.`, `??`, and `?:`

- **Tokens and grammar:** tokenize `?`, `?.`, and `??`; `?.` and `??` use longest match and have no internal whitespace. `??=` is not an operator (`??` followed by `=` is a syntax error); `?:` is `?` then `:` with optional whitespace. `?` is never reported as `KRV-E001`; malformed `?` forms report `KRV-E007` with the normal syntax state. Add postfix forms `base?.name`, `base?.[index]`, and `base?.name(args)`, plus the conditional expression `cond ? then_expr : else_expr`. Nothing is optional-call syntax, and nothing allows assignment through a safe form (`KRV-E326` for a safe access used as an assignment target).
- **Precedence:** low to high: `?:` (right-associative); `??` (right-associative); `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` and `not`; postfix `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, `?.[i]`; primary. Grammar: use `cond := coalesce ( "?" expr ":" cond )?` so the then branch is a full expression and the else branch is a conditional. `a ? b ? c : d : e` groups the inner conditional as the then branch; `a ? b : c ? d : e` groups as `a ? b : (c ? d : e)`.
- **`?.` types and evaluation:** the base must be nullable, `T | Null`; a non-nullable base, including plain `Null`, is `KRV-E349`. The underlying `T` must support the access: struct field or built-in property (for example `.len` on String/List/Map), list or String index, or built-in stdlib method (including opaque `Tcp` methods). Reuse the existing member, index, argument, and capability diagnostics on `T` (`KRV-E307`, `KRV-E320`, `KRV-E321`, `KRV-E322`, `KRV-E323`, `KRV-E332`, and related checks); no new safe-access fixes. The result is the normal access result `U` made nullable as `U | Null` (flattened when `U` is already nullable). A no-result method is allowed only as an expression statement. Evaluate the base once. If it is `null`, do not evaluate the index expression or arguments, skip the rest of the chain, and yield `null`. Otherwise evaluate the index or arguments once in normal order and run the access or call. A null property/field/method result lets the next `?.` step skip. A plain `.`, `[]`, or non-safe call after a nullable result follows the normal `KRV-E324` rule until narrowing. Safe access is not defined on `Json` or its variants; underlying `Json` uses the normal member/index errors.
- **`??` types and evaluation:** the left must be `T | Null` or `Null`; any other left type, including `Json`, is `KRV-E350`. A right that does not fit `T | Null` is `KRV-E351`; a right of type `T`, `T | Null`, or `Null` is allowed. If the left is `Null`, any right type `R` is allowed and the result is `R`. If the left is `T | Null`, the result is `T` when the right is `T`, and `T | Null` when the right is `T | Null` or `Null`; no implicit conversion. Evaluate the left once; if it is not `null`, return it without evaluating the right; if it is `null`, evaluate the right once and return it. `Json.Null` is a value: `Json | Null ?? fallback` returns `Json.Null` unchanged and does not evaluate the fallback.
- **`?:` types and evaluation:** the condition must be Bool (`KRV-E305`; nullable gets `KRV-E306` with the fix `expr != null`); no truthiness. Evaluate the condition once and only the chosen branch. With an expected type, both branches must fit it with no conversion. Without an expected type: equal branch types give that type; any mix of `Null`, `T`, and `T | Null` on the two branches gives `T | Null` (both `Null` gives `Null`); all other mixes, including two unrelated types or `T` with a different nullable type, are `KRV-E352`. An empty list or map literal still needs an expected type (`KRV-E328`). No conversion.
- **Formatter and error-code changes:** format `cond ? x : y` and `a ?? b` with single spaces around the operator, and print `?.` and `?.[i]` with no spaces. Keep these expressions on one line; parenthesize a nested conditional in the then branch (`a ? (b ? c : d) : e`) and keep a right-associative else chain without extra parentheses (`a ? b : c ? d : e`); add parentheses elsewhere only to preserve grouping. Add four no-fix rows to the v1 catalog, each with filled found/needed fields and a reason: `KRV-E349` message `?. needs a nullable base, found {found}` (found: base type; needed: `T | Null` for a non-nullable base `T` such as `Int` giving `Int | Null`, and "`T | Null` (where `T` is a value type)" for a plain `Null` base; reason: safe access needs a nullable base with an underlying value type); `KRV-E350` message `?? needs a nullable left, found {found}` (found: left type; needed: `T | Null` or `Null`; reason: coalescing is only for nullable values); `KRV-E351` message `?? right has type {found}, expected {needed}` (found: right type; needed: `T | Null`; reason: the right must fit `T | Null`, with no conversion); `KRV-E352` message `?: branch has type {found}, expected {needed}` (found: the failing branch type; needed: the context expected type when present, otherwise the then-branch type; reason: the branches need one type, with no conversion). Keep `KRV-E001` for other invalid characters, but never for `?`; `KRV-E305`/`KRV-E306` cover conditions; `KRV-E324` still covers plain access to nullable values; `KRV-E319` is unchanged. No new fix classes, no `??=`, no optional calls, and no null-safe `Json` variant access. Formatting twice gives the same text.
- **Tests:** nullable field/property/index/method access and chains; base evaluated once; skipped index/arguments and skipped tail on null; null method/field result feeding the next `?.`; no-result safe method as a statement; `KRV-E349` for non-nullable and plain `Null` bases; existing member/index/argument errors on the underlying type; `needs` from skipped index/arguments; `??` left/right type table, result types, right-association, lazy right, left evaluated once, `Json.Null` vs `null`, and `KRV-E350`/`KRV-E351`; `?:` Bool and nullable conditions, only-chosen-branch evaluation, expected-type use, `T` with `T | Null`, branch mixes and `KRV-E352`, right-association and then-branch grouping; lexer tests for `?`, `?.`, `??`, no `?` `KRV-E001`, malformed `KRV-E007`, and no `??=`; formatter precedence parentheses, spacing, and idempotence; assignment through a safe form is `KRV-E326`.

#### v1 spec tests

Every feature's v1 tests live in new v1 test files and fixture folders; existing v0 compiler/spec tests stay unchanged. Tests assert exact error sets (code, state, found, needed, message, no-fix reason, and fix patch where present), runtime evaluation order, formatter output and idempotence, and v1 task validation. A v1 catalog/no-fix/counts regeneration runs in the implementation phase for each accepted feature; Phase 0 creates no such files.

### v1 file layout (locked)

- **Frozen v0:** `kriv/spec/reference.md`, `stdlib.md`, `errors.md`, `no-fix.md`, `counts.md`, `reference-tokens.json`, `repairs/`, v0 tests, the default `kriv` binary, `bench/reference/kriv.md`, `bench/tasks/**`, and all kept v0 reports stay unchanged. Never edit a v0 row or fixture for a v1 change.
- **v1 spec tree and tooling:** `kriv/spec/v1/` holds `README.md`, `reference.md` (v1 reference text), `stdlib.md` (v1 copy; starts from the v0 file), `errors.md` (v1 catalog), `spec_sources.mjs`, `verify.mjs`, and the generated `no-fix.md`, `counts.md`, and `reference-tokens.json`. `kriv/spec/v1/spec_sources.mjs` owns v1 source and ledger inputs (shared helpers may be imported read-only from `kriv/spec/spec_sources.mjs`); `kriv/spec/v1/verify.mjs` owns the v1 checks (token gate, keywords, catalog, stdlib, generated files, links, and the `bench/reference/kriv-v1.md` sync); `kriv/compiler/tools/gen_tables_v1.mjs` generates the v1 `no-fix.md`, `counts.md`, and v1 catalog table (for example `kriv/compiler/src/catalog_v1.rs`) from the v1 sources. The v0 `verify.mjs`, `spec_sources.mjs`, `gen_tables.mjs`, `catalog.rs`, `no-fix.md`, and `counts.md` stay unchanged. Unchanged v0 `fix` rows reuse v0 repair fixtures read-only; a v1-only fixture, if ever needed, lives under `kriv/spec/v1/repairs/`. Add the v1 spec check step to the check routes when the v1 files exist in Phase 1.
- **v1 compiler:** v0 remains the default `kriv` binary with v0 behavior. Add a separate `kriv-v1` binary (a new Cargo bin target built from the same compiler crate) that runs v1 parsing, checking, formatting, codegen, and catalog rules; shared runtime and codegen code is used where semantics are identical. v1 tests live in new v1 test modules; v0 tests are not changed to expect v1. No v1 code exists until Phase 1 starts.
- **v1 benchmark reference:** add `bench/reference/kriv-v1.md` with a v1 benchmark preamble and the v1 reference body synced to `kriv/spec/v1/reference.md` plus a blank line and `kriv/spec/v1/stdlib.md` (the v1 sync check is owned by `kriv/spec/v1/verify.mjs`; the v0 sync check stays for v0). The harness gets an explicit v1 mode that copies `bench/reference/kriv-v1.md`, writes `TASK.md` with "Kriv v1 rules", runs the v1 binary, and records v1 in the report metadata; default Kriv runs stay v0. The exact flag or environment name is set in Phase 1 implementation and written in the experiment notes.
- **Incremental specification:** experiments are cumulative. At each experiment, `kriv/spec/v1/`, `bench/reference/kriv-v1.md`, and the v1 binary contain the kept features plus the feature under test only; they do not advertise features whose experiments have not been kept. A rejected feature is fully reverted from the v1 files before the next experiment. The full reference draft below is the gate check for the complete accepted scope and the Phase 4 target; each partial v1 reference uses the same compressed v0 wording plus only the sections for its kept and current features.

### v1 reference draft and token go/no-go (locked)

The reference gate is the CI formula `ceil(chars / 3.4) <= 2000`, which allows at most 6,800 characters; the word limit is 1,500. The frozen v0 reference read 6,668 characters and 1,094 words, estimated 1,962, with measured tokenizer counts in [reference-tokens.json](../../kriv/spec/reference-tokens.json) and the ledger in [counts.md](../../kriv/spec/counts.md).

The locked draft below has all four features: **6,790 characters, 1,042 words, estimated 1,998** (2 estimated tokens and 10 characters under the gate). Net change from v0 is +122 characters. **Go/no-go: go**; all four features fit, so none is deferred for budget. Measured tokenizer counts for v1 are recorded in `kriv/spec/v1/reference-tokens.json` when Phase 1 creates the v1 reference file. Any later wording change must keep the same gate and update this plan before implementation.

Wording cuts made to fit the additions (no v0 rule dropped; forms and examples kept, with shorter names `P` and `Res` in the type examples):

- Header and lexical: "then to a native binary" → "and a native binary"; "Code is pure unless it lists `needs`" → "Pure unless `needs`"; comments, names, and strings shortened to phrases; "keywords are reserved" restated to give the `from` exception; keyword list gains `while`.
- Types and memory: "compared by scalar order" and "mutable list" shortened; top-level sentence tightened ("may refer to each other"); heap paragraph shortened to "ref-counted heap values", "assignment/argument passing copy the handle", "`let` shadows; cycles allowed and not freed"; built-in type list shortened to a slash list ("Int/Bool/Null/String"); the Map literal rule keeps "string-literal keys".
- Expressions: literal and collection notes shortened; "take their type from context" → "use context type"; safe-access prose tightened ("yield `null`", "rest of chain"); the `??` sentence adds `Null` right operands and the nullable-left result; match paragraph compressed, with statement arm forms and optional comma added; precedence list adds `?:`, `??`, `?`/`:` and the safe postfix forms.
- Statements and functions: "the only loop form" removed because `while` is added; range, length, loop-control, and wildcard rules kept as clauses; `while` bullet added; return/fail bullets compressed; narrowing paragraph shortened while keeping each narrowing site and exit rule; "functions are top-level only" and the capabilities paragraph compressed ("closed order", "used by calls/callees", "up the call chain").
- Modules, tests, and errors: import paragraph compressed ("One file, one module", "path relative, `.kriv`, imported once"); test setup and failure wording compressed while keeping every fake, isolation rule, and exact-message rule; errors paragraph compressed ("Compile errors: ...", "Every `no-fix` has a reason").
- Formatter: `while`, safe/coalescing/conditional spacing and parenthesization, and block bare statement arms added; list and declaration rules compressed to slash lists.

The reference states the accepted forms and rules. Limits (no `??=`, optional calls, safe assignment, `Json` safe access, `do ... while`, C-style `for`, or truthiness) stay in the spec-delta and scope-limit text.

````text
# Kriv v1 reference

Kriv compiles to C and a native binary. Pure unless `needs`. Stdlib: `spec/stdlib.md`.

## Lexical

UTF-8, LF; comments `#` to line end. Names `[A-Za-z_][A-Za-z0-9_]*` (`_` wildcard). Keywords are reserved except `from`: field, parameter or local name (not top-level). Int literals decimal digits. Strings: double quotes, escapes `\" \\ \n \t \r`; single quotes not strings (KRV-E002). No semicolons (KRV-E006); one statement per line.

Keywords: `fn` `type` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in` `break` `continue` `return` `fail` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`

## Types

`Int` (64-bit signed, wrapping; `/` truncates to zero, `%` keeps dividend sign; `/0`/`%0` fail), `Bool`, `String` (immutable Unicode scalars, scalar order), `Null` (`null`), `[T]` mutable list, `Map<V>` (String keys, insertion order), structs, tagged unions, `T | Null` (nullable; only union).

Built in: `Json = Null | Bool(Bool) | Int(Int) | Str(String) | Arr([Json]) | Obj(Map<Json>)`. Stdlib types: `HttpRequest`, `HttpResponse`, opaque `Tcp`. `Json.Null` is JSON null; `null` has type `Null`.

Exported top-level `type`/`fn` may refer to each other in any order. Struct `type P = { x: Int, y: Int }`: `P { x: 1, y: 2 }`. Union `type Side = White | Black` or `type Res = Ok { value: Json } | Err(String)`: qualified variants `Side.White`, `Res.Ok { value: v }`, `Res.Err("bad")`.

## Memory

Int/Bool/Null/String are immutable. List/Map/struct/union are ref-counted heap values; assignment/argument passing copy the handle; mutations are shared. `let` shadows; cycles allowed and not freed. `==` and `!=` compare structurally (maps: same keys, any order; unions: same variant and payloads); on a cycle `==` fails (KRV-R009). `< <= > >=` take Int or String only; `==` needs matching types (or `T | Null` against `Null`).

## Expressions

Precedence low→high: `?:` (right); `??` (right); `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` `not`; postfix `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, `?.[i]`; primary. `+` adds Ints or joins Strings, never mixed. `and`/`or` short-circuit. Conditions are Bool; no truthiness.

`a?.f`, `a?.[i]`, `a?.m(args)`: nullable `a` evaluated once; if `null`, skip index/args and rest of chain, yield `null`; else `U | Null`. `a ?? b`: `a` (`T | Null`/`Null`) once; if not `null` return `a`, else evaluate `b` (`T`/`T | Null`/`Null`, same `T`); type `T` if `b` is `T`, else `T | Null` for nullable `a`, else `b`'s type. `cond ? x : y`: Bool `cond`; one branch runs; one type (same, `T | Null` for a `Null`/`T | Null` branch, or expected); no conversion.

Literals: `42`, `"hi"`, `true`, `false`, `null`, `[1, 2]`, `{ "a": 1 }` (Map, string-literal keys), struct/variant forms above. Elements/arguments/map values use context type; `[]`/`{}` need an expected type; one element type per literal (KRV-E336).

`let name = expr` infers; `let name: Type = expr` checks. Assignment `lvalue = expr` (name with `.field`/`[i]` steps).

`match expr { pat => expr, ... }`: expression; as a statement, arms: expressions, blocks, or one `return`/`fail`/`if` statement (a block arm, optional comma). Value arms: one expression type. Patterns: `_`, binding `x`, literal, `Type.Variant`, `Type.Variant(p, ...)`, `Type.Variant { f, g: pat }` (`f` binds `f`). Union match covers every variant; literal match needs `_` or a binding. In `if`/`for`/`while`/`match` headers, `{` starts the block; parenthesize struct literals.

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

Omit `-> R` for no result, `needs` when pure; functions are top-level. `fn main()` is the build/run entry: no parameters or result.

Capabilities (closed order): `console`, `fs`, `http`, `net`, `random`, `time`. Lists exactly those used by calls/callees. Missing: KRV-E204, one patch adds it up the call chain to each root, across files. Unused: KRV-E205, removed. Out of order: KRV-E203, sorted. Duplicate: KRV-E202, deleted. Roots: `main`, `test` blocks (needs fakeable), functions with no caller.

## Modules

One file, one module. Imports first: `import { a, B } from "./util.kriv"`; path relative, `.kriv`, imported once; formatter sorts names; acyclic. Reserved: built-in type names, `min`, `max`, stdlib namespaces `console fs http json net random str time fake`; `main` is the entry name.

## Tests

A test is a root: `test "name" { ... }` holds setup, `expect expr` (Bool; `actual == expected` failures report test name, line, expected, actual, first difference path (KRV-T001, no fix)), `expect_fail expr, "message"` (exact message). Setup (test blocks only): `fake.clock(ms)` (`time.sleep` advances it), `fake.seed(n)`, `fake.file`, `fake.http` routes, `fake.output`, `fake.requests`, `fake.sleeps`, `fake.random` script. Isolation: clock 0, seed 0, empty temp fs, no routes, empty console/call logs. `net` has no fake; a test needing `net` fails to compile (KRV-E401). `kriv test` runs the entry file's tests and imports, twice, in reverse order; results must match.

## Errors as data

Compile errors: `code`, `file`, `line`, `column`, `state` (`fix`/`no-fix`), `message` (one template per code), `found`, `needed`, plus one patch of exact edits for `fix` (same JSON field names). All independent errors appear in one run. Every `no-fix` has a reason; a guess is `no-fix`. Runtime `KRV-Rxxx`, tests `KRV-Txxx`; catalog `spec/errors.md`.

## Formatter

`kriv fmt`: 2-space indent; one statement per line; `{` ends line; `} else {`; `while cond {`; match arms one per line, trailing comma; bare statement arms become blocks; single spaces around binary operators, `??`, `?`/`:` in `?:`, after `,`/`:`; none in `?.`, `?.[i]`; parameter/argument/list/map/struct/needs lists never wrap; type declarations one line; no column alignment; one blank line between top-level items, none in blocks; LF, final newline; statement order kept. Formatting twice is identical.
````

### v1 benchmark layout (locked)

- **Decision: v1 reference only.** Use the same 25 dev tasks, the same `SPEC.md` files, the same starters, and the same tests under `bench/tasks/dev/`. Do not edit task files, add task-specific hints, or create task copies. v1 runs use the v1 reference (`bench/reference/kriv-v1.md`) through the harness v1 mode and the v1 compiler; the task notes stay as written. v0 runs and the v0 reference stay unchanged.
- **No task-note copy:** do not edit the task notes for v1 in Phases 1-2. The Phase 3 task adaptation check measures whether remaining translations or stale notes cause errors; only a later planned change can edit tasks.
- **Task-note audit:** the full audit of every `## Kriv translation notes` section in `bench/tasks/dev/*/kriv/spec.md` found the notes below that state v0-only limits or wording; all other dev notes are task mappings that remain true in v1. None causes a syntax error in the four v1 features and none is edited here.

| Task(s) | Note or wording | Decision |
| --- | --- | --- |
| `json-patch-apply`, `shortest-path` | `from` is called a reserved keyword, so the fields are named `from_path` and `source`/`target` | Stale in v1 after feature 3, but the tasks compile and tests stay valid. Keep them; Phase 3 measures any cost. |
| `ledger-engine` | "`type` is a reserved Kriv keyword and cannot be a field name, so the event kind field is named `kind`"; non-integers, `NaN`, and `Infinity` omitted | Still true in v1: only `from` changed, `type` stays reserved, and there is no Float. Keep. |
| `eval-expr`, `mini-interpreter`, `json-deep-equal` | No `Float`; decimal points are syntax errors; `1` and `1.0` both map to `Json.Int(1)` | Still true in v1; keep. |
| `validate-user` | No `unknown`, `Float`, `NaN`, `Infinity`, or character-class test | Still true in v1; keep. |
| `seeded-shuffle`, `retry-backoff` | Kriv v0 has no interfaces, first-class functions, closures, or async; no reference-identity operator | Still true in v1 Phases 1-2 (no closures or reference identity were added); keep; Phase 3 revisits closures from data. |
| `sql-select` | Kriv v0 has no type aliases; reference-identity checks become mutation checks | Still true in v1; keep. |
| `log-summary-write`, `read-config` | Fake file system has no write/read-call log; identity checks become mutation checks | Still true in v1; keep. |
| Other dev task notes | Interface/`Clock` parameters replaced by capabilities and fakes; tagged unions; field and function names | These mappings remain true in v1; no v0-only limit changes. Keep. |
| `bench/tasks/heldout-v2/unified-diff-apply` (locked) | Note says "Kriv has no `while` loops, so bounded `for` ranges ... drive the parser loops" | Stale after feature 1, but held-out v2 is locked and never edited. Record the caveat in Phase 4; do not tune to it. |

No dev task note says `while` is absent, and no dev task note states rules for `?`, safe access, or the new `match` arm form. Held-out v2 was not used to choose features and is not run until Phase 4.

### Locked experiments

All four experiments use the fixed setting, L = 1 task, and a sequential plan: run 1 and run 2; run a third tie-breaker only when run 1 and run 2 split (one passes, one fails). Keep if both runs pass, reject if neither passes; on a split, decide from the pooled three-run bars (75 task-runs). Do not add, drop, or swap runs after seeing results. A single run passes only when target cost is below the baseline mean, one-try is at least the single-run bar, final pass is at least 23/25 (92.0%), and no stable-pass task fails. Report folders are under `bench/results/v1/`; each report pair uses `<report-name>.md` and `<report-name>.json`; raw work directories are `bench/runs/<report-name>`.

**Baseline for experiment 1 (v0 Phase 0 repeats, locked):** reports `bench/results/m6/phase0/repeat1-kriv-hy4-flash-nothinking`, `repeat2-kriv-hy4-flash-nothinking`, and `repeat3-kriv-hy4-flash-nothinking`. One-try 15 / 16 / 15 (mean 15.33/25), final pass 22 / 23 / 23 (mean 22.67/25), target costs recomputed in [Phase 0 evidence](#phase-0-evidence). For L = 1: single-run one-try bar `ceil(15.33 + 1) = 17/25`; single-run final pass at least 23/25; no stable-pass failure; pooled one-try at least 46 + 3 = 49/75; pooled final pass at least 68/75; pooled target mean below baseline mean; no stable-pass task fails in two or more runs. The stable-pass set is the 21 v0 tasks above and does not change.

**Baseline refresh rule:** after each kept feature, run three new v1 Kriv baseline repeats at the fixed setting before the next experiment's run 1. Use report names `after-<label>-repeat1-kriv-hy4-flash-nothinking`, `...repeat2...`, `...repeat3...`; work dirs `bench/runs/<report-name>`; run IDs `kriv-dev-after-<label>-repeat<N>-hy4-flash-nothinking`; results folder is the same phase folder as the kept feature. Labels are `while`, `match-arms`, `from-name`, and `null-forms`. Record the baseline in the results folder and in [dev-results.md](dev-results.md), then recompute before the next run 1: target baseline mean from the three reports; one-try single-run bar `ceil(mean + 1)`; pooled one-try bar baseline pooled count + 3; pooled final pass bar baseline pooled count; target-class mean below baseline mean. If a feature is rejected, keep the previous baseline and remove its code and spec delta from v1 before the next experiment.

**Experiment 1 — `while` (Phase 1).**
- Target class: `KRV-E344`. Exact target measure: harness `roundsCost` for `KRV-E344`; because the class is removed from the v1 catalog, it must be absent from every compile error and round error class (absence counts as cost 0, below the 4.10 baseline mean). v0 Phase 0 target costs: 4.65 / 3.79 / 3.87, mean 4.10. Record condition errors `KRV-E305`/`KRV-E306` as secondary measures.
- L = 1; sequential plan; baseline = v0 Phase 0 repeats above; results folder `bench/results/v1/phase1/`.
- Run 1: report `v1-while-hy4-flash-nothinking`; work dir `bench/runs/v1-while-hy4-flash-nothinking`; run ID `kriv-dev-v1-while-hy4-flash-nothinking`.
- Run 2: report `v1-while-repeat2-hy4-flash-nothinking`; work dir `bench/runs/v1-while-repeat2-hy4-flash-nothinking`; run ID `kriv-dev-v1-while-repeat2-hy4-flash-nothinking`.
- Tie-breaker (split only): report `v1-while-repeat3-hy4-flash-nothinking`; work dir `bench/runs/v1-while-repeat3-hy4-flash-nothinking`; run ID `kriv-dev-v1-while-repeat3-hy4-flash-nothinking`.
- If kept: refresh the baseline with `after-while-repeat1-kriv-hy4-flash-nothinking` through `repeat3` in `bench/results/v1/phase1/`, run IDs `kriv-dev-after-while-repeat1-hy4-flash-nothinking` through `repeat3`.

**Experiment 2 — bare statement `match` arms (Phase 1).**
- Target class: `KRV-E007` statement-arm messages. Exact target measure: harness `KRV-E007` `roundsCost` below the current baseline mean (v0 5.76) **and** failed-check occurrences of `expected expression, found return|fail|if` in statement-match arms below the baseline mean (v0 Phase 0 per-run counts 24 / 29 / 13, mean 22.0; pooled baseline 66). First-check statement-arm occurrences (v0 10 / 21 / 9, mean 13.3) and affected first-check tasks (v0 5 / 7 / 5) are recorded as secondary measures. On a split, the pooled mean statement-arm count must be below 22.0 per run (equivalently below 66 over 75 task-runs).
- L = 1; sequential plan; baseline = current v1 baseline (after kept experiment 1, if any; otherwise v0 Phase 0). Recompute the target and bars by the baseline refresh rule before run 1; with the v0 baseline the single-run bars are 17/25 one-try and 23/25 final pass, pooled 49/75 one-try and 68/75 final pass.
- Run 1: report `v1-match-arms-hy4-flash-nothinking`; work dir `bench/runs/v1-match-arms-hy4-flash-nothinking`; run ID `kriv-dev-v1-match-arms-hy4-flash-nothinking`.
- Run 2: report `v1-match-arms-repeat2-hy4-flash-nothinking`; work dir `bench/runs/v1-match-arms-repeat2-hy4-flash-nothinking`; run ID `kriv-dev-v1-match-arms-repeat2-hy4-flash-nothinking`.
- Tie-breaker (split only): report `v1-match-arms-repeat3-hy4-flash-nothinking`; work dir `bench/runs/v1-match-arms-repeat3-hy4-flash-nothinking`; run ID `kriv-dev-v1-match-arms-repeat3-hy4-flash-nothinking`.
- Results folder: `bench/results/v1/phase1/`. If kept: refresh with `after-match-arms-repeat1-kriv-hy4-flash-nothinking` through `repeat3`; run IDs `kriv-dev-after-match-arms-repeat<N>-hy4-flash-nothinking`.

**Experiment 3 — `from` name (Phase 1).**
- Target class: `KRV-E007` `from` name messages. Exact target measure: harness `KRV-E007` `roundsCost` below the current baseline mean (v0 5.76) **and** failed-check `KRV-E007` messages ending `found from` per run below the baseline mean (v0 Phase 0 counts 7 / 10 / 8, mean 8.3; pooled baseline 25). On a split, the pooled mean `found from` count must be below 8.3 per run. Secondary: task-runs with a `found from` message (v0 12/225; Phase 0 1 / 2 / 1).
- L = 1; sequential plan; baseline = current v1 baseline (after kept experiments 1-2, if any; otherwise v0 Phase 0); bars recomputed by the baseline refresh rule before run 1.
- Run 1: report `v1-from-name-hy4-flash-nothinking`; work dir `bench/runs/v1-from-name-hy4-flash-nothinking`; run ID `kriv-dev-v1-from-name-hy4-flash-nothinking`.
- Run 2: report `v1-from-name-repeat2-hy4-flash-nothinking`; work dir `bench/runs/v1-from-name-repeat2-hy4-flash-nothinking`; run ID `kriv-dev-v1-from-name-repeat2-hy4-flash-nothinking`.
- Tie-breaker (split only): report `v1-from-name-repeat3-hy4-flash-nothinking`; work dir `bench/runs/v1-from-name-repeat3-hy4-flash-nothinking`; run ID `kriv-dev-v1-from-name-repeat3-hy4-flash-nothinking`.
- Results folder: `bench/results/v1/phase1/`. If kept: refresh with `after-from-name-repeat1-kriv-hy4-flash-nothinking` through `repeat3`; run IDs `kriv-dev-after-from-name-repeat<N>-hy4-flash-nothinking`.

**Experiment 4 — `?.`, `??`, `?:` (Phase 2).**
- Target class: `KRV-E324` nullable checks. Exact target measure: harness `KRV-E324` `roundsCost` below the current baseline mean (v0 4.27; Phase 0 costs 1.33 / 4.71 / 6.78). Secondary measures, recorded and not separate keep bars: `KRV-E001` messages with `?` (v0 Phase 0 10; seven pre-Phase-2 reports 76; expect 0), `KRV-E319` cost (v0 2.80), and occurrences/costs of the new codes `KRV-E349`-`KRV-E352`.
- L = 1; sequential plan; baseline = current v1 baseline (after kept experiments 1-3, if any; otherwise v0 Phase 0); bars recomputed by the baseline refresh rule before run 1.
- Run 1: report `v1-null-forms-hy4-flash-nothinking`; work dir `bench/runs/v1-null-forms-hy4-flash-nothinking`; run ID `kriv-dev-v1-null-forms-hy4-flash-nothinking`.
- Run 2: report `v1-null-forms-repeat2-hy4-flash-nothinking`; work dir `bench/runs/v1-null-forms-repeat2-hy4-flash-nothinking`; run ID `kriv-dev-v1-null-forms-repeat2-hy4-flash-nothinking`.
- Tie-breaker (split only): report `v1-null-forms-repeat3-hy4-flash-nothinking`; work dir `bench/runs/v1-null-forms-repeat3-hy4-flash-nothinking`; run ID `kriv-dev-v1-null-forms-repeat3-hy4-flash-nothinking`.
- Results folder: `bench/results/v1/phase2/`. If kept: refresh with `after-null-forms-repeat1-kriv-hy4-flash-nothinking` through `repeat3`; run IDs `kriv-dev-after-null-forms-repeat<N>-hy4-flash-nothinking`.

All report names, work directories, and run IDs above are new; none exists in the repository now. No experiment starts without this entry; these entries are locked as of 2026-12-24.

## Phase 1 — Familiar syntax with the largest first-draft cost (planned; locked in Phase 0)

Goal: accept the forms that most often stop first drafts, one experiment at a time. Start with `while` only; implement the v1 files and harness mode needed for it, then run its pre-registered experiment.

### 1. `while` loops (first experiment)

- **Problem:** `KRV-E344` is the top primary first-draft class: 18 of the 47 first drafts that missed in the Phase 0 repeats (in 7–8 tasks per repeat), and 47 of the 134 misses across the nine reports. The kept diagnostic gives clear recovery and clears after one edit, but it still forces an edit on every task that starts with `while`.
- **v1 change:** accept `while <condition> { ... }` beside `for`. The condition must be Bool; `break` and `continue` apply as in `for`; return paths and `needs` propagation follow the same rules as `for`. Remove `KRV-E344` from the v1 catalog; a non-Bool condition uses the normal v1 condition error. Grammar, types, evaluation, formatter, errors, and tests are locked in [spec delta 1](#v1-spec-delta); formatter output is `while cond {`.
- **Scope limits:** no `do ... while`, no C-style `for`, no truthiness. v0 keeps `KRV-E344` and v0 behavior unchanged.
- **Tests:** the locked list in spec delta 1.
- **Experiment:** pre-registered as Experiment 1 in [Locked experiments](#locked-experiments) (target `KRV-E344`, L = 1, sequential plan). Keep only on a keep-rule pass.

### 2. Bare statement `match` arms

- **Problem:** statement `match` arms that start with `return`, `fail`, or `if` caused 106 `KRV-E007` errors in the seven reports before Phase 2. The Phase 1 `KRV-E348` diagnostic hit 10 task-runs across two runs and cleared after one edit in all five tasks of run 1; run 2 failed the keep rule on final pass and stable tasks. A v1 language rule saves the round instead of only explaining it.
- **v1 change:** in a statement `match`, an arm may be an expression, a block, or a statement starting with `return`, `fail`, or `if` (including `else`). Parse it as a block arm so the checker and return-path analysis see it; allow an optional trailing comma on the same line. Later arms and declarations must still parse. Value-position matches keep their rules. Formatter output has one canonical form in [spec delta 2](#v1-spec-delta).
- **Scope limits:** no statement arms in value position; no new error code; `KRV-E348` is not reused. v0 keeps its rules.
- **Tests:** the locked list in spec delta 2.
- **Experiment:** pre-registered as Experiment 2 in [Locked experiments](#locked-experiments) (target `KRV-E007` statement-arm messages, L = 1, sequential plan).

### 3. `from` as a field, parameter, or local name

- **Problem:** `from` is reserved only for `import ... from`, but agents use it as a normal name. The seven reports before Phase 2 had 61 `found from` errors, including 55 from `expected expression, found from` and `expected variable name, found from`, and 12 of 225 task-runs across the nine reports hit this form. Two dev task notes already rename fields around v0's keyword rule (`from_path`, `source`/`target`).
- **v1 change:** make `from` a contextual keyword. It stays a keyword in an import clause (`import { ... } from "..."`). In v1 it is allowed as a struct field name, parameter name, and local variable name, including struct literal fields and field access. Top-level declaration names stay reserved in this change. The formatter prints it as written. Exact positions and errors are locked in [spec delta 3](#v1-spec-delta).
- **Scope limits:** no change to import syntax, top-level names, or other keywords; v0 lexer and catalog stay unchanged.
- **Tests:** the locked list in spec delta 3.
- **Experiment:** pre-registered as Experiment 3 in [Locked experiments](#locked-experiments) (target `KRV-E007` `from` name messages, L = 1, sequential plan).

## Phase 2 — Familiar nullable and conditional forms (planned; locked in Phase 0)

Goal: let agents write TypeScript-style null handling and conditionals while keeping explicit `T | Null` and no truthiness.

### 4. `?.`, `??`, and `?:`

- **Problem:** `?` is not a Kriv character. The seven reports before Phase 2 had 76 `KRV-E001` `unexpected character ?` errors, often starting a `KRV-E007` cascade. Nullable handling also costs rounds: `KRV-E324` has Phase 0 mean cost 4.3 (27 task-runs across the nine reports) and `KRV-E319` 2.8 (22 task-runs); 7 first drafts failed on `KRV-E324` and 7 on `KRV-E001`. Phase 2's one guide sentence removed `?` errors, but the guide failed the keep rule, so the syntax belongs in the language rather than the prose.
- **v1 change:** the detailed rules, precedence, evaluation, formatter, and codes are locked in [spec delta 4](#v1-spec-delta):
  - `?.` postfix safe access on a nullable base: field access, index access, and built-in stdlib method calls. Evaluate the base once; when it is `null`, skip the index/arguments and the rest of the chain and yield `null`; the result is `U | Null`. Chains are allowed.
  - `??` null-coalescing: evaluate the left once; if it is not `null`, return it; otherwise evaluate and return the right. It applies to Kriv `T | Null` and `null`, not to `Json.Null` (a present JSON null is a value).
  - `?:` conditional expression: `condition ? then_expr : else_expr`. The condition must be Bool (no truthiness); only the chosen branch is evaluated; branch types must match or fit one expected type, with no implicit conversion.
  - Precedence is `?:` (lowest; right), then `??` (right), then `or`, `and`, comparisons, arithmetic, unary, postfix. New v1 codes `KRV-E349`-`KRV-E352` cover non-nullable `?.`/`??` bases and `??`/`?:` type mismatches; `?` no longer uses `KRV-E001`.
- **Scope limits:** no `??=`, optional chaining assignment, optional calls, async/promises, or null-safe access on `Json` variants; no weakening of explicit null checks.
- **Tests:** the locked list in spec delta 4.
- **Experiment:** pre-registered as Experiment 4 in [Locked experiments](#locked-experiments) (target `KRV-E324`, secondary `KRV-E001`/`KRV-E319`, L = 1, sequential plan).

## Phase 3 — Adaptation audit and closures decision (planned)

Goal: after Phases 1-2, use v1 dev results to decide what remains, instead of adding syntax from raw counts.

- **Arrow functions and closures — decide from root causes.** Raw `=>` messages (116 in the seven reports before Phase 2) overstate closure need: the Phase 1 `KRV-E346` diagnostic hit two tasks in run 1, both leftover statement `match` arm cascades, found no genuine arrow function, and did not appear in run 2. After Phases 1-2, measure root `=>` uses in v1 first drafts. Add arrow functions/closures only if genuine closure need is a top first-draft or round cost. If it is, scope the whole change (function values and closures, effects in function types, memory and cycles, codegen/runtime, formatter, tests) and test it with the keep rule; if not, record "no closures in v1." Do not add partial closure syntax.
- **Unchecked `as` casts — keep out.** Raw `as` messages were frequent, but the Phase 1 `KRV-E347` diagnostic hit three task-runs total and cleared after one edit. An unchecked assertion weakens explicit types and structured errors. Keep `match` and narrowing; revisit only if v1 logs show a top cost that checked conversion cannot express.
- **Library adaptation — check `KRV-E332`.** `sort` is not available on `[[Int]]`; it was the primary first-draft error in 9 task-runs across the nine reports, all in one task, at cost 1.0 per repeat. After Phases 1-2, decide whether v1 needs a familiar list helper or a clearer adaptation rule. A comparator-based sort needs function values, so it depends on the closures decision; do not add a one-task special case.
- **Other TypeScript forms — measure first.** C-style `for`, destructuring, `switch`, `const`, operator aliases (`&&`, `||`, `!`, `===`, `!==`, `++`, `+=`), and template strings were named in the rejected Phase 2 guide, but M6 did not isolate their cost. Count root uses in v1 logs; add a form only with a named target class, a pre-registered experiment, and a keep-rule pass. Do not add an alias layer without data.
- **Remaining type-rule costs.** Check the remaining first-draft primary classes and class costs after Phases 1-2: `KRV-E303` missing return paths (Phase 0 mean 4.2; 60 task-runs across the nine reports), `KRV-E313` match coverage (2.4; 47), and any remaining `KRV-E324`, `KRV-E319`, or `KRV-T001` cost. For each, decide: a v1 language adaptation, a concise rule already in the v1 reference, or a deliberate Kriv rule to keep. Do not add implicit returns or defaults, truthiness, weak null checks, or more docs/diagnostics as a substitute. Do not retry M6 Phase 1 diagnostics, the Phase 2 guide, error detail, or rejected v0 fixes without a new plan. If `KRV-T001` dominates after syntax errors fall (it rose to 8.4 in Phase 2), record it as the next separate problem.
- **Task adaptation check.** Phase 0 locked the v1 task layout (v1 reference only; same tasks and notes; see [v1 benchmark layout](#v1-benchmark-layout-locked)). In Phase 3, check whether remaining Kriv task translations (for example interface tasks that use capabilities and fields renamed around `from`) cause measured first-draft errors. Record the finding; do not edit tests, add task-specific hints, or change locked held-out v2.

## Phase 4 — Confirm v1 and close (planned)

- After all accepted phases: update the v1 spec, reference, generated tables, and counts; run the full local checks and v1 task validation while keeping v0 checks intact. Confirm `kriv/spec/v1/reference.md` matches the locked reference text with only accepted features and that the v1 token gate passes.
- Run the v1 dev gate: three repeat runs at the fixed setting with new names `v1-final-repeat1-kriv-hy4-flash-nothinking` through `v1-final-repeat3-kriv-hy4-flash-nothinking` (work dirs `bench/runs/<report-name>`, run IDs `kriv-dev-v1-final-repeat<N>-hy4-flash-nothinking`, results folder `bench/results/v1/phase4/`). Record them in a new v1 section of [dev-results.md](dev-results.md). Apply the final gates above against the v0 baseline (61.3% one-try, 90.7% final pass) and TypeScript (90.7% one-try, 97.3% final pass).
- If the dev gates fail: do not run held-out v2. Stop and decide from the data: drop or revert the feature that lost final pass or broke stable-pass tasks, or start a new plan. Do not tune to held-out v2.
- If the dev gates pass: run held-out v2 once per language with the report names locked in [context.md](context.md#benchmark-setting), keeping the locked suite unchanged. Gate: v1 one-try at least 11/12 and final pass at least 11/12. If it fails, record it and stop; do not tune to held-out v2.
- If held-out v2 passes: freeze v1, update the owner docs and generated counts for v1, archive this plan, and keep frozen v0 records unchanged.

## Scope limits

- v0 stays frozen: do not edit v0 spec, reference, catalog, fixtures, v0 task files, tests, or kept reports to fit the benchmark. v1 changes live in v1 files (`kriv/spec/v1/`, the separate v1 binary, `bench/reference/kriv-v1.md`, `bench/results/v1/`).
- No new safe fixes, v0 diagnostics, or reference guidance in this plan. M6 rejected work stays rejected and reverted.
- Do not weaken explicit bool conditions, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, or structured errors.
- Do not tune to dev task names or held-out v2. The held-out v2 set stays locked and is used only in Phase 4 after the dev gates pass.
- Fixed setting only; no second model or thinking setting. Raw runs stay out of git; keep secrets out of files.
- Current counts live in [kriv/spec/counts.md](../../kriv/spec/counts.md); link there instead of copying spec counts. The v1 ledger will live at `kriv/spec/v1/counts.md`.

## Next work block

1. **M6 is closed.** Phase 3 decided under the fallback: dev missed the gates, the Phase 1 diagnostics and Phase 2 guide were rejected and reverted, and no change was kept. The M6 plan is archived in [2026-12-24-m6-translation-errors.md](../archive/plans/2026-12-24-m6-translation-errors.md). Held-out v2 was not run and stays locked.
2. **v1 Phase 0 is locked (2026-12-24).** The evidence is recomputed, the spec delta and separate v1 file layout are decided, the reference draft passed the token gate (estimated 1,998, 2 under the gate), the v1 benchmark layout is locked (v1 reference only; task notes recorded), and all four experiments are pre-registered in [Locked experiments](#locked-experiments). No v1 file or run exists yet.
3. **Start v1 Phase 1 with `while`.** Create the v1 spec tree, `kriv-v1` compiler paths, and harness v1 mode with only the `while` delta; add the v1 tests; validate v1 tasks; then run the pre-registered `v1-while-hy4-flash-nothinking` and `v1-while-repeat2-hy4-flash-nothinking` experiments and decide by the keep rule. On a keep, refresh the baseline; on a reject, revert the `while` change and record the decision before moving to the next feature. Every later feature starts only from its locked experiment entry.
4. **Keep the boundary.** Do not reopen M6 micro-fixes or change frozen v0. Any new v1 feature needs its own pre-registered experiment and keep-rule decision. Held-out v2 stays locked until the Phase 4 dev gates pass.
