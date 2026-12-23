# Active plan: M6 — measure reliably, then cut translation errors

Status: active (2026-12-23). Phase 0 is complete. Phase 1 is next and has not started. No compiler, spec, or fixture behavior has changed. M6 has changed docs, checks, task sets, benchmark reports, and one harness guard: hosted benchmark runs now enforce the fixed setting.

Finished and rejected work stays in the [archive index](../archive/plans/README.md): while diagnostic (done), E007 narrow fix (rejected), E319 Json/null fix (rejected), and error detail (rejected). Do not add `KRV-E343` or `KRV-E345`, and do not retry the error-detail change without a new plan. Dev numbers and decisions for each run are in [dev-results.md](dev-results.md).

## Why this stage

The M6 baseline is the 3-repeat mean in [dev-results.md](dev-results.md#m6-phase-0-repeat-baseline-2026-12-23): Kriv one-try 61.3% (15.3/25) and final pass 90.7% (22.7/25); TypeScript one-try 90.7% (22.7/25) and final pass 97.3% (24.3/25). Kriv first-draft passes are 37.3% (9.3/25) against 82.7% (20.7/25) for TypeScript. Most Kriv fix rounds are compile errors without a safe patch: 84.8% of Kriv fix rounds in the repeats are `compile-error-no-fix`. `KRV-E007` is the top class (mean cost 5.8), and many of its errors are cascades from TypeScript forms such as `as`, `=>`, and statement `match` arms with `return` or `fail`. Nullable checks (`KRV-E324`, mean 4.3), missing return paths (`KRV-E303`, 4.2), and incomplete `match` coverage (`KRV-E313`, 2.4) also cost rounds.

The safe-fix path has not moved the main number. Offered patches appeared in very few rounds, and the E007 narrow fix, the E319 narrow fix, and the error-detail change were not kept. The rules for new fixes are still in [context.md](context.md#rules-for-new-fixes).

M5 left measurement gaps: one model and one run per condition, a small dev set, moving first-draft passes, TypeScript at the ceiling on held-out, and the Kriv reference at the token gate. Phase 0 closed the measurement gaps: three repeats per language, a reference sync check, and a locked 12-task held-out v2 set where TypeScript is below its ceiling (one-try 11/12, final pass 11/12). The harness allows only `hy4-flash` with thinking off, so the gates measure runs on that one model.

This stage does two things in order: make the measurement stable enough to trust a gain, then reduce the compile-error cascades caused by TypeScript forms. It does not add safe fix classes, language features, or a new backend.

## Stage goal and gates

Goal: cut avoidable compile rounds caused by TypeScript syntax habits, and show that the gain holds across runs, with v0 otherwise frozen.

Final gates (set 2026-12-23 from the Phase 0 baseline; measured variance in [dev-results.md](dev-results.md#measured-variance)):

- **Dev:** three repeat runs at the fixed setting with mean one-try rate at least 76.0% (19/25), against the 61.3% baseline (range 60.0–64.0%); mean final pass at least 96.0% (24/25), against the 90.7% baseline (range 88.0–92.0%), and no gate run below 92.0% (23/25); none of the 21 stable-pass tasks (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`) may fail in a gate run.
- **Held-out v2 (12 tasks):** Kriv one-try at least 11/12 (91.7%) and final pass at least 11/12 (91.7%), matching the TypeScript ceiling-check run while TypeScript stays below both ceilings. The proposal asked for one-try at least 92.0% and final pass at least 96.0%; on 12 tasks, 96.0% needs 12/12. Because TypeScript's ceiling check got 11/12 on both measures, a 12/12 final-pass gate would demand a perfect Kriv run. The final-pass bar is deliberately set to 11/12 to match the TypeScript ceiling check and close the one-try gap; this is a recalibration for the 12-task set, not a unit conversion.
- **Keep rule:** keep a compiler or reference change only after two independent dev runs at the fixed setting each show fewer target-class rounds and a higher one-try rate than the 3-repeat baseline mean (15.3/25), with none of the 21 stable-pass tasks failing. Repeat a promising result before keeping it; one run is one sample. Run held-out v2 once per language after dev improves. If a change is rejected, revert it and record the run; do not retry rejected work without a new plan.

## Phase 0 — Establish a repeatable baseline (done, 2026-12-23)

Settings, names, and the locked protocol are in [context.md](context.md#benchmark-setting). Numbers and variance are in [dev-results.md](dev-results.md#m6-phase-0-repeat-baseline-2026-12-23).

- **Repeat baseline (done).** Three Kriv repeats (`repeat1/2/3-kriv-hy4-flash-nothinking`) and three TypeScript repeats (`repeat1/2/3-typescript-hy4-flash-nothinking`) at the fixed setting, each with a new report name, work directory, and run ID. Kriv one-try 60.0%, 64.0%, 60.0% (mean 61.3%) and final pass 88.0%, 92.0%, 92.0% (mean 90.7%). TypeScript one-try 96.0%, 88.0%, 88.0% (mean 90.7%) and final pass 100.0%, 96.0%, 96.0% (mean 97.3%).
- **Fixed-setting enforcement (done, revision 2026-12-23).** `loadOpenAiConfig` in [agent-openai.ts](../../bench/harness/agent-openai.ts) now accepts only `KRIV_BENCH_MODEL=hy4-flash` (the default when unset) and `KRIV_BENCH_REASONING_EFFORT=none` (the default when unset); any other value stops the run before workspace setup or a request. `OPENAI_MODEL` is ignored. The earlier second-model dev runs (`kriv-dev-claude-haiku-5-5-nothinking`, `typescript-dev-claude-haiku-5-5-nothinking`) used a command-line override of the model before this rule; their report pairs were removed from `bench/results/` and they are not part of the protocol, results, or gates. See [progress-log.md](progress-log.md).
- **Held-out v2 (done, locked).** `bench/tasks/heldout-v2/<id>/` holds 12 tasks (the task budget): `cidr-aggregate`, `dag-critical-path`, `http-revalidate`, `ini-config-merge`, `json-schema-validate`, `log-report`, `rational-expression-eval`, `roman-calc`, `semver-range-match`, `shuffle-bag`, `unified-diff-apply`, and `weighted-interval-schedule`. Needs: 9 pure, 1 http, 1 fs, 1 random. Each task has 9 files and 8–10 matching test blocks in both languages, with the same layout, test rules, and Kriv translation rules as held-out. An initial `url-normalize` task was replaced by `cidr-aggregate` before the lock because the hosted endpoint returned a WAF 403 on its path-traversal examples.
  - Ceiling check `typescript-heldout-v2-hy4-flash-nothinking`: one-try 11/12 (91.7%), final pass 11/12 (91.7%), first draft 8/12 (66.7%), mean fix rounds 0.50; `unified-diff-apply` failed at the limit (3 rounds). TypeScript is below both ceilings, so the task list is frozen. The older held-out set stays as history.
  - Suite support: a held-out v2 row in the generated counts ledger, an entry in the spec-source counts, validation steps in [routes.mjs](../development/routes.mjs) and the generated checklist matrix, and commands in [bench/README.md](../../bench/README.md). TypeScript and Kriv validation pass 12/12.
- **Reference sync (done).** `node kriv/spec/verify.mjs` checks that the body of `bench/reference/kriv.md` equals [reference.md](../../kriv/spec/reference.md) plus a blank line and [stdlib.md](../../kriv/spec/stdlib.md), and that the bench preamble starts before the spec body. Generated counts and living docs are updated.
- **Record the baseline (done).** [dev-results.md](dev-results.md), [bench/results/README.md](../../bench/results/README.md), this file, and [README.md](README.md) hold the repeats, variance, held-out v2 check, and final gates.

## Phase 1 — TypeScript-form diagnostics and recovery (next, not started)

Goal: stop one TypeScript form from producing a long `KRV-E007` cascade. Each experiment is a `no-fix` diagnostic, not a safe fix class. Do one experiment at a time. Each needs a scoped entry here, an exact message and `found`/`needed` text, recovery tests with exact error sets, the full local checks, and a dev run at the fixed setting. Follow [workflow.md](../development/workflow.md) and checklist B in [checklists.md](../development/checklists.md#b-no-fix-diagnostic-state-no-fix).

### 1. Arrow functions and `as` casts (`=>`, `as`) — planned, not started

- **Problem:** the Phase 0 repeat logs show `expected newline, found as`, `expected ')', found as`, `expected '{', found as`, and `expected newline, found =>`. These start long `KRV-E007` cascades in several tasks.
- **Change:** add clear `no-fix` diagnostics for these two TypeScript forms, with parser recovery at the expression or statement boundary so later code still parses. Assign the next free error codes when this experiment is scoped.
- **Scope limits:** only arrow functions and `as` casts. v0 still has no closures or casts. Other syntax errors stay in `KRV-E007`.
- **Tests:** exact error set, nested expressions, top-level and in-function use, wrapped lines, and later declarations that must still parse.
- **Dev run:** compare `KRV-E007` cost, new class cost, new failures, and recovered tasks with the Phase 0 baseline (Kriv mean one-try 61.3%, `KRV-E007` mean cost 5.8).

### 2. Statement `match` arm forms — planned, after experiment 1

- **Problem:** the Phase 0 repeat logs show `expected expression, found return`, `fail`, and `if` in statement `match` arms. One arm can start an `E007` cascade through the rest of the function.
- **Change:** add a clear `no-fix` diagnostic and recovery for these arms. Do not reuse the rejected `KRV-E343` patch.
- **Scope limits:** statement `match` arms only; value-position matches keep their current rules. Run this experiment only if the class still costs rounds after experiment 1.

Further TypeScript forms, such as the reserved word `from` in field or parameter names, are candidates only after these experiments and only if the logs still show them at the top of round cost.

## Phase 2 — Compact TypeScript-to-Kriv guidance (conditional, not started)

Add a short TypeScript-to-Kriv idiom guide only if Phase 1 leaves a large compile cost and the data shows that guidance is the blocker. The reference is at its token gate, so any new text needs cuts to stay inside the budget. Update the measured token counts, `bench/reference/kriv.md`, and the sync check together. Do not retry the general error-detail change without a new plan.

## Phase 3 — Confirm and decide (planned)

- After dev improves under the stage gates, run held-out v2 once per language.
- **If the gap closes and holds:** finish M6, archive this plan, keep v0, and define the next stage.
- **If the gap persists or diagnostics do not move the numbers:** stop micro-fixes and plan v1 changes around syntax familiarity and adaptation from the evidence. Do not change frozen v0 to fit the benchmark.

## Scope limits

- No new safe fix classes unless a new plan finds a truly mechanical rule. Existing rejected work stays rejected.
- No new language features, runtime behavior, backend, or build-speed work.
- Do not tune to held-out, held-out v2, or a task by name. Held-out v2 is locked; do not edit its tasks, tests, or specs.
- Run hosted benchmarks only at the fixed setting. The harness rejects any model other than `hy4-flash` and any thinking setting other than `none`.
- Keep raw runs out of git and keep secrets out of files. New runs get new names.
- Current facts such as spec counts stay in [kriv/spec/counts.md](../../kriv/spec/counts.md); link there instead of copying them.

## Next work block

1. Scope Phase 1 experiment 1 (arrow functions and `as` casts) in this file before any compiler edit: exact codes and messages, `found`/`needed`, recovery boundary, and tests.
2. Implement it on a fresh branch, run `node check.mjs`, then run the dev set at the fixed setting with a new report name, work directory, and run ID.
3. Compare `KRV-E007` cost, new class cost, new failures, and recovered tasks with the Phase 0 repeat baseline; repeat the run before keeping the change.
