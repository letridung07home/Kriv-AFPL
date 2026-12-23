# Project progress

This folder is the working start page for project state and dev progress. For the step-by-step change loop, checklists, and templates, start at the [development guide](../development/README.md). Update this page and [progress-log.md](progress-log.md) after each work block. Raw reports stay in `bench/results/`; this folder links to them.

## Current state

- **Stage:** M5 complete (2026-12-22). The M5 close-out is merged in `main` at `d2f6fa0` (PR #14).
- **Agent setup:** AI agents start at [AGENTS.md](../../AGENTS.md) and run every required local check with `node check.mjs`. CI ([spec.yml](../../.github/workflows/spec.yml)) runs spec checks on every push and PR; [ci.yml](../../.github/workflows/ci.yml) runs `node check.mjs` on code paths. Agent needs and open gaps: [development guide](../development/README.md#agent-development-needs).
- **E007 narrow fix experiment:** `KRV-E343` was implemented and tested on the pushed `experiment/e007-narrow-fix` branch (`e3138c1`). Its dev run failed the keep rule: one-try was 60.0% (15/25), but final pass fell to 84.0% (21/25) with 3 new failures. It is not kept; this branch has no E343 code, fixtures, or catalog entry. The experiment branch holds the code, fixtures, and report as the record.
- **while diagnostic:** `KRV-E344` is kept as a no-fix error with loop recovery (88 codes: 73 compile, 17 `fix`, 56 `no-fix`). Dev run at the M5 setting: one-try 60.0% (15/25), final pass 96.0% (24/25), first draft 32.0% (8/25), mean fix rounds 1.36, fix success 55.9% (19/34). No check had `while is not declared` (baseline 33 errors), `KRV-E344` cleared after one edit in all 9 tasks that hit it, E007 cost fell 5.5 to 4.7, and E101 cost fell 4.1 to 1.6. `http-create-order` and `json-patch-apply` recovered; `eval-expr` is a new failure. No held-out run; full results are in [dev-results.md](dev-results.md).
- **E319 plan rejected:** the planned `KRV-E345` (`Json` compared with literal `null`) is not added. Its narrow scope has zero dev hits: all dev E319 rounds are `Int` vs `Null` or `String | Null` vs `String`. The one held-out hit is one round in `http-list-items`, which still passes in 4 rounds. The plan and evidence are archived in [2026-12-23-e319-json-null.md](../archive/plans/2026-12-23-e319-json-null.md).
- **Error detail plan rejected:** showing the stored `reason` plus `found` and `needed` in Kriv compile feedback was implemented and tested at the M5 setting. Dev run: one-try 76.0% (19/25), final pass 88.0% (22/25), first draft 44.0% (11/25), mean fix rounds 1.16, fix success 44.8% (13/29). Compared with the kept `while` diagnostic run: mean rounds fell 1.36 to 1.16, `KRV-E324` fell 4.4 to 1.4 and `KRV-E319` 2.7 to 1.3, but three tasks newly failed (`http-create-order`, `json-patch-apply`, `mini-interpreter`), final pass fell 96.0% (24/25) to 88.0% (22/25), and `KRV-E007` rose 4.7 to 5.7 and `KRV-E303` 3.1 to 4.8; `eval-expr` recovered. The keep rule failed, so the compiler, harness, spec, test, and preamble edits are reverted. Held-out was not run. The report pair is kept in `bench/results/`; the plan and result are archived in [2026-12-23-error-detail.md](../archive/plans/2026-12-23-error-detail.md). No active patch plan is open: [patch-plan.md](patch-plan.md).
- **Next step:** no active plan. Pick the next direction: another non-fix option (for example a clearer reference or examples), or a repeat dev run to measure variance. Add a new plan in [patch-plan.md](patch-plan.md) before any fix or diagnostic.
- **Dev baseline:** TypeScript one-try 96.0% (24/25), Kriv one-try 56.0% (14/25); final pass 96.0% vs 92.0%; mean fix rounds 0.32 vs 1.36. Kriv no-fix: one-try 56.0% (14/25), final pass 88.0% (22/25), mean fix rounds 1.60.
- **Held-out baseline:** TypeScript one-try and final pass 100.0% (25/25); Kriv one-try 88.0% (22/25) and final pass 96.0% (24/25), mean fix rounds 0.56. Kriv failed `business-days` at the limit.

## Files in this folder

| File | What it holds | When to update |
| --- | --- | --- |
| [context.md](context.md) | Stable context: goal, rules, settings, commands, file map, and terms. | When a rule, setting, or main path changes. |
| [dev-results.md](dev-results.md) | Dev baseline table, round causes, top classes, fix, diagnostic, and non-fix experiment results. | After each dev run. |
| [patch-plan.md](patch-plan.md) | Active patch plan status (none open), why no fix is active, and links to archived plans. | When a plan starts, changes, or finishes. |
| [progress-log.md](progress-log.md) | Dated log, newest first: done, checks, decisions, next. | After each work block. |

## Next steps

1. Keep the rejected E007 work on `experiment/e007-narrow-fix`; do not merge it.
2. Keep `KRV-E344` as the `while` diagnostic; do not run held-out for it (no fix class, one new dev failure, net final pass +1 task).
3. Do not add `KRV-E345`; the E319 plan is rejected and archived. No safe narrow fix remains in the top dev classes.
4. Do not retry the error-detail change; it is rejected and archived. Choose the next direction (a clearer reference, examples, or a repeat dev run to measure variance). Add a new plan in [patch-plan.md](patch-plan.md) before any new fix.
5. Re-run held-out once after dev improves.
6. Apply the keep, held-out, and stop rules in [context.md](context.md); log each dev run in [dev-results.md](dev-results.md).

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
