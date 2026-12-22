# Dev results

The dev set has 25 tasks. All kept runs use hosted `hy4-flash`, thinking off (`KRIV_BENCH_REASONING_EFFORT=none`), concurrency 4, a fresh chat per task, and 4 fix rounds. See [context.md](context.md) for the rules and [m5-report.md](../m5-report.md) for the full M5 results.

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
| 2026-12-22 | e3138c1 | E007 narrow fix (`KRV-E343`, fixtures 20-21) | 60.0% (15/25) | 84.0% (21/25) | 1.52 | E007 5.0, E303 5.0, E343 4.3, E101 4.2, T001 3.3, E324 3.3 | reject (do not keep) | Pushed `experiment/e007-narrow-fix` holds the code, fixtures, and full report; 3 new failures |

The E007 run compared with the M5 Kriv baseline:

- One-try rose by 1 task (56.0% to 60.0%), but final pass fell by 2 tasks (92.0% to 84.0%). New failures: `chess-move-validator`, `mini-interpreter`, and `sql-select`. `http-create-order` moved from fail at the limit to pass in 1 round.
- The baseline used the 53-signature benchmark reference; this run used the 54-signature reference with `fake.missing_file`. This does not change the reject decision.
- **Decision: reject (do not keep).** New failures appeared and final pass dropped, so the keep rule fails. Do not run the held-out set. The pushed `experiment/e007-narrow-fix` branch at `e3138c1` is the record for the code, fixtures, report, and full results.

## Held-out reference

The held-out set is run once after dev improves; do not use it to choose a fix.

| Run | One-try | Final pass | First draft | Mean fix rounds | Report |
| --- | ---: | ---: | ---: | ---: | --- |
| Held-out TypeScript | 100.0% (25/25) | 100.0% (25/25) | 88.0% (22/25) | 0.12 | [baseline-typescript-heldout-hy4-flash-nothinking.md](../../bench/results/baseline-typescript-heldout-hy4-flash-nothinking.md) |
| Held-out Kriv | 88.0% (22/25) | 96.0% (24/25) | 68.0% (17/25) | 0.56 | [baseline-kriv-heldout-hy4-flash-nothinking.md](../../bench/results/baseline-kriv-heldout-hy4-flash-nothinking.md) |

Kriv failed one held-out task at the limit: `business-days` (3 rounds, final test failure). The held-out Kriv run had no fix-class rounds.
