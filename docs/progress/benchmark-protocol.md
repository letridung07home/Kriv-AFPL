# Benchmark setting and protocol

Moved from [context.md](context.md) on 2026-12-24; the setting and the locked M6 Phase 0 protocol are unchanged. Current state: [README.md](README.md).

## Benchmark setting

All kept runs use the fixed setting:

- hosted `hy4-flash`, thinking off: `KRIV_BENCH_REASONING_EFFORT=none`;
- concurrency 4, a fresh chat per task, and 4 fix rounds (5 checks), fix patches offered;
- dev set: TypeScript, Kriv, and Kriv no-fix runs;
- held-out set: one TypeScript run and one Kriv run (history after M6 Phase 0);
- held-out v2 set: one TypeScript ceiling check, then after the dev gates pass one Kriv and one TypeScript run.

The harness enforces the setting for hosted runs: `KRIV_BENCH_MODEL` must be `hy4-flash` (the default when unset) and `KRIV_BENCH_REASONING_EFFORT` must be `none` (the default when unset). Any other value stops the run before it starts, because another model or thinking setting can change results and increase cost. `OPENAI_MODEL` is ignored. There is no second model or second setting.

The no-fix run removes the offered fix patch from compile feedback (`--no-fix`), so fix-class errors count as `compile-error-no-fix`. A resume must use the same model, reasoning effort, concurrency, and no-fix mode. Full details: [m5-report.md](../archive/m5-report.md) and [m5-decisions.md](../archive/m5-decisions.md).

### M6 Phase 0 protocol (locked 2026-12-23)

- **Dev repeat baseline:** three repeat runs per language on the dev set at the fixed setting: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered. Each run gets a new report name, work directory, and run ID: `repeat1-kriv-hy4-flash-nothinking`, `repeat2-kriv-hy4-flash-nothinking`, `repeat3-kriv-hy4-flash-nothinking` (run IDs `kriv-dev-repeat<N>-hy4-flash-nothinking`), and `repeat1-typescript-hy4-flash-nothinking` through `repeat3-typescript-hy4-flash-nothinking` (run IDs `typescript-dev-repeat<N>-hy4-flash-nothinking`).
- **Held-out v2:** new suite directory `bench/tasks/heldout-v2/` with 12 tasks (the task budget; see [counts.md](../../kriv/spec/counts.md)). It uses the same 9-file task layout, test rules, and [Kriv translation rules](../../bench/translation.md) as held-out. The older held-out set and its reports stay as history. A TypeScript ceiling run at the fixed setting must show below-ceiling results before the task list is locked and frozen; the ceiling check uses report name and run ID `typescript-heldout-v2-hy4-flash-nothinking`. After dev improves, run held-out v2 once per language with a new report name, work directory, and run ID: `kriv-heldout-v2-hy4-flash-nothinking` for Kriv and `typescript-heldout-v2-confirm-hy4-flash-nothinking` for TypeScript (the ceiling check already holds the `typescript-heldout-v2-hy4-flash-nothinking` name).
- **Reference sync:** `node kriv/spec/verify.mjs` checks that the body of `bench/reference/kriv.md`, from `# Kriv v0 reference` to the end, equals `kriv/spec/reference.md` plus a blank line and `kriv/spec/stdlib.md`. Run it before new benchmark runs.
- **Stage gates:** the v1 gates and keep rule are in the [archived v1 plan](../archive/plans/2027-01-01-v1-syntax-familiarity.md#stage-goal-and-gates), and the locked experiments are in [v1-experiments.md](v1-experiments.md); the kept G1, G2, G3, and G4 growth plans and their bars are in the [archived G1 plan](../archive/plans/2027-01-01-g1-core-syntax-set.md#phase-2-result-2027-01-01), the [archived G2 plan](../archive/plans/2027-01-01-g2-functions-and-closures.md#phase-2-result-2027-01-01), the [archived G3 plan](../archive/plans/2027-01-01-g3-generics-interfaces-and-aliases.md#phase-2-result-2027-01-01), the [archived G4 plan](../archive/plans/2027-01-01-g4-numbers-and-text.md#phase-2-result-2027-01-01), and the [archived G5 plan](../archive/plans/2027-01-02-g5-error-values-and-early-exit.md#phase-2-result-2027-01-02); the active plan is the G6 concurrency and services growth plan in [patch-plan.md](patch-plan.md) (Phase 0 draft, 2027-01-02; no G6 dev run yet); the M6 baseline variance is in the [archived M6 plan](../archive/plans/2026-12-24-m6-translation-errors.md#stage-goal-and-gates).

**Phase 0 outcome:** the held-out v2 TypeScript ceiling check got 11/12 one-try and final pass, below both ceilings, so the task list is locked and frozen. Numbers: [dev-results.md](dev-results.md#m6-phase-0-repeat-baseline-2026-12-23). M6 is complete; its archived plan holds the Phase 3 decision: [2026-12-24-m6-translation-errors.md](../archive/plans/2026-12-24-m6-translation-errors.md).
