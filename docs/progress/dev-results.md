# Dev results

The dev set has 25 tasks. All kept runs use hosted `hy4-flash`, thinking off (`KRIV_BENCH_REASONING_EFFORT=none`), concurrency 4, a fresh chat per task, and 4 fix rounds. This page is the one place for dev run numbers and analysis. Report files are listed in [bench/results/README.md](../../bench/results/README.md); plans and outcomes are in the [archive index](../archive/plans/README.md). See [context.md](context.md) for the rules and [m5-report.md](../m5-report.md) for the full M5 results.

## Baseline runs

| Run | Date | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| TypeScript baseline | 2026-12-22 | 96.0% (24/25) | 96.0% (24/25) | 80.0% (20/25) | 0.32 | 8 | 50.0% (4/8) | [baseline-typescript-hy4-flash-nothinking.md](../../bench/results/baseline-typescript-hy4-flash-nothinking.md) |
| Kriv baseline | 2026-12-22 | 56.0% (14/25) | 92.0% (23/25) | 40.0% (10/25) | 1.36 | 34 | 41.2% (14/34) | [baseline-kriv-hy4-flash-nothinking.md](../../bench/results/baseline-kriv-hy4-flash-nothinking.md) |
| Kriv no-fix comparison | 2026-12-22 | 56.0% (14/25) | 88.0% (22/25) | 32.0% (8/25) | 1.60 | 40 | 45.0% (18/40) | [baseline-kriv-hy4-flash-nothinking-nofix.md](../../bench/results/baseline-kriv-hy4-flash-nothinking-nofix.md) |

- Kriv failed two tasks at the limit with fix patches: `http-create-order` and `json-patch-apply`. With no-fix, it failed `http-create-order`, `mini-interpreter`, and `poker-eval`. TypeScript failed `json-patch-apply`.
- The no-fix comparison keeps one-try at 56.0% and lowers final pass by one task (92.0% to 88.0%). First-draft passes differ (10/25 vs 8/25), so run variance is as large as the gap. Full analysis: [m5-decisions.md](../m5-decisions.md).

## Round causes

| Cause | Kriv with fix patches | Kriv no-fix |
| --- | ---: | ---: |
| `compile-error-no-fix` | 24 (70.6%) | 31 (77.5%) |
| `test-failure` | 6 (17.6%) | 8 (20.0%) |
| `compile-error-with-fix` | 3 (8.8%) | 0 |
| `runtime-error` | 1 (2.9%) | 1 (2.5%) |

## Top dev error classes (Kriv with fix patches)

| Class | Causes | Shared round cost | Rounds primary | Occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 5.5 | 20 | 25 | 11 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 5.2 | 0 | 22 | 11 |
| `KRV-T001` | test-failure | 5.0 | 5 | 5 | 4 |
| `KRV-E101` | compile-error-no-fix, compile-error-with-fix | 4.1 | 0 | 20 | 10 |
| `KRV-E313` | compile-error-no-fix | 2.5 | 0 | 10 | 6 |
| `KRV-E324` | compile-error-no-fix | 2.0 | 2 | 7 | 2 |

The full class list and method notes are in [m5-decisions.md](../m5-decisions.md) and the [Kriv baseline report](../../bench/results/baseline-kriv-hy4-flash-nothinking.md).

## Fix experiments

One fix experiment has been tested. Add one row after each dev re-run at the same setting. Apply the keep rule in [context.md](context.md): keep a fix only if its class needs fewer rounds and one-try rises without new failures.

| Date | Commit | Change | One-try | Final pass | Mean fix rounds | Top classes (cost) | Decision | Notes |
| --- | --- | --- | ---: | ---: | ---: | --- | --- | --- |
| 2026-12-22 | — | M5 baseline (no new fix yet) | 56.0% (14/25) | 92.0% (23/25) | 1.36 | E007 5.5, E303 5.2, T001 5.0, E101 4.1, E313 2.5, E324 2.0 | baseline | [Kriv baseline report](../../bench/results/baseline-kriv-hy4-flash-nothinking.md) |
| 2026-12-22 | e3138c1 | E007 narrow fix (`KRV-E343`, fixtures 20-21) | 60.0% (15/25) | 84.0% (21/25) | 1.52 | E007 5.0, E303 5.0, E343 4.3, E101 4.2, T001 3.3, E324 3.3 | rejected | Pushed `experiment/e007-narrow-fix` holds the code, fixtures, and full report; 3 new failures |

