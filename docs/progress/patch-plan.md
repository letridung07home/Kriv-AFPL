# Active plan: v1 — syntax familiarity and adaptation

Status: active draft (2026-12-24). Phase 0 (scope and lock the plan) is next. M6 is complete with no kept change and v0 is unchanged. No v1 code, spec, task, or benchmark change has started. This section is the current owner of the v1 gates and keep rule; the archived M6 plan is the historical record of the original rule.

M6 closed under its Phase 3 fallback. The M6 plan, including the Phase 3 decision and its evidence, is archived at [2026-12-24-m6-translation-errors.md](../archive/plans/2026-12-24-m6-translation-errors.md); earlier plans stay in the [archive index](../archive/plans/README.md). Do not retry the rejected M6 diagnostics, the TypeScript habits guide, the rejected v0 fixes, or error detail without a new plan. This plan is the new plan: it changes v1, not frozen v0.

## Why v1 — the M6 Phase 3 decision

The Phase 3 fallback applies: stop v0 micro-fixes and plan v1 around syntax familiarity and adaptation. The evidence:

- **The dev gates were not met.** The [Phase 0 baseline](dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) is Kriv one-try 61.3% (15.3/25), final pass 90.7% (22.7/25), first draft 37.3% (9.3/25), against TypeScript one-try 90.7% (22.7/25), final pass 97.3% (24.3/25), first draft 82.7% (20.7/25). The gates are dev mean one-try at least 76.0% (19/25) and mean final pass at least 96.0% (24/25). Phase 1 averaged one-try 64.0% and final pass 85.0% over four runs. [Phase 2](dev-results.md#m6-phase-2-typescript-habits-guide-2026-12-24) averaged one-try 66.0% (33/50) and final pass 86.0% (43/50) over two runs, with first draft 38.0% (19/50).
- **Both micro-fix approaches failed the keep rule.** The Phase 1 diagnostics (`KRV-E346`/`KRV-E347` arrow/`as`, `KRV-E348` statement `match` arms) and the Phase 2 guide were rejected and reverted. Phase 2 cut mean `KRV-E007` cost to 3.13 against 5.8 and removed `?` errors, but final pass fell and `KRV-T001` cost rose to 8.4 against 2.7. No change was kept, so M6 did not change compiler or spec behavior.
- **The gap starts at the first draft.** Across the nine Kriv dev reports (three Phase 0 repeats, four Phase 1 runs, two Phase 2 runs), 134 of 225 task-runs missed the first draft; 123 of those 134 misses were `compile-error-no-fix`. The top primary classes were `KRV-E344` (47), `KRV-E007` (45), `KRV-E332` (9), `KRV-E324` (7), `KRV-E001` (7), `KRV-T001` (5), `KRV-E319` (4), and `KRV-E348` (4); six other task-runs had other primary classes. In the Phase 0 repeats alone, 47 of 75 first drafts missed: `KRV-E344` (18), `KRV-E007` (17), `KRV-E324` (3), `KRV-E332` (3), `KRV-E001` (3), `KRV-E319` (2), and `KRV-T001` (1).
- **Familiar forms are the main first-draft blockers.** `KRV-E344` (`while`) appears in 57 of 225 task-runs across the nine reports, and `while` was in 7–8 of the 25 dev tasks in each Phase 0 repeat. Before Phase 2, the seven reports had 76 `?` errors (`KRV-E001`), 55 `from` name errors (`KRV-E007`), and 106 errors from statement `match` arm keywords (`return`, `fail`, `if`). Statement `match` arms hit 10 task-runs in Phase 1; `expected newline, found =>` and `expected newline, found as` messages (116 and 46 in the seven reports) overstate those forms: the Phase 1 `KRV-E346` diagnostic found only leftover match-arm cascades, and `KRV-E347` cleared after one edit in its three task hits.
- **Nullable and type-rule adaptation also costs rounds.** Phase 0 mean costs are `KRV-E324` nullable checks 4.3, `KRV-E303` missing returns 4.2, `KRV-E319` nullable compares 2.8, and `KRV-E313` match coverage 2.4. Across the nine reports these classes appear in 27, 60, 22, and 47 task-runs. `KRV-E332` (`sort` not available on `[[Int]]`) is the primary first-draft error in 9 task-runs, all in one task. The reference is at the token gate, and Phase 2 showed that more prose does not close the gap (see [counts.md](../../kriv/spec/counts.md)).

**Decision:** v1 changes the language forms agents write first and the rules they must adapt to, then measures each change with the keep rule. It does not add v0 micro-fixes, docs, or diagnostics to compensate for unfamiliar syntax.

## Stage goal and gates

This section owns the current v1 gates and keep rule. The [archived M6 plan](../archive/plans/2026-12-24-m6-translation-errors.md#stage-goal-and-gates) keeps the historical M6 copy.

Goal: raise the first-draft and one-try rates by accepting the familiar TypeScript forms that cause top first-draft errors and by adapting Kriv rules where the data shows an avoidable cost. Keep the Kriv strengths: explicit Bool conditions and no truthiness, explicit `T | Null`, exhaustive `match`, `needs` effects, deterministic tests, structured errors, and one formatter. v1 accepts the forms below as language features; it does not weaken type or effect rules.

Final gates (the M6 gates, kept so v1 is measured against the same bar):

- **Dev:** three repeat runs at the fixed setting with mean one-try at least 76.0% (19/25) against the 61.3% v0 baseline (range 60.0–64.0%); mean final pass at least 96.0% (24/25) against the 90.7% v0 baseline (range 88.0–92.0%); no gate run below 92.0% (23/25); no stable-pass task failure. Stable-pass tasks are the 21 dev tasks that passed all three Phase 0 repeats (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`).
- **Held-out v2 (12 tasks):** v1 one-try at least 11/12 and final pass at least 11/12, matching the TypeScript ceiling check. Run once per language after the dev gates pass. Held-out v2 stays locked; its task notes include v0-only wording (for example `unified-diff-apply` says Kriv has no `while` loops), so record that caveat and do not edit the suite.
- **Keep rule for each v1 feature (carried from M6, 2026-12-24; see the [archived M6 bars](../archive/plans/2026-12-24-m6-translation-errors.md#stage-goal-and-gates)):** test one feature at a time and pre-register its target class, minimum one-try lift L in tasks per run (integer at least 1; do not change it after a run), and run plan: **sequential** (run 1 and run 2, with a third tie-breaker run if they split) or **three-run pooled** from the start. For a lift L, the single-run one-try bar is rounded up from the baseline single-run mean plus L (17/25 for L = 1 on the 15.33/25 v0 baseline). A single run passes only with its target-class cost below the baseline mean, one-try at least that bar, final pass at least 23/25 (92.0%), and no stable-pass task failure. Sequential plans keep if both runs pass, reject if neither passes, and use the third run only on a split. Pooled three-run bars (75 task-runs) are: mean target-class cost below the baseline mean; pooled one-try at least the baseline pooled count plus 3L (49/75 for L = 1 on the 46/75 v0 baseline); pooled final pass not below the baseline pooled count (68/75 = 90.7%); and no stable-pass task fails in two or more runs. Do not add, drop, or swap runs after seeing results. The first feature uses the v0 Phase 0 repeat baseline; after each kept feature, record a new three-repeat v1 baseline with new report names and use it for the next feature, recomputing the bars by the same rule before run 1. Reject and revert any feature that fails the keep rule; do not retry it without a new plan.
- **Run protocol:** fixed setting only: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, `fix` patches offered. Each run gets a new report name, work directory, and run ID. Use new folders under `bench/results/v1/` for v1 reports; raw runs stay in `bench/runs/`. Do not run held-out v2 to choose or tune a feature.

## Phase 0 — Scope and lock the v1 plan (next, planning docs only)

Goal: turn this draft into a locked scope and measurement plan before any code, spec, task, or dev run. Phase 0 changes planning docs only: it does not create v1 compiler, spec/reference, catalog, task, or count files.

1. **Confirm the evidence.** Recompute the form and task counts from the nine Kriv dev reports and list the root cause for each proposed feature. Keep the order below unless the recomputation changes it. Do not use held-out v2 to choose features.
2. **Draft the v1 spec delta and check the token budget.** For each accepted feature, record the proposed v1 grammar, types, evaluation order, formatter output, error-code changes, and tests in a spec-delta section of this plan or a linked planning document; do not edit or create implementation spec, catalog, counts, or compiler files yet. Before locking scope, draft the concise reference text with these additions and run a go/no-go check against the 2,000-token gate. Name the wording cuts; if the text cannot fit without dropping required rules, defer or drop a feature before any code. Do not raise the gate silently. Phase 0 also decides the separate v1 file layout for the implementation phase; frozen v0 files stay unchanged.
3. **Lock the v1 benchmark layout.** Use the same 25 dev tasks and the same tests. Audit Kriv task notes that state v0-only limits (`from_path`, "no `while` loops", and similar) and decide whether the implementation phase needs a v1 copy of dev task notes or a v1 reference only. Never add task-specific hints or change tests. Record the locked v1 dev task layout before the first v1 run; do not edit task files in Phase 0. Held-out v2 stays locked and is never edited.
4. **Lock each experiment.** Before a feature's first run, record in this plan its target class, minimum L, run plan, baseline, report names, work directories, run IDs, and results folder under `bench/results/v1/`. No feature starts without that entry.

## Phase 1 — Familiar syntax with the largest first-draft cost (planned)

Goal: accept the forms that most often stop first drafts, one experiment at a time.

### 1. `while` loops (planned; first experiment)

- **Problem:** `KRV-E344` is the top primary first-draft class: 18 of the 47 first drafts that missed in the Phase 0 repeats (in 7–8 tasks per repeat), and 47 of the 134 misses across the nine reports. The kept diagnostic gives clear recovery and clears after one edit, but it still forces an edit on every task that starts with `while`.
- **v1 change:** accept `while <condition> { ... }` beside `for`. The condition must be Bool; `break` and `continue` apply as in `for`; return paths and `needs` propagation follow the same rules as `for`. Remove `KRV-E344` from the v1 catalog; a non-Bool condition uses the normal v1 condition error. Formatter output is fixed in the v1 spec.
- **Scope limits:** no `do ... while`, no C-style `for`, no truthiness. v0 keeps `KRV-E344` and v0 behavior unchanged.
- **Tests:** compiler check, type, return-path, `break`/`continue`, nested loops, effects, formatter idempotence, exact error sets, and v1 task validation.
- **Experiment:** target class `KRV-E344` (Phase 0 mean cost 4.1; removed in v1). Put the pre-registered L, run plan, and names in Phase 0; keep only on a keep-rule pass.

### 2. Bare statement `match` arms (planned)

- **Problem:** statement `match` arms that start with `return`, `fail`, or `if` caused 106 `KRV-E007` errors in the seven reports before Phase 2. The Phase 1 `KRV-E348` diagnostic hit 10 task-runs across two runs and cleared after one edit in all five tasks of run 1; run 2 failed the keep rule on final pass and stable tasks. A v1 language rule saves the round instead of only explaining it.
- **v1 change:** in a statement `match`, an arm may be an expression, a block, or a statement starting with `return`, `fail`, or `if` (including `else`). Parse it as a block arm so the checker and return-path analysis see it; allow an optional trailing comma on the same line. Later arms and declarations must still parse. Value-position matches keep their rules. Formatter output has one canonical form in the v1 spec.
- **Scope limits:** no statement arms in value position; no new error code; `KRV-E348` is not reused. v0 keeps its rules.
- **Tests:** `return` with and without a value and trailing comma, `fail`, `if`/`else`, nested blocks, later arms and declarations, a value-position match that still errors, and formatter idempotence.
- **Experiment:** target class `KRV-E007` statement-arm messages (Phase 0 overall mean cost 5.8). Put the exact target measure, L, and run plan in Phase 0.

### 3. `from` as a field, parameter, or local name (planned)

- **Problem:** `from` is reserved only for `import ... from`, but agents use it as a normal name. The seven reports before Phase 2 had 61 `found from` errors, including 55 from `expected expression, found from` and `expected variable name, found from`, and 12 of 225 task-runs across the nine reports hit this form. Two dev task notes already rename fields around v0's keyword rule (`from_path`, `source`/`target`).
- **v1 change:** make `from` a contextual keyword. It stays a keyword in an import clause (`import { ... } from "..."`). In v1 it is allowed as a struct field name, parameter name, and local variable name, including struct literal fields and field access. Top-level declaration names stay reserved in this change. The formatter prints it as written.
- **Scope limits:** no change to import syntax, top-level names, or other keywords; v0 lexer and catalog stay unchanged.
- **Tests:** imports still parse; field declaration/access, struct literal `from:`, parameter named `from`, local named `from`, shadowing, malformed import recovery, and formatter.
- **Experiment:** target class `KRV-E007` `from` name messages. Put the exact target measure, L, and run plan in Phase 0.

## Phase 2 — Familiar nullable and conditional forms (planned)

Goal: let agents write TypeScript-style null handling and conditionals while keeping explicit `T | Null` and no truthiness.

### 4. `?.`, `??`, and `?:` (planned)

- **Problem:** `?` is not a Kriv character. The seven reports before Phase 2 had 76 `KRV-E001` `unexpected character ?` errors, often starting an `KRV-E007` cascade. Nullable handling also costs rounds: `KRV-E324` has Phase 0 mean cost 4.3 (27 task-runs across the nine reports) and `KRV-E319` 2.8 (22 task-runs); 7 first drafts failed on `KRV-E324` and 7 on `KRV-E001`. Phase 2's one guide sentence removed `?` errors, but the guide failed the keep rule, so the syntax belongs in the language rather than the prose.
- **v1 change:**
  - `?.` postfix safe access on a nullable base: field access, index access, and built-in stdlib method calls. Evaluate the base once; when it is `null`, skip the access and yield `null`; the result is `T | Null`. Chains are allowed.
  - `??` null-coalescing: evaluate the left once; if it is not `null`, return it; otherwise evaluate and return the right. It applies to Kriv `T | Null` and `null`, not to `Json.Null` (a present JSON null is a value).
  - `?:` conditional expression: `condition ? then_expr : else_expr`. The condition must be Bool (no truthiness); only the chosen branch is evaluated; branch types must match or fit one expected type, with no implicit conversion.
  - Precedence and formatting are fixed in the v1 reference. No truthiness or implicit conversions are added.
- **Scope limits:** no `??=`, optional chaining assignment, optional calls, async/promises, or null-safe access on `Json` variants; no weakening of explicit null checks.
- **Tests:** type rules and nullable results, short-circuit evaluation, chained access, precedence, no evaluation of skipped branches, `Json.Null` stays distinct from `null`, wrong condition/branch-type errors, and formatter idempotence.
- **Experiment:** target class `KRV-E324` nullable checks (Phase 0 mean cost 4.3); `KRV-E001` and `KRV-E319` are secondary measures. Put the exact target measure, L, and run plan in Phase 0.

## Phase 3 — Adaptation audit and closures decision (planned)

Goal: after Phases 1-2, use v1 dev results to decide what remains, instead of adding syntax from raw counts.

- **Arrow functions and closures — decide from root causes.** Raw `=>` messages (116 in the seven reports before Phase 2) overstate closure need: the Phase 1 `KRV-E346` diagnostic hit two tasks in run 1, both leftover statement `match` arm cascades, found no genuine arrow function, and did not appear in run 2. After Phases 1-2, measure root `=>` uses in v1 first drafts. Add arrow functions/closures only if genuine closure need is a top first-draft or round cost. If it is, scope the whole change (function values and closures, effects in function types, memory and cycles, codegen/runtime, formatter, tests) and test it with the keep rule; if not, record "no closures in v1." Do not add partial closure syntax.
- **Unchecked `as` casts — keep out.** Raw `as` messages were frequent, but the Phase 1 `KRV-E347` diagnostic hit three task-runs total and cleared after one edit. An unchecked assertion weakens explicit types and structured errors. Keep `match` and narrowing; revisit only if v1 logs show a top cost that checked conversion cannot express.
- **Library adaptation — check `KRV-E332`.** `sort` is not available on `[[Int]]`; it was the primary first-draft error in 9 task-runs across the nine reports, all in one task, at cost 1.0 per repeat. After Phases 1-2, decide whether v1 needs a familiar list helper or a clearer adaptation rule. A comparator-based sort needs function values, so it depends on the closures decision; do not add a one-task special case.
- **Other TypeScript forms — measure first.** C-style `for`, destructuring, `switch`, `const`, operator aliases (`&&`, `||`, `!`, `===`, `!==`, `++`, `+=`), and template strings were named in the rejected Phase 2 guide, but M6 did not isolate their cost. Count root uses in v1 logs; add a form only with a named target class, a pre-registered experiment, and a keep-rule pass. Do not add an alias layer without data.
- **Remaining type-rule costs.** Check the remaining first-draft primary classes and class costs after Phases 1-2: `KRV-E303` missing return paths (Phase 0 mean 4.2; 60 task-runs across the nine reports), `KRV-E313` match coverage (2.4; 47), and any remaining `KRV-E324`, `KRV-E319`, or `KRV-T001` cost. For each, decide: a v1 language adaptation, a concise rule already in the v1 reference, or a deliberate Kriv rule to keep. Do not add implicit returns or defaults, truthiness, weak null checks, or more docs/diagnostics as a substitute. Do not retry M6 Phase 1 diagnostics, the Phase 2 guide, error detail, or rejected v0 fixes without a new plan. If `KRV-T001` dominates after syntax errors fall (it rose to 8.4 in Phase 2), record it as the next separate problem.
- **Task adaptation check.** Phase 0 locks the v1 task layout. In Phase 3, check whether remaining Kriv task translations (for example interface tasks that use capabilities and fields renamed around `from`) cause measured first-draft errors. Record the finding; do not edit tests, add task-specific hints, or change locked held-out v2.

## Phase 4 — Confirm v1 and close (planned)

- After all accepted phases: update the v1 spec, reference, generated tables, and counts; run the full local checks and v1 task validation while keeping v0 checks intact.
- Run the v1 dev baseline: three repeats at the fixed setting with new names in `bench/results/v1/`, and record them in a new v1 section of [dev-results.md](dev-results.md). Apply the final gates above against the v0 baseline (61.3% one-try, 90.7% final pass) and TypeScript (90.7% one-try, 97.3% final pass).
- If the dev gates fail: do not run held-out v2. Stop and decide from the data: drop or revert the feature that lost final pass or broke stable-pass tasks, or start a new plan. Do not tune to held-out v2.
- If the dev gates pass: run held-out v2 once per language with new report names, keeping the locked suite unchanged. Gate: v1 one-try at least 11/12 and final pass at least 11/12. If it fails, record it and stop; do not tune to held-out v2.
- If held-out v2 passes: freeze v1, update the owner docs and generated counts for v1, archive this plan, and keep frozen v0 records unchanged.

## Scope limits

- v0 stays frozen: do not edit v0 spec, reference, catalog, fixtures, v0 task files, or kept reports to fit the benchmark. v1 changes live in v1 files and v1 branches.
- No new safe fixes, v0 diagnostics, or reference guidance in this plan. M6 rejected work stays rejected and reverted.
- Do not weaken explicit bool conditions, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, or structured errors.
- Do not tune to dev task names or held-out v2. The held-out v2 set stays locked and is used only in Phase 4 after the dev gates pass.
- Fixed setting only; no second model or thinking setting. Raw runs stay out of git; keep secrets out of files.
- Current counts live in [kriv/spec/counts.md](../../kriv/spec/counts.md); link there instead of copying spec counts.

## Next work block

1. **M6 is closed.** Phase 3 decision: the dev gates were not met, both Phase 1 diagnostics and the Phase 2 guide were rejected and reverted, and no change was kept. The M6 plan is archived in [2026-12-24-m6-translation-errors.md](../archive/plans/2026-12-24-m6-translation-errors.md). Held-out v2 was not run and stays locked.
2. **Start v1 Phase 0.** Confirm the evidence counts, draft the v1 spec delta and reference-budget go/no-go in this plan, lock the planned v1 dev task layout, and pre-register the `while` experiment (target class, minimum L, run plan, names, baseline). No v1 code, spec, task, or dev run starts before that entry is locked.
3. **Keep the boundary.** Do not reopen M6 micro-fixes or change frozen v0. Any new v1 feature needs its own pre-registered experiment and keep-rule decision.
