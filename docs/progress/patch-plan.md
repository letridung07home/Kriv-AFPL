# Active plan: M6 — measure reliably, then cut translation errors

Status: active (2026-12-23). Phase 0 is next. This block is docs-only: no compiler, spec, fixture, harness, task, or benchmark change has started.

Finished and rejected work stays in the [archive index](../archive/plans/README.md): while diagnostic (done), E007 narrow fix (rejected), E319 Json/null fix (rejected), and error detail (rejected). Do not add `KRV-E343` or `KRV-E345`, and do not retry the error-detail change without a new plan. Dev numbers and decisions for each run are in [dev-results.md](dev-results.md).

## Why this stage

The latest kept dev run is `while-diagnostic-hy4-flash-nothinking` in [dev-results.md](dev-results.md). Most fix rounds are compile errors without a safe patch. `KRV-E007` is the top class, and many of its errors are cascades from TypeScript forms such as `as`, `=>`, and statement `match` arms with `return` or `fail`. Nullable checks (`KRV-E324`), missing return paths (`KRV-E303`), and incomplete `match` coverage (`KRV-E313`) also cost rounds.

The safe-fix path has not moved the main number. Offered patches appeared in very few rounds, and the E007 narrow fix, the E319 narrow fix, and the error-detail change were not kept. The rules for new fixes are still in [context.md](context.md#rules-for-new-fixes).

M5 also left measurement gaps. There is one model and one run per condition. The dev set is small enough that one task is a large part of the score. First-draft passes move between runs. TypeScript has reached the ceiling on held-out, so that set cannot show a further gap. The Kriv reference is at the token gate.

This stage does two things in order: make the measurement stable enough to trust a gain, then reduce the compile-error cascades caused by TypeScript forms. It does not add safe fix classes, language features, or a new backend.

## Stage goal and gates

Goal: cut avoidable compile rounds caused by TypeScript syntax habits, and show that the gain holds across runs and models, with v0 otherwise frozen.

Proposed end gates (confirm or adjust in this file after the Phase 0 baseline):

- **Dev:** mean one-try rate across three repeat runs at least 76.0%; final pass at least 96.0% in each run; no new task failures.
- **Held-out v2:** Kriv one-try at least 92.0% and final pass at least 96.0%, with TypeScript below its ceiling so the set can measure a gap.
- **Keep rule:** keep a compiler or reference change only after its own dev run at the fixed setting shows fewer rounds, higher one-try, and no new failures. Repeat a promising result before keeping it. Run held-out once after dev improves.

## Phase 0 — Establish a repeatable baseline (planned, next)

Goal: measure run variance and generalization before changing compiler behavior.

- **Repeat the baseline.** Run the current compiler and reference on the dev set three times at the M5 setting: hosted `hy4-flash`, thinking off, concurrency 4, fresh chat per task, and 4 fix rounds. Use new report names, work directories, and run IDs each time. Repeat the TypeScript baseline when budget allows.
- **Add one second model or setting.** Pick one different model or reasoning setting and run both languages on the dev set with the same protocol. Record the exact model, reasoning effort, concurrency, fix rounds, and no-fix mode in [context.md](context.md#benchmark-setting) before the first run. Do not change it during the stage.
- **Build a harder held-out v2 set.** Lock a new held-out set where TypeScript does not hit the ceiling. Use the same task layout, test rules, and Kriv translation rules. Keep the current held-out set and its reports as history. Scope the new suite path, harness support, and task budget before work starts.
- **Check reference sync.** Add a repo check that the body of `bench/reference/kriv.md` matches [reference.md](../../kriv/spec/reference.md) plus [stdlib.md](../../kriv/spec/stdlib.md). Run it before new benchmark runs.
- **Record the baseline.** Add the repeat results to [dev-results.md](dev-results.md), then update this file and [README.md](README.md) with the measured variance and final gates.

## Phase 1 — TypeScript-form diagnostics and recovery (planned, gated after Phase 0)

Goal: stop one TypeScript form from producing a long `KRV-E007` cascade. Each experiment is a `no-fix` diagnostic, not a safe fix class. Do one experiment at a time. Each needs a scoped entry here, an exact message and `found`/`needed` text, recovery tests with exact error sets, the full local checks, and a dev run at the fixed setting. Follow [workflow.md](../development/workflow.md) and checklist B in [checklists.md](../development/checklists.md#b-no-fix-diagnostic-state-no-fix).

### 1. Arrow functions and `as` casts (`=>`, `as`) — planned, not started

- **Problem:** the latest kept dev logs show `expected newline, found as`, `expected ')', found as`, `expected '{', found as`, and `expected newline, found =>`. These start long `KRV-E007` cascades in several tasks.
- **Change:** add clear `no-fix` diagnostics for these two TypeScript forms, with parser recovery at the expression or statement boundary so later code still parses. Assign the next free error codes when this experiment is scoped.
- **Scope limits:** only arrow functions and `as` casts. v0 still has no closures or casts. Other syntax errors stay in `KRV-E007`.
- **Tests:** exact error set, nested expressions, top-level and in-function use, wrapped lines, and later declarations that must still parse.
- **Dev run:** compare `KRV-E007` cost, new class cost, new failures, and recovered tasks with the Phase 0 baseline.

### 2. Statement `match` arm forms — planned, after experiment 1

- **Problem:** the latest kept dev logs show `expected expression, found return`, `fail`, and `if` in statement `match` arms. One arm can start an `E007` cascade through the rest of the function.
- **Change:** add a clear `no-fix` diagnostic and recovery for these arms. Do not reuse the rejected `KRV-E343` patch.
- **Scope limits:** statement `match` arms only; value-position matches keep their current rules. Run this experiment only if the class still costs rounds after experiment 1.

Further TypeScript forms, such as the reserved word `from` in field or parameter names, are candidates only after these experiments and only if the logs still show them at the top of round cost.

## Phase 2 — Compact TypeScript-to-Kriv guidance (conditional, not started)

Add a short TypeScript-to-Kriv idiom guide only if Phase 1 leaves a large compile cost and the data shows that guidance is the blocker. The reference is at its token gate, so any new text needs cuts to stay inside the budget. Update the measured token counts, `bench/reference/kriv.md`, and the new sync check together. Do not retry the general error-detail change without a new plan.

## Phase 3 — Confirm and decide (planned)

- After dev improves under the stage gates, run held-out v2 once and test the second model.
- **If the gap closes and holds:** finish M6, archive this plan, keep v0, and define the next stage.
- **If the gap persists or diagnostics do not move the numbers:** stop micro-fixes and plan v1 changes around syntax familiarity and adaptation from the evidence. Do not change frozen v0 to fit the benchmark.

## Scope limits

- No new safe fix classes unless a new plan finds a truly mechanical rule. Existing rejected work stays rejected.
- No new language features, runtime behavior, backend, or build-speed work.
- Do not tune to held-out, held-out v2, or a task by name.
- Keep raw runs out of git and keep secrets out of files. New runs get new names.
- Current facts such as spec counts stay in [kriv/spec/counts.md](../../kriv/spec/counts.md); link there instead of copying them.

## First work block

1. Start Phase 0: lock the repeat-baseline protocol, the second model or setting, and the held-out v2 scope.
2. Add the reference sync check, then run the repeats and record the variance.
3. Scope the arrow/`as` diagnostic in this file before any compiler edit, then start it on a fresh branch.