The E007 run compared with the M5 Kriv baseline:

- One-try rose by 1 task (56.0% to 60.0%), but final pass fell by 2 tasks (92.0% to 84.0%). New failures: `chess-move-validator`, `mini-interpreter`, and `sql-select`. `http-create-order` moved from fail at the limit to pass in 1 round.
- The baseline used the 53-signature benchmark reference; this run used the 54-signature reference with `fake.missing_file`. This does not change the reject decision.
- **Decision: reject (do not keep).** New failures appeared and final pass dropped, so the keep rule fails. Do not run the held-out set. The pushed `experiment/e007-narrow-fix` branch at `e3138c1` is the record for the code, fixtures, report, and full results.

## Diagnostic experiments

These runs add no fix class. Judge them by the target cascade and the net dev result, not by the fix keep rule.

| Date | Change | One-try | Final pass | First draft | Mean fix rounds | Fix success | Top classes (cost) | Decision | Notes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| 2026-12-22 | `KRV-E344` `while` no-fix error with loop recovery (no fix class) | 60.0% (15/25) | 96.0% (24/25) | 32.0% (8/25) | 1.36 | 55.9% (19/34) | E007 4.7, E324 4.4, E344 4.1, E303 3.1, T001 3.0, E319 2.7, E101 1.6 | kept (diagnostic; no held-out run) | [report](../../bench/results/while-diagnostic-hy4-flash-nothinking.md); no `while is not declared`; `http-create-order` and `json-patch-apply` recovered; `eval-expr` is a new failure |

Compared with the M5 Kriv baseline:

- One-try rose by 1 task (56.0% to 60.0%) and final pass rose by 1 task (92.0% to 96.0%). First-draft pass fell from 40.0% (10/25) to 32.0% (8/25); mean fix rounds stayed at 1.36; fix rounds stayed at 34; fix success rose from 41.2% (14/34) to 55.9% (19/34). Round causes moved from no-fix 24 / test 6 / with-fix 3 / runtime 1 to no-fix 28 / test 3 / with-fix 1 / runtime 2.
- Nine tasks hit `KRV-E344` in check 1, with 30 errors across 9 failed checks. `KRV-E344` was gone from all later checks. No check had `while is not declared` (baseline: 33 errors across 11 checks in 7 tasks; the new run also had two extra tasks use `while`: `poker-eval` and `rle-codec`). Shared round cost fell for `KRV-E007` (5.5 to 4.7) and `KRV-E101` (4.1 to 1.6). The remaining E007 rounds come from other forms (`expected expression, found if/return`, `expected newline, found as`, function signatures, and other syntax), not from `while`.
- `http-create-order` improved from fail at the limit (4 rounds) to pass (1 round), and `json-patch-apply` improved from fail at the limit (4 rounds) to pass (4 rounds). New failure: `eval-expr`, from pass (2 rounds) to fail at the limit (3 rounds). Its check 1 had `KRV-E344` plus type errors `KRV-E305`, `KRV-E328`, `KRV-E301`, and `KRV-E323`; its final failure had `KRV-E324`, `KRV-E306`, `KRV-E305`, `KRV-E301`, `KRV-E328`, and `KRV-E323` (cause `compile-error-with-fix`), with no `KRV-E007`.
- The baseline used the 53-signature benchmark reference; this run used the 54-signature reference with `fake.missing_file`. The net gain is one task, with run variance as large as the gap.
- **Decision: keep the diagnostic (not a fix class).** It meets its goal: `while` gives one clear no-fix error, no `while` E101/E007 cascade, and E344 clears after one edit in all 9 tasks. It is not a fix class, so the fix keep rule does not apply; the new `eval-expr` failure and lower first-draft pass stay as caveats. Do not run the held-out set: this adds no fix class and the dev gain is small.

## Non-fix experiments

These runs add no fix class and no diagnostic. Judge them by class costs, rounds, and task-by-task changes, not by the fix keep rule.

