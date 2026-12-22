# Project progress

This folder is the working start page for project state and dev progress. Update this page and [progress-log.md](progress-log.md) after each work block. Raw reports stay in `bench/results/`; this folder links to them.

## Current state

- **Stage:** M5 complete (2026-12-22). The M5 close-out is merged in `main` at `d2f6fa0` (PR #14).
- **Next step:** more fixes for the top no-fix compile classes. The feasibility review found two narrow safe patches: the E007 statement match arm case and the E319 `Json`/`null` comparison case. The detail and fixture plan are in [patch-plan.md](patch-plan.md). No fix code is written yet.
- **Dev baseline:** TypeScript one-try 96.0% (24/25), Kriv one-try 56.0% (14/25); final pass 96.0% vs 92.0%; mean fix rounds 0.32 vs 1.36. Kriv no-fix: one-try 56.0% (14/25), final pass 88.0% (22/25), mean fix rounds 1.60.
- **Held-out baseline:** TypeScript one-try and final pass 100.0% (25/25); Kriv one-try 88.0% (22/25) and final pass 96.0% (24/25), mean fix rounds 0.56. Kriv failed `business-days` at the limit.

## Files in this folder

| File | What it holds | When to update |
| --- | --- | --- |
| [context.md](context.md) | Stable context: goal, rules, settings, commands, file map, and terms. | When a rule, setting, or main path changes. |
| [dev-results.md](dev-results.md) | Dev baseline table, round causes, top classes, and fix experiment rows. | After each dev run. |
| [patch-plan.md](patch-plan.md) | E007 and E319 feasibility review, fixture plan, implementation steps, and checks. | When a fix starts or finishes. |
| [progress-log.md](progress-log.md) | Dated log, newest first: done, checks, decisions, next. | After each work block. |

## Next steps

1. Add the E007 narrow fix and fixtures, then re-run the 25 dev tasks.
2. Add the E319 narrow fix and fixture, then re-run the 25 dev tasks.
3. Re-run held-out once after dev improves.
4. Apply the keep, held-out, and stop rules in [context.md](context.md); log each dev run in [dev-results.md](dev-results.md).

## Key links

- [M5 final short report](../m5-report.md)
- [M5 decisions](../m5-decisions.md)
- [Core plan](../core-plan.md)
- [Visual stage plan](../plan-visual.md)
- [Error catalog](../../kriv/spec/errors.md)
- [No-fix compile list](../../kriv/spec/no-fix.md)
- [Repair fixtures](../../kriv/spec/repairs/README.md)
- [Benchmark harness](../../bench/README.md)
- [Benchmark results](../../bench/results/README.md)
