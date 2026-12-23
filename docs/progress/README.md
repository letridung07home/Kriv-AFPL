# Project progress

Working start page for project state. The change loop, checklists, and templates are in the [development guide](../development/README.md). All dev run numbers and analysis are in [dev-results.md](dev-results.md); the reports they link to are grouped by stage and phase in [bench/results/README.md](../../bench/results/README.md).

## Current state

- **Stage:** M5 complete (2026-12-22), merged in `main` at `d2f6fa0` (PR #14). M6 is active (2026-12-23): measure first, then cut translation errors. Phase 0 is complete and Phase 1 is next. M6 has not changed compiler behavior yet.
- **Plan:** active M6 plan in [patch-plan.md](patch-plan.md). Phase 0 (repeat baseline, reference sync, held-out v2) is done; Phase 1 (arrow/`as` diagnostic) is next.
- **M6 Phase 0 baseline:** three Kriv dev repeats: one-try 61.3% mean (range 60.0–64.0%), final pass 90.7% (88.0–92.0%). Three TypeScript repeats: one-try 90.7% (88.0–96.0%), final pass 97.3% (96.0–100.0%). Held-out v2 is locked: TypeScript got 11/12 one-try and 11/12 final pass, below both ceilings. Final gates: dev mean one-try at least 76.0% and mean final pass at least 96.0% across three repeats, no run below 92.0%, no stable-pass task failure; held-out v2 Kriv at least 11/12 on one-try and final pass; keep rule needs two independent dev runs above the baseline mean. The harness allows only `hy4-flash` with thinking off; any other model or thinking value stops the run. Variance, class costs, and gate details: [dev-results.md](dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) and [patch-plan.md](patch-plan.md#stage-goal-and-gates).
- **Language:** frozen v0 rules and `fix`/`no-fix` facts: [context.md](context.md); current counts: [kriv/spec/counts.md](../../kriv/spec/counts.md).
- **After M5:** one diagnostic is kept (`KRV-E344`, `while`); the E007 narrow fix (`KRV-E343`) and the E319 `Json`/`null` fix (`KRV-E345`) are rejected; the error-detail feedback change is rejected and reverted. Results: [dev-results.md](dev-results.md); plans: [archive index](../archive/plans/README.md).
- **Agent setup:** AI agents start at [AGENTS.md](../../AGENTS.md), which routes by change type; domain terms are in [GLOSSARY.md](../../GLOSSARY.md). Run every required local check with `node check.mjs`, or one change route with `node check.mjs <route>`; the route, step, and table source is [routes.mjs](../development/routes.mjs). CI ([spec.yml](../../.github/workflows/spec.yml)) runs [the spec and doc checks](../../kriv/spec/verify.mjs) on pushes to `main` and pull requests; [ci.yml](../../.github/workflows/ci.yml) runs `node check.mjs` on code paths. Agent needs and open gaps: [development guide](../development/README.md#agent-development-needs).

## Files in this folder

| File | What it holds | When to update |
| --- | --- | --- |
| [context.md](context.md) | Stable context: goal, rules, target rule, settings, commands, file map, and terms. | When a rule, setting, or main path changes. |
| [dev-results.md](dev-results.md) | The one place for dev run numbers and analysis: baselines, round causes, top classes, and every experiment table. | After each dev run. |
| [patch-plan.md](patch-plan.md) | Active M6 plan: phases, scope, gates, and links to the archive and results. | When a phase starts, changes, or finishes. |
| [progress-log.md](progress-log.md) | Dated log, newest first: done, checks, decisions, next. | After each work block. |

## Next steps

1. **Phase 1:** scope the first TypeScript-form diagnostic experiment (arrow functions and `as` casts) in [patch-plan.md](patch-plan.md) before any compiler edit, then test it on dev at the fixed setting and compare with the Phase 0 repeat baseline.
2. Follow the keep rule and final gates in [patch-plan.md](patch-plan.md#stage-goal-and-gates): two independent dev runs must each beat the repeat baseline mean without failing a stable-pass task. Log every dev run in [dev-results.md](dev-results.md). Do not add new safe-fix classes or retry rejected work without a new plan.
3. After dev improves, run held-out v2 once per language, then decide whether v0 is ready or v1 work is needed. Keep held-out v2 locked; do not tune to it.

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
