# M5 final short report: the first real number

*Historical M5 record. Current state and numbers: [docs/progress/README.md](../progress/README.md). Target rule: [fix-rules.md](../progress/fix-rules.md#rules-for-new-fixes).*

Date: 2026-12-22. Status: M5 complete.

## Question

How does Kriv v0 compare with TypeScript when an AI agent solves the same 25 dev tasks and 25 held-out tasks?

## Setting

All five reports use the hosted `hy4-flash` model with thinking off (`KRIV_BENCH_REASONING_EFFORT=none`), concurrency 4, a fresh chat per task, and 4 fix rounds. The dev set has TypeScript, Kriv, and a Kriv no-fix run with the offered fix patches removed. The held-out set has one TypeScript run and one Kriv run.

## Results

| Measure | Dev TypeScript | Dev Kriv | Held-out TypeScript | Held-out Kriv |
| --- | ---: | ---: | ---: | ---: |
| One-try rate (0 or 1 fix rounds) | 96.0% (24/25) | 56.0% (14/25) | 100.0% (25/25) | 88.0% (22/25) |
| Final pass rate | 96.0% (24/25) | 92.0% (23/25) | 100.0% (25/25) | 96.0% (24/25) |
| First-draft pass (0 rounds) | 80.0% (20/25) | 40.0% (10/25) | 88.0% (22/25) | 68.0% (17/25) |
| Mean fix rounds | 0.32 | 1.36 | 0.12 | 0.56 |
| Fix success rate | 50.0% (4/8) | 41.2% (14/34) | 100.0% (3/3) | 50.0% (7/14) |

Reports: [dev TypeScript](../../bench/results/m5/baseline-typescript-hy4-flash-nothinking.md), [dev Kriv](../../bench/results/m5/baseline-kriv-hy4-flash-nothinking.md), [dev Kriv no-fix](../../bench/results/m5/baseline-kriv-hy4-flash-nothinking-nofix.md), [held-out TypeScript](../../bench/results/m5/baseline-typescript-heldout-hy4-flash-nothinking.md), and [held-out Kriv](../../bench/results/m5/baseline-kriv-heldout-hy4-flash-nothinking.md).

## What the data says

- TypeScript leads Kriv on every pass rate and fix-round measure on both sets. The one-try gap is 40 points on dev (96.0% vs 56.0%) and 12 points on held-out (100.0% vs 88.0%); the final-pass gap is 4 points on both sets.
- Kriv rounds are mostly compile errors without a safe patch: 24 of 34 dev rounds (70.6%) and 9 of 14 held-out rounds (64.3%). Test failures are 6 of 34 dev rounds (17.6%) and 5 of 14 held-out rounds (35.7%). The held-out set had no fix-class rounds; dev had 3 (none a fix success).
- Top Kriv error classes by round cost: dev `KRV-E007` 5.5, `KRV-E303` 5.2, `KRV-T001` 5.0, `KRV-E101` 4.1; held-out `KRV-T001` 5.0, `KRV-E101` 1.9, `KRV-E315` 1.2, then `KRV-E317`, `KRV-E319`, `KRV-E322`, `KRV-E324` at 1.0, and `KRV-E007` 0.9, `KRV-E303` 0.9, `KRV-E313` 0.2.
- The dev Kriv no-fix run keeps the same one-try rate (56.0%), drops final pass from 92.0% to 88.0%, and needs 1.60 mean rounds vs 1.36. First-draft passes differ (8/25 vs 10/25), so run variance is as large as the gap. The offered patches showed no clear benefit on dev.
- TypeScript reached both held-out ceilings (25/25). Kriv failed one held-out task at the limit: `business-days` (3 rounds, final test failure).
- Kriv checks are faster on both sets (mean check time per task 0.63 s vs 1.59 s on dev; 0.29 s vs 1.83 s on held-out), but Kriv wall time is longer because it needs more rounds (dev mean 19.8 s vs 9.4 s; held-out mean 6.8 s vs 5.4 s).

## Recommendation: more fixes

Pick **more fixes** as the next step. Compile errors that have no safe patch are the largest source of Kriv fix rounds on both sets (70.6% of dev rounds and 64.3% of held-out rounds). Kriv also trails TypeScript on one-try and first-draft pass, and the gap is largest on dev, where neither language hit the ceiling.

Target the no-fix compile classes by round cost, using one rule: all no-fix classes with cost at least 2.0 on dev (`KRV-E007` 5.5, `KRV-E303` 5.2, `KRV-E101` 4.1, `KRV-E313` 2.5, `KRV-E324` 2.0), plus those with cost at least 0.9 on held-out (`KRV-E101` 1.9, `KRV-E315` 1.2, `KRV-E317` 1.0, `KRV-E319` 1.0, `KRV-E322` 1.0, `KRV-E324` 1.0, `KRV-E007` 0.9, `KRV-E303` 0.9).

Start with a feasibility pass on each class: add a safe, deterministic patch with a repair fixture only when the correct edit does not need the author's intent. The catalog's no-fix reasons show that some high-cost classes are hard to fix safely: `KRV-E007` needs a structural edit, `KRV-E303` needs the author's return value, and `KRV-E101` needs the intended name. Do not force patches for these; improve the reference, examples, or error details instead, as the core plan says for semantic errors. The offered safe-fix patches showed no clear gain on dev because they were rare (3 fix-class rounds of 34, none a success; 0 of 14 held-out), so a fix counts as useful only when a re-run shows fewer rounds.

Test failures on wrong logic (`KRV-T001`, 5.0 on both sets; 35.7% of held-out rounds and 17.6% of dev rounds) cannot be repaired by safe fixes. Keep that feedback loop as it is for this step; revisit docs, examples, or types for logic errors after the compile-error share falls or the held-out test-failure share rises.

Faster builds are not the next step: Kriv checks are already faster than TypeScript, and wall time is driven by fix rounds. More language features also lack support in the data: the failures are compile errors without fixes and test failures on existing features.

**Success measure.** Re-run the 25 dev tasks at the same model and setting after each new fix, and keep the fix only if tasks in that class need fewer rounds and one-try pass rises without new failures. Re-run the held-out set once after the dev numbers improve to confirm the gain. Stop work on a class when it no longer appears at the top of round cost.

## Limits

- One run per language on the held-out set: treat the gaps as signals, not precise effect sizes.
- TypeScript hit both held-out ceilings, so a harder held-out set or a second model is needed to measure further gains.
- The no-fix comparison is dev-only. A repeat run or a larger sample with fix-class rounds is needed to separate the patch effect from run-to-run variance.

See [m5-decisions.md](m5-decisions.md) for decisions and translation notes, and [plan-visual.md](plan-visual.md) for the stage status.