| Date | Change | One-try | Final pass | First draft | Mean fix rounds | Top classes (cost) | Decision | Notes |
| --- | --- | ---: | ---: | ---: | ---: | --- | --- | --- |
| 2026-12-23 | No-fix compile feedback: stored `reason` plus `found` and `needed` (no fix class) | 76.0% (19/25) | 88.0% (22/25) | 44.0% (11/25) | 1.16 | E007 5.7, E303 4.8, E344 3.3, E313 2.1, E101 1.9, E317 1.5, E324 1.4 | rejected | [report](../../bench/results/error-detail-hy4-flash-nothinking.md); new failures: `http-create-order`, `json-patch-apply`, `mini-interpreter`; recovered: `eval-expr` |

Compared with `while-diagnostic-hy4-flash-nothinking`:

- One-try rose from 60.0% (15/25) to 76.0% (19/25), and first draft rose from 32.0% (8/25) to 44.0% (11/25). Mean fix rounds fell from 1.36 to 1.16 and fix rounds from 34 to 29. Final pass fell from 96.0% (24/25) to 88.0% (22/25), and fix success fell from 55.9% (19/34) to 44.8% (13/29). Round causes moved from no-fix 28 / test 3 / runtime 2 / with-fix 1 to no-fix 27 / runtime 1 / with-fix 1; no round had a test-failure cause.
- Shared class costs fell for `KRV-E324` (4.4 to 1.4), `KRV-E319` (2.7 to 1.3), `KRV-E344` (4.1 to 3.3), `KRV-E305` (0.8 to 0.4), `KRV-E328` (0.6 to 0.2), `KRV-E301` (0.7 to 0.4), and `KRV-E326` (0.4 to 0.1). They rose for `KRV-E007` (4.7 to 5.7), `KRV-E303` (3.1 to 4.8), `KRV-E313` (1.5 to 2.1), `KRV-E317` (0.8 to 1.5), `KRV-E101` (1.6 to 1.9), `KRV-E310` (0.1 to 0.4), `KRV-E322` (0.1 to 0.4), `KRV-E320` (0.1 to 0.6), and `KRV-E321` (0.1 to 0.6). New classes `KRV-E325` and `KRV-E330` cost 0.4 each; `KRV-T001` fell from 3.0 to 0.
- New failures: `http-create-order` (pass in 1 round to fail at 4 rounds), `json-patch-apply` (pass in 4 rounds to fail at 4 rounds), and `mini-interpreter` (pass in 3 rounds to fail at 4 rounds). The recovered task was `eval-expr` (fail at 3 rounds to pass in 1 round). Rounds fell in `csv-line-parse` (2 to 0), `ledger-engine` (3 to 0), `http-get-user` (2 to 1), `merge-intervals` (2 to 1), `rle-codec` (1 to 0), and `validate-user` (3 to 2); `diff-lines` rose from 2 to 4. The other 14 tasks did not change.
- The run used the new compiler release build with the new feedback; 14 of 25 workspaces had `reason:` in their check logs. Both runs used the 54-signature reference; only the preamble sentence differed. Run variance is a factor: first-draft passes moved by 3 tasks.
- **Decision: reject (do not keep).** The keep rule needs falling rounds and class costs with no new task failures. Mean rounds fell and some no-fix costs fell, but three tasks newly failed, final pass fell by 2 tasks, and `KRV-E007` and `KRV-E303` rose. The one-try rise came with lower final pass, so it does not meet the gate. Do not run held-out: it needs a dev gain without new failures. The compiler, harness, spec, test, and preamble edits are reverted. No `experiment/` branch was pushed. The report pair is kept in `bench/results/` as the record; the plan is archived in [2026-12-23-error-detail.md](../archive/plans/2026-12-23-error-detail.md).

## Held-out reference

The held-out set is run once after dev improves; do not use it to choose a fix.

| Run | One-try | Final pass | First draft | Mean fix rounds | Report |
| --- | ---: | ---: | ---: | ---: | --- |
| Held-out TypeScript | 100.0% (25/25) | 100.0% (25/25) | 88.0% (22/25) | 0.12 | [baseline-typescript-heldout-hy4-flash-nothinking.md](../../bench/results/baseline-typescript-heldout-hy4-flash-nothinking.md) |
| Held-out Kriv | 88.0% (22/25) | 96.0% (24/25) | 68.0% (17/25) | 0.56 | [baseline-kriv-heldout-hy4-flash-nothinking.md](../../bench/results/baseline-kriv-heldout-hy4-flash-nothinking.md) |

Kriv failed one held-out task at the limit: `business-days` (3 rounds, final test failure). The held-out Kriv run had no fix-class rounds.
