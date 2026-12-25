# Project progress

Working start page for project state. The change loop, file checklists, and check rules are in [workflow.md](../development/workflow.md); templates are in [templates.md](../development/templates.md). Current dev run numbers and analysis are in [dev-results.md](dev-results.md); the reports they link to are grouped by stage and phase in [bench/results/README.md](../../bench/results/README.md). The active plan is [patch-plan.md](patch-plan.md); the locked first-feature spec delta and file layout are in [v1-scope.md](v1-scope.md), with the other locked scope pages linked there, and locked experiments are in [v1-experiments.md](v1-experiments.md).

## Current state

- **Stage:** M5 complete (2026-12-22), merged in `main` at `d2f6fa0` (PR #14). M6 is complete (2026-12-24): Phase 0 built the repeat baseline and locked held-out v2; Phase 1 tested two TypeScript-form diagnostics and rejected both (`KRV-E346`/`KRV-E347`, `KRV-E348`; code reverted, codes retired); Phase 2 tested a compact TypeScript habits guide and rejected it (reverted). M6 Phase 3 is decided: dev is below the gates and no change was kept, so M6 closes under its fallback. M6 has not changed compiler or spec behavior. v1 Phase 0 is locked (2026-12-24): the first-feature spec delta and file layout are in [v1-scope.md](v1-scope.md), with evidence in [v1-evidence.md](v1-evidence.md), later features in [v1-later-features.md](v1-later-features.md), the reference draft in [v1-reference-draft.md](v1-reference-draft.md), and benchmark layout and Phases 3-4 in [v1-later-phases.md](v1-later-phases.md); experiments are in [v1-experiments.md](v1-experiments.md), and the short plan and gates are in [patch-plan.md](patch-plan.md). The v1 spec tree, generator, verifier, `kriv-v1` binary, tests, and harness `--kriv-v1` mode are built. All three Phase 1 experiments (`while`, bare statement `match` arms, `from` names; 2026-12-25) and the Phase 2 experiment (`?.`, `??`, `?:`; Experiment 4, 2026-12-25) were rejected under the keep rule and reverted; all four locked experiments are complete with no kept feature, the v1 scaffold stays, the v0 Phase 0 baseline stays current, and v0 stays frozen.
- **Plan:** active v1 plan in [patch-plan.md](patch-plan.md): syntax familiarity and adaptation. Phase 0 is locked (2026-12-24); Phase 1 is complete (2026-12-25): all three experiments (`while`, bare statement `match` arms, `from` names) were rejected under the keep rule and their deltas are reverted from the v1 files. Phase 2 Experiment 4 (`?.`, `??`, `?:`) was rejected under the keep rule and reverted; all four locked experiments are complete with no kept feature, the v0 baseline stays current, and Phase 3 from [v1-later-phases.md](v1-later-phases.md) is next. The finished M6 plan, including the Phase 3 decision, is archived at [2026-12-24-m6-translation-errors.md](../archive/plans/2026-12-24-m6-translation-errors.md). Held-out v2 was not run and stays locked.
- **M6 Phase 0 baseline:** three Kriv dev repeats: one-try 61.3% mean (range 60.0–64.0%), final pass 90.7% (88.0–92.0%). Three TypeScript repeats: one-try 90.7% (88.0–96.0%), final pass 97.3% (96.0–100.0%). Held-out v2 is locked: TypeScript got 11/12 one-try and 11/12 final pass, below both ceilings. Phase 1 averaged one-try 64.0% and final pass 85.0%; Phase 2 averaged one-try 66.0% and final pass 86.0%, below the dev gates (mean one-try at least 76.0%, mean final pass at least 96.0%). The v1 plan carries the same dev gates, held-out v2 gates, and revised keep rule; exact bars and the experiment rule are in [patch-plan.md](patch-plan.md#stage-goal-and-gates). The harness allows only `hy4-flash` with thinking off; any other model or thinking value stops the run. Variance and class costs: [dev-results.md](dev-results.md#m6-phase-0-repeat-baseline-2026-12-23).
- **Language:** frozen v0 rules and `fix`/`no-fix` facts: [context.md](context.md); current counts: [kriv/spec/counts.md](../../kriv/spec/counts.md). v1 changes use separate v1 files; no v1 feature is kept yet, so the v1 reference, catalog, and `kriv-v1` binary currently match v0 rules. v1 counts: [kriv/spec/v1/counts.md](../../kriv/spec/v1/counts.md). Do not edit v0 to fit the benchmark.
- **After M5 and M6:** one diagnostic is kept (`KRV-E344`, `while`); the E007 narrow fix (`KRV-E343`), the E319 `Json`/`null` fix (`KRV-E345`), the error-detail feedback change, the M6 Phase 1 diagnostics (`KRV-E346`/`KRV-E347`, `KRV-E348`), and the M6 Phase 2 TypeScript habits guide are rejected and reverted. M6 kept no change. Results: [dev-results.md](dev-results.md), [M6 Phase 1 diagnostic experiments](../archive/dev-results-m6.md#m6-phase-1-diagnostic-experiments-2026-12-23), and [M6 Phase 2 TypeScript habits guide](../archive/dev-results-m6.md#m6-phase-2-typescript-habits-guide-2026-12-24); plans: [archive index](../archive/plans/README.md).
- **v1 experiments:** all four locked experiments (`while`, bare statement `match` arms, `from` names in Phase 1; `?.`, `??`, `?:` in Phase 2) were rejected under the keep rule and reverted (2026-12-25); the v1 scaffold stays. Results: [dev-results.md](dev-results.md#v1-phase-1-while-experiment-rejected-2026-12-25) (through the Phase 2 section).
- **Agent setup:** AI agents start at [AGENTS.md](../../AGENTS.md), which routes by change type; domain terms are in [GLOSSARY.md](../../GLOSSARY.md). Run every required local check with `node check.mjs`, or one change route with `node check.mjs <route>`; the route check sets and steps are in [routes.mjs](../development/routes.mjs), and the loop, checklists, and check list are in [workflow.md](../development/workflow.md). CI ([spec.yml](../../.github/workflows/spec.yml)) runs [the spec and doc checks](../../kriv/spec/verify.mjs) on pushes to `main` and pull requests; [ci.yml](../../.github/workflows/ci.yml) runs `node check.mjs` on code paths. Agent needs and open gaps: [workflow.md](../development/workflow.md#agent-development-needs).

## Files in this folder

| File | What it holds | When to update |
| --- | --- | --- |
| [context.md](context.md) | Stable context: goal, frozen v0 language, terms, commands, and file map. | When a main path or frozen v0 context changes. |
| [fix-rules.md](fix-rules.md) | Rules for new v0 fixes: target rule, safe fixes, no-fix classes, fixtures, and generated files. | When a fix rule changes. |
| [benchmark-protocol.md](benchmark-protocol.md) | Fixed benchmark setting and the locked M6 Phase 0 protocol. | When the benchmark setting or protocol changes. |
| [dev-results.md](dev-results.md) | Current dev numbers and analysis: M6 Phase 0 baseline, held-out v2, and the rejected v1 experiments (`while`, bare statement `match` arms, `from` names, and Phase 2 null forms `?.`/`??`/`?:`). Older M5 baselines and post-M5 experiments: [dev-results-m5.md](../archive/dev-results-m5.md). Rejected M6 Phase 1 diagnostics and Phase 2 guide: [dev-results-m6.md](../archive/dev-results-m6.md). | After each dev run. |
| [patch-plan.md](patch-plan.md) | Active v1 plan (Phase 0 locked, all four experiments complete and rejected): status, gates and keep rule, Phase 1-2 outcomes, scope limits, and next work block. | When a phase or experiment starts, changes, or finishes. |
| [v1-scope.md](v1-scope.md) | Locked v1 spec delta for the first feature (`while`, rejected and reverted), shared v1 spec tests, and v1 file layout (moved from the plan; split 2026-12-24). | When the v1 scope changes. |
| [v1-evidence.md](v1-evidence.md) | Locked v1 evidence: why v1 (the M6 Phase 3 decision) and Phase 0 evidence. | When the v1 scope changes. |
| [v1-later-features.md](v1-later-features.md) | Locked later features 2-4: spec delta and planned changes. | When the v1 scope changes. |
| [v1-reference-draft.md](v1-reference-draft.md) | Locked v1 reference draft and token go/no-go. | When the v1 scope changes. |
| [v1-later-phases.md](v1-later-phases.md) | Locked v1 benchmark layout, Phase 3, and Phase 4. | When the v1 scope changes. |
| [v1-experiments.md](v1-experiments.md) | Locked v1 experiments: targets, run names, baselines, and baseline refresh rule (moved from the plan). | When an experiment is pre-registered or refreshed. |
| [progress-log.md](progress-log.md) | Dated log, newest first: done, checks, decisions, next. Older entries (2026-12-22 to 2026-12-23): [log archive](../archive/progress-log-2026-12.md). | After each work block. |

## Next steps

1. **M6 is closed:** Phase 3 decided under the fallback. Dev did not meet the gates (Phase 2 mean one-try 66.0%, final pass 86.0%; baseline 61.3% / 90.7% against gates 76.0% / 96.0%), the Phase 1 diagnostics and Phase 2 guide are rejected and reverted, and no change was kept. The M6 plan is archived at [2026-12-24-m6-translation-errors.md](../archive/plans/2026-12-24-m6-translation-errors.md). Do not retry the rejected diagnostics, guide, or v0 fixes without a new plan. Held-out v2 was not run.
2. **Next v1 work block: Phase 3 (adaptation audit and closures decision).** All four locked experiments are complete and rejected, and their deltas are reverted. Use the v1 dev results to decide what remains, following [v1-later-phases.md](v1-later-phases.md#phase-3-adaptation-audit-and-closures-decision-planned). The v0 Phase 0 baseline stays current and v0 stays frozen.
3. Keep held-out v2 locked; run it only after v1 dev meets the gates in [patch-plan.md](patch-plan.md#stage-goal-and-gates). Do not tune to it.

## Key links

- [Agent guide](../../AGENTS.md)
- [Glossary](../../GLOSSARY.md)
- [Development workflow](../development/workflow.md)
- [Archive index](../archive/README.md)
- [Archived plans](../archive/plans/README.md)
- [Archived M6 plan](../archive/plans/2026-12-24-m6-translation-errors.md)
- [M5 final short report](../archive/m5-report.md)
- [M5 decisions](../archive/m5-decisions.md)
- [Error catalog](../../kriv/spec/errors.md)
- [No-fix compile list](../../kriv/spec/no-fix.md)
- [Repair fixtures](../../kriv/spec/repairs/README.md)
- [Benchmark harness](../../bench/README.md)
- [Benchmark reports](../../bench/results/README.md)
