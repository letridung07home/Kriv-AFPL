# Project progress

Working start page for project state. The change loop, checklists, and templates are in the [development guide](../development/README.md). All dev run numbers and analysis are in [dev-results.md](dev-results.md); the reports they link to are in [bench/results/README.md](../../bench/results/README.md).

## Current state

- **Stage:** M5 complete (2026-12-22), merged in `main` at `d2f6fa0` (PR #14).
- **Plan:** no active plan; see [patch-plan.md](patch-plan.md).
- **Language:** frozen v0 rules and `fix`/`no-fix` facts: [context.md](context.md); current counts: [kriv/spec/counts.md](../../kriv/spec/counts.md).
- **After M5:** one diagnostic is kept (`KRV-E344`, `while`); the E007 narrow fix (`KRV-E343`) and the E319 `Json`/`null` fix (`KRV-E345`) are rejected; the error-detail feedback change is rejected and reverted. Results: [dev-results.md](dev-results.md); plans: [archive index](../archive/plans/README.md).
- **Agent setup:** AI agents start at [AGENTS.md](../../AGENTS.md), which routes by change type; domain terms are in [GLOSSARY.md](../../GLOSSARY.md). Run every required local check with `node check.mjs`, or one change route with `node check.mjs <route>`; the route, step, and table source is [routes.mjs](../development/routes.mjs). CI ([spec.yml](../../.github/workflows/spec.yml)) runs [the spec and doc checks](../../kriv/spec/verify.mjs) on every push and PR; [ci.yml](../../.github/workflows/ci.yml) runs `node check.mjs` on code paths. Agent needs and open gaps: [development guide](../development/README.md#agent-development-needs).

## Files in this folder

| File | What it holds | When to update |
| --- | --- | --- |
| [context.md](context.md) | Stable context: goal, rules, target rule, settings, commands, file map, and terms. | When a rule, setting, or main path changes. |
| [dev-results.md](dev-results.md) | The one place for dev run numbers and analysis: baselines, round causes, top classes, and every experiment table. | After each dev run. |
| [patch-plan.md](patch-plan.md) | Active patch plan status (none open), why no fix is active, and the archive link. | When a plan starts, changes, or finishes. |
| [progress-log.md](progress-log.md) | Dated log, newest first: done, checks, decisions, next. | After each work block. |

## Next steps

1. No active plan: choose a non-fix direction (for example a clearer reference or examples) or a repeat dev run; add a plan in [patch-plan.md](patch-plan.md) first.
2. Follow the target and keep rules in [context.md](context.md#rules-for-new-fixes); log every dev run in [dev-results.md](dev-results.md).
3. Re-run held-out once after dev improves.
4. Keep rejected work as the archive and experiment-branch record: E007 on `experiment/e007-narrow-fix`; do not add `KRV-E345`; do not retry the error-detail change.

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
