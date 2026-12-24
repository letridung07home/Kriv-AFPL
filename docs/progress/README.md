# Project progress

Working start page for project state. The change loop, checklists, and templates are in the [development guide](../development/README.md). All dev run numbers and analysis are in [dev-results.md](dev-results.md); the reports they link to are grouped by stage and phase in [bench/results/README.md](../../bench/results/README.md).

## Current state

- **Stage:** M5 complete (2026-12-22), merged in `main` at `d2f6fa0` (PR #14). M6 is active (2026-12-23): measure first, then cut translation errors. Phase 0 is complete. Phase 1 is complete (2026-12-23): both TypeScript-form diagnostics (`KRV-E346`/`KRV-E347` arrow functions and `as` casts, and `KRV-E348` statement `match` arms) were tested on dev and rejected; both code changes are reverted and the codes are retired. Phase 2 is complete (2026-12-24): the compact TypeScript habits guide was tested on dev and rejected; the guide, token measurements, bench reference, and sync check are reverted. M6 has not changed compiler or spec behavior.
- **Plan:** active M6 plan in [patch-plan.md](patch-plan.md). Phase 0 (repeat baseline, reference sync, held-out v2) is done; Phase 1 (arrow/`as` and statement `match` arm diagnostics) is done with both experiments rejected; Phase 2 (compact TypeScript habits guide) is done and rejected. Phase 3 is the next decision.
- **M6 Phase 0 baseline:** three Kriv dev repeats: one-try 61.3% mean (range 60.0–64.0%), final pass 90.7% (88.0–92.0%). Three TypeScript repeats: one-try 90.7% (88.0–96.0%), final pass 97.3% (96.0–100.0%). Held-out v2 is locked: TypeScript got 11/12 one-try and 11/12 final pass, below both ceilings. Final gates: dev mean one-try at least 76.0% and mean final pass at least 96.0% across three repeats, no run below 92.0%, no stable-pass task failure; held-out v2 Kriv at least 11/12 on one-try and final pass; keep rule (revised 2026-12-24) uses pooled runs, a pre-registered one-try lift, a final-pass guardrail, and a stable-pass failure limit across runs; see [patch-plan.md](patch-plan.md#stage-goal-and-gates) for the exact bars. The harness allows only `hy4-flash` with thinking off; any other model or thinking value stops the run. Variance, class costs, and gate details: [dev-results.md](dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) and [patch-plan.md](patch-plan.md#stage-goal-and-gates).
- **Language:** frozen v0 rules and `fix`/`no-fix` facts: [context.md](context.md); current counts: [kriv/spec/counts.md](../../kriv/spec/counts.md).
- **After M5 and M6 Phases 1-2:** one diagnostic is kept (`KRV-E344`, `while`); the E007 narrow fix (`KRV-E343`), the E319 `Json`/`null` fix (`KRV-E345`), the error-detail feedback change, the M6 Phase 1 diagnostics (`KRV-E346`/`KRV-E347`, `KRV-E348`), and the M6 Phase 2 TypeScript habits guide are rejected and reverted. Results: [dev-results.md](dev-results.md), [M6 Phase 1 diagnostic experiments](dev-results.md#m6-phase-1-diagnostic-experiments-2026-12-23), and [M6 Phase 2 TypeScript habits guide](dev-results.md#m6-phase-2-typescript-habits-guide-2026-12-24); plans: [archive index](../archive/plans/README.md).
- **Agent setup:** AI agents start at [AGENTS.md](../../AGENTS.md), which routes by change type; domain terms are in [GLOSSARY.md](../../GLOSSARY.md). Run every required local check with `node check.mjs`, or one change route with `node check.mjs <route>`; the route, step, and table source is [routes.mjs](../development/routes.mjs). CI ([spec.yml](../../.github/workflows/spec.yml)) runs [the spec and doc checks](../../kriv/spec/verify.mjs) on pushes to `main` and pull requests; [ci.yml](../../.github/workflows/ci.yml) runs `node check.mjs` on code paths. Agent needs and open gaps: [development guide](../development/README.md#agent-development-needs).

## Files in this folder

| File | What it holds | When to update |
| --- | --- | --- |
| [context.md](context.md) | Stable context: goal, rules, target rule, settings, commands, file map, and terms. | When a rule, setting, or main path changes. |
| [dev-results.md](dev-results.md) | The one place for dev run numbers and analysis: baselines, round causes, top classes, and every experiment table. | After each dev run. |
| [patch-plan.md](patch-plan.md) | Active M6 plan: phases, scope, gates, and links to the archive and results. | When a phase starts, changes, or finishes. |
| [progress-log.md](progress-log.md) | Dated log, newest first: done, checks, decisions, next. | After each work block. |

## Next steps

1. **Phase 1 is complete:** both diagnostics were tested at the fixed setting and rejected; the code is reverted and `KRV-E346`, `KRV-E347`, and `KRV-E348` are retired. Details: [dev-results.md](dev-results.md#m6-phase-1-diagnostic-experiments-2026-12-23) and [patch-plan.md](patch-plan.md). Do not retry them without a new plan. The keep rule was revised on 2026-12-24 for future changes only; `KRV-E348` stays rejected and reverted.
2. **Next decision (Phase 3):** Phase 2 guidance is complete and rejected. The dev gates were not met (Phase 2 mean one-try 66.0%, mean final pass 86.0%; baseline mean 61.3% / 90.7% against gates 76.0% / 96.0%), so per [patch-plan.md](patch-plan.md) the fallback is to stop micro-fixes and plan v1 changes around syntax familiarity and adaptation from the evidence. Do not retry the rejected diagnostics or the guide without a new plan. Any new experiment must pre-register its target class, minimum one-try lift, and run plan before its first run.
3. Keep held-out v2 locked; run it only after a dev gain meets the stage gates in [patch-plan.md](patch-plan.md#stage-goal-and-gates). Do not tune to it.

## Key links

- [Agent guide](../../AGENTS.md)
- [Glossary](../../GLOSSARY.md)
- [Development workflow](../development/README.md)
- [Archived plans](../archive/plans/README.md)
- [M5 final short report](../m5-report.md)
- [M5 decisions](../m5-decisions.md)
- [Core plan](../core-plan.md)
- [Visual stage plan](../plan-visual.md)
- [Error catalog](../../kriv/spec/errors.md)
- [No-fix compile list](../../kriv/spec/no-fix.md)
- [Repair fixtures](../../kriv/spec/repairs/README.md)
- [Benchmark harness](../../bench/README.md)
- [Benchmark reports](../../bench/results/README.md)
