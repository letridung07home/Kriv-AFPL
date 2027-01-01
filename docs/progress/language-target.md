# Language target

Owner doc for the **growth** goal: which features Kriv needs, in what order, and how a growth set is accepted. The performance goal, the keep rule, and the two-track gates are in [workflow.md](../development/workflow.md#decision-gates). The active plan is the G3 generics, interfaces, and type aliases growth plan draft at [patch-plan.md](patch-plan.md) (Phase 0 draft, 2027-01-01; review pending; no code yet). The kept G1 and G2 sets' bars and results are in the [archived G1 plan](../archive/plans/2027-01-01-g1-core-syntax-set.md#phase-2-result-2027-01-01) and the [archived G2 plan](../archive/plans/2027-01-01-g2-functions-and-closures.md#phase-2-result-2027-01-01). Project goal: [context.md](context.md#goal).

## Growth goal and finish line

Kriv has two goals:

- **Growth:** Kriv can express the programs its users need to write.
- **Performance:** AI agents write correct programs in fewer fix rounds, measured on the same tasks and tests against TypeScript at one fixed setting.

This doc owns growth. A Kriv version reaches the finish line when a coding agent can write typical small and medium programs without workarounds: data modeling, control flow, functions and abstraction, modules, numbers and text, collections, typed errors, concurrency, and network services. Growth keeps the Kriv strengths: explicit `Bool` conditions with no truthiness, explicit `T | Null`, exhaustive `match`, `needs` effects, deterministic tests, structured errors, and one formatter. Growth never weakens those rules.

Frozen v0 stays unchanged. Growth features land in next-version files under a new plan. A set is judged by the growth gate; the dev set measures its effect and guards against a clear regression. A flat performance result does not block a growth keep.

## Ordering rules

1. **Dependencies first.** Higher-order library helpers wait for function values. Generic collections wait for user generics.
2. **Measured blockers first.** Forms that stop first drafts and cost fix rounds come before forms no log shows.
3. **Sets, not single forms.** A set is one plan, one spec delta, one test list, one example program, and one measurement. Related forms ship together because one can unlock another.
4. **Every feature pays its cost.** The reference is capped by its token gate; every feature also adds compiler code and error classes. If a feature does not fit, it trades against another feature in the same version.
5. **Every set publishes its cost.** Each set lists its estimated reference tokens and compiler code before it enters a plan. The plan that starts the set replaces the estimate with measured numbers.

## Target features in order

Status values: `candidate` (listed here, no plan yet), `in plan`, `kept`, `rejected`, `dropped`. The list is the order of work; a later set can move up only when a dependency is met or new evidence shows a higher cost. The v0 spec and its absence list are in [context.md](context.md#frozen-v0-language); measured error costs are in [dev-results.md](dev-results.md).

| Order | Set | Gap today | Why it matters | Depends on | Status |
| --- | --- | --- | --- | --- | --- |
| 1 | Core syntax set: `while`; bare statement `match` arms; `from` as a name; `?.`, `??`, `?:` | Agents write these TypeScript forms first. v0 has no `while` loop, only block `match` arms, reserves `from`, and has no `?` character. | Top first-draft errors and round costs in the dev reports. All four have a locked spec delta and tests in the v1 scope files; each was rejected alone under the single-form performance rule (2026-12-25). | None | **kept** (2027-01-01) — [archived plan and result](../archive/plans/2027-01-01-g1-core-syntax-set.md#phase-2-result-2027-01-01) |
| 2 | First-class functions and closures, with higher-order library helpers | Functions are top-level only. There are no function values, closures, or function types. `List.sort` works in place only for `Int` and `String` lists. | Needed for callbacks, comparator sort, and reusable algorithms; v0 task notes name the missing first-class functions and closures. Phase 3 found no genuine arrow function in dev logs, so this set is for completeness first, then measured. | None for closures; generic helpers wait for Set 3 | **kept** (2027-01-01) — [archived plan and result](../archive/plans/2027-01-01-g2-functions-and-closures.md#phase-2-result-2027-01-01) |
| 3 | User generics, interfaces, and type aliases | Only the built-in `[T]` and `Map<V>` are generic. There are no interfaces or type aliases. Dev tasks translate interface parameters to `needs` capabilities. | Reusable data structures and algorithms need user generics; interfaces define boundaries between modules; type aliases name complex types. | Set 2 for function types in interfaces; otherwise independent | **in plan** (2027-01-01) — Phase 1 implementation done; Phase 2 review and dev measurement next; [active plan and measured cost](patch-plan.md) |
| 4 | Numbers and text: decimal numbers (`Float`), math helpers, character and text helpers | `Int` is the only number type. Decimal points are syntax errors; task notes say there is no `Float`, `NaN`, or `Infinity`. Text helpers do not cover character classes or scalar code points. | Data and validation programs need decimals and basic text checks. | None | Candidate |
| 5 | Error values and early exit: a standard result type and a propagation operator | `fail` takes a `String` message and ends the program path. Tagged unions can model a result by hand, but there is no standard result type or early-exit operator. | Programs need typed recoverable errors next to `fail` and `T | Null`; this builds on `match` and unions. | Sets 1 and 3 (narrowing and generic result types) | Candidate |
| 6 | Concurrency and services: tasks or threads, shared-state rules, HTTP servers | v0 is single-threaded. `http` makes one client request per call; `net` is a TCP client only; context lists threads and servers as absent. | Larger programs need parallel work and server endpoints. This set changes the memory and effects model, so it comes after the single-thread language core sets. | Sets 2-5 and a memory and effects design | Candidate |

## Cost estimates

Costs below are planning estimates, last checked 2027-01-01; set 1 measured values and the Phase 2 result are recorded in the [archived G1 plan](../archive/plans/2027-01-01-g1-core-syntax-set.md#cost-checks-growth-gate); set 2 measured values and the Phase 2 result are in the [archived G2 plan](../archive/plans/2027-01-01-g2-functions-and-closures.md#phase-2-result-2027-01-01); and set 3 has measured Phase 1 values in the [active G3 plan](patch-plan.md#cost-checks-growth-gate) (Phase 1 done 2027-01-01; Phase 2 decision pending). Reference cost is the extra reference text under the CI estimate `ceil(chars / 3.4)` plus any stdlib lines. Compiler code is the rough size of source plus focused tests, in lines. Current frozen v0 reference size, the token gate, and headroom are in the counts ledger [kriv/spec/counts.md](../../kriv/spec/counts.md); dev effect is in [dev-results.md](dev-results.md).

| Order | Set | Reference tokens (estimate) | Compiler code (estimate) | Basis |
| --- | --- | --- | --- | --- |
| 1 | Core syntax set | About +250 estimated tokens (about +840 characters) over the compressed v0 wording. Frozen v0 size and gate headroom are in the [counts ledger](../../kriv/spec/counts.md), so the set fits the gate only with wording cuts; the locked [v1 reference draft](v1-reference-draft.md) fits the four forms inside the gate. | About 1,100–1,600 lines changed in the lexer, AST, parser, checker, formatter, and codegen; plus about 34 focused v1 tests and four new error rows (null forms). | Reference values come from the locked [v1 reference draft](v1-reference-draft.md). This row keeps the pre-plan estimate; Phase 1 measured values for this set are recorded in the [archived G1 plan](../archive/plans/2027-01-01-g1-core-syntax-set.md#cost-checks-growth-gate) (873 hand-written compiler changed lines and 36 v1 tests, 2027-01-01; compiler cost was re-measured in the plan). Phase 2 kept the set: mean final pass 89.3%, mean one-try 76.0% on the three dev repeats ([dev-results.md](dev-results.md#g1-core-syntax-set-phase-2-2027-01-01)). |
| 2 | Functions and closures | Measured in the [archived G2 plan](../archive/plans/2027-01-01-g2-functions-and-closures.md#plan-review-and-phase-1-result-2027-01-01): +853 characters and +250 estimated tokens over the kept G1 v1 reference (7,643 characters, 1,183 words, 2,248 estimated tokens by `ceil(chars / 3.4)`; `cl100k_base` 2,250, `o200k_base` 2,254); plus four stdlib lines (526 characters added: 522 text characters plus four line breaks). The plan raises the v1-only reference budget to 2,250 estimated tokens (7,650 characters); the word limit stays. | Measured Phase 1 (2027-01-01): 4,695 hand-written lines added or changed, including 46 focused tests in `kriv/compiler/tests/v1_functions.rs` and the `v1-functions` example; generated files excluded. | Largest type and runtime change. The C backend had no function values before this set, so codegen and the runtime carry much of the cost. Phase 2 kept the set: mean final pass 80.0%, mean one-try 66.7% on the three dev repeats ([dev-results.md](dev-results.md#g2-functions-and-closures-phase-2-2027-01-01)). |
| 3 | Generics, interfaces, aliases | Measured Phase 1 (2027-01-01) in the [active G3 plan](patch-plan.md#cost-checks-growth-gate): +1,525 characters and +449 estimated tokens over the kept G2 v1 reference (9,168 characters, 1,413 words, 2,697 estimated tokens by `ceil(chars / 3.4)`; `cl100k_base` 2,659, `o200k_base` 2,666); the v1-only reference budget is 2,700 estimated tokens (9,180 characters); the word limit and v0 budget stay. | Measured Phase 1 (2027-01-01): 6,621 hand-written lines added or changed, including 48 focused tests in `kriv/compiler/tests/v1_generics.rs` and the `v1-generics` example; generated files excluded. | Largest type change after functions: generic inference, interface conformance, alias cycles, and monomorphization touch the checker and codegen. Monomorphization expands code, so compile time and binary size also grow; the plan caps each declaration at 64 instances (`KRV-E360`). Phase 1 done (2027-01-01); Phase 2 design review and dev measurement pending. |
| 4 | Numbers and text | About +75–135 estimated tokens (about +250–450 characters); plus stdlib lines for math, `Float` conversion and formatting, and text helpers. | About 700–1,300 lines: `Float` literals and numeric typing, C codegen and runtime formatting, JSON number rules, math and character helpers, tests. | Needs a decimal design choice first (binary double or decimal), plus JSON and `Int` boundary rules. Mostly local to the lexer, checker, runtime, and stdlib tables. |
| 5 | Error values and early exit | About +55–105 estimated tokens (about +180–350 characters); plus 1–3 stdlib lines for a result type. | About 400–800 lines: propagation operator in the parser and checker, return-path and effect rules, codegen, error rows, formatter, tests. | Smallest set. It reuses `match`, unions, and narrowing; a generic result type waits for Set 3. |
| 6 | Concurrency and services | About +150–300 estimated tokens (about +500–1,000 characters); plus stdlib lines for tasks and server endpoints. | About 2,000–4,000+ lines across the compiler, runtime, and fakes: task or thread model, shared-state and effect rules, server APIs, deterministic test fakes, codegen, tests. | Wide estimate. This set changes the runtime and test isolation model, so it needs a memory and effects design before sizing. |

## Growth gate

A growth set is accepted when all of these hold:

1. **Exact spec delta.** Grammar, types, evaluation order, formatter output, error rows, and scope limits are written before code.
2. **Tests pass.** Positive, negative, evaluation-order, formatter idempotence, and exact error-set tests pass, with the required checks from the active route.
3. **Example program.** At least one example program in the repository uses the set and passes its tests.
4. **Cost fits.** The reference with the set stays inside its token gate, and the plan names the compiler code and new error rows the set adds.
5. **Design review.** A reviewer confirms the set keeps the Kriv strengths above and adds no form without a job.
6. **No clear regression.** The dev measurement at the fixed setting shows mean final pass in the baseline range or better. Every new stable-pass failure has a found cause and a fix. A flat one-try rate does not block a keep.

A set that fails gets fixed or reverted. A rejected set is archived with its plan and reports like any other rejected plan. The numeric bars and run plan for a stage stay in the active plan; the performance keep rule stays in the [archived v1 plan](../archive/plans/2027-01-01-v1-syntax-familiarity.md#stage-goal-and-gates).

## Not in the order yet

Measured low value in the v1 Phase 3 audit: C-style `for`, destructuring, `switch`, `const`, operator aliases (`&&`, `||`, `!`, `===`, `!==`, `++`, `+=`/`-=`), template strings, and unchecked `as` casts. The audit found 0-2 first-draft task-runs for these forms and kept them out ([dev-results.md](dev-results.md#v1-phase-3-adaptation-audit-2026-12-25)). Add one only with new evidence and a place in this list. No arrow functions were found in real solutions, so closures are in the list for completeness, not for a measured cost.

## Keeping this doc true

- This doc owns the growth list, order, growth gate, and planning cost estimates. It does not own measured spec counts or dev numbers; link [counts.md](../../kriv/spec/counts.md) and [dev-results.md](dev-results.md).
- Update a set's status when a plan accepts, reorders, or drops it. Add a plan link when a set moves to `in plan`.
- Replace an estimate with measured numbers in the plan that starts the set; keep this table as the planning view and update the "last checked" date.
- Do not edit archived plans or old records to match.
