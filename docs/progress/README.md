# Project progress

This folder is the working start page for project state and dev progress. For the step-by-step change loop, checklists, and templates, start at the [development guide](../development/README.md). Update this page and [progress-log.md](progress-log.md) after each work block. Raw reports stay in `bench/results/`; this folder links to them.

## Current state

- **Stage:** M5 complete (2026-12-22). The M5 close-out is merged in `main` at `d2f6fa0` (PR #14).
- **Agent setup:** AI agents start at [AGENTS.md](../../AGENTS.md) and run every required local check with `node check.mjs`. CI ([spec.yml](../../.github/workflows/spec.yml)) runs spec checks on every push and PR; [ci.yml](../../.github/workflows/ci.yml) runs `node check.mjs` on code paths. Agent needs and open gaps: [development guide](../development/README.md#agent-development-needs).
- **E007 narrow fix experiment:** `KRV-E343` was implemented and tested on the pushed `experiment/e007-narrow-fix` branch (`e3138c1`). Its dev run failed the keep rule: one-try was 60.0% (15/25), but final pass fell to 84.0% (21/25) with 3 new failures. It is not kept; this branch has no E343 code, fixtures, or catalog entry. The experiment branch holds the code, fixtures, and report as the record.
- **while diagnostic:** `KRV-E344` is kept as a no-fix error with loop recovery (88 codes: 73 compile, 17 `fix`, 56 `no-fix`). Dev run at the M5 setting: one-try 60.0% (15/25), final pass 96.0% (24/25), first draft 32.0% (8/25), mean fix rounds 1.36, fix success 55.9% (19/34). No check had `while is not declared` (baseline 33 errors), `KRV-E344` cleared after one edit in all 9 tasks that hit it, E007 cost fell 5.5 to 4.7, and E101 cost fell 4.1 to 1.6. `http-create-order` and `json-patch-apply` recovered; `eval-expr` is a new failure. No held-out run; full results are in [dev-results.md](dev-results.md).
- **Next step:** reassess the E319 `Json`/`null` comparison plan (dev cost 0.5, held-out 1.0) before work, because it is not a top dev class; its planned class is `KRV-E345` (fixture 20 later). Inspect the remaining top classes (`KRV-E007` 4.7, `KRV-E324` 4.4, `KRV-E303` 3.1, `KRV-T001` 3.0, `KRV-E319` 2.7) for a safe narrow fix. The detail and fixture plan are in [patch-plan.md](patch-plan.md).
- **Dev baseline:** TypeScript one-try 96.0% (24/25), Kriv one-try 56.0% (14/25); final pass 96.0% vs 92.0%; mean fix rounds 0.32 vs 1.36. Kriv no-fix: one-try 56.0% (14/25), final pass 88.0% (22/25), mean fix rounds 1.60.
- **Held-out baseline:** TypeScript one-try and final pass 100.0% (25/25); Kriv one-try 88.0% (22/25) and final pass 96.0% (24/25), mean fix rounds 0.56. Kriv failed `business-days` at the limit.

## Files in this folder

| File | What it holds | When to update |
| --- | --- | --- |
| [context.md](context.md) | Stable context: goal, rules, settings, commands, file map, and terms. | When a rule, setting, or main path changes. |
| [dev-results.md](dev-results.md) | Dev baseline table, round causes, top classes, fix experiment rows, and diagnostic experiment results. | After each dev run. |
| [patch-plan.md](patch-plan.md) | Active E319 plan, feasibility review, fixture plan, implementation steps, and links to archived plans. | When a fix starts or finishes. |
| [progress-log.md](progress-log.md) | Dated log, newest first: done, checks, decisions, next. | After each work block. |

## Next steps

1. Keep the rejected E007 work on `experiment/e007-narrow-fix`; do not merge it.
2. Keep `KRV-E344` as the `while` diagnostic; do not run held-out for it (no fix class, one new dev failure, net final pass +1 task).
3. Reassess E319 (dev cost 0.5, held-out 1.0) before adding `KRV-E345`; it is not a top dev class. Inspect the remaining top classes for a safe narrow fix; run the 25 dev tasks after each fix.
4. Re-run held-out once after dev improves.
5. Apply the keep, held-out, and stop rules in [context.md](context.md); log each dev run in [dev-results.md](dev-results.md).

## Key links

- [Agent guide](../../AGENTS.md)
- [Spec checks CI](../../.github/workflows/spec.yml)
- [Rust and harness CI](../../.github/workflows/ci.yml)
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
- [Benchmark results](../../bench/results/README.md)
