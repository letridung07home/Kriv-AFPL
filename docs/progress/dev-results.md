# Dev results

The dev set has 25 tasks. All runs use hosted `hy4-flash`, thinking off (`KRIV_BENCH_REASONING_EFFORT=none`), concurrency 4, a fresh chat per task, and 4 fix rounds, with fix patches offered unless the run is a `--no-fix` comparison. TypeScript runs use `bench/reference/typescript.md`; M6 Kriv runs use the Kriv reference with `fake.missing_file` (the rejected Phase 2 runs added the TypeScript habits guide and were reverted). This page holds the current dev numbers: the M6 Phase 0 repeat baseline and the held-out v2 ceiling check. Older M5 baselines and post-M5 experiments are in [dev-results-m5.md](../archive/dev-results-m5.md); rejected M6 Phase 1 and Phase 2 detail is in [dev-results-m6.md](../archive/dev-results-m6.md). Report files are listed in [bench/results/README.md](../../bench/results/README.md); plans and outcomes are in the [archive index](../archive/plans/README.md). See [context.md](context.md) for the rules and [m5-report.md](../archive/m5-report.md) for the full M5 results.

## M6 Phase 0 repeat baseline (2026-12-23)

Three repeat runs per language on the same 25 dev tasks. Each repeat has a new report name, work directory, and run ID. Protocol and settings: [benchmark-protocol.md](benchmark-protocol.md#benchmark-setting).

### Kriv repeats (`hy4-flash`, no thinking)

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 60.0% (15/25) | 88.0% (22/25) | 36.0% (9/25) | 1.28 | 32 | 50.0% (16/32) | [repeat1-kriv-hy4-flash-nothinking.md](../../bench/results/m6/phase0/repeat1-kriv-hy4-flash-nothinking.md) |
| Repeat 2 | 64.0% (16/25) | 92.0% (23/25) | 36.0% (9/25) | 1.48 | 37 | 48.6% (18/37) | [repeat2-kriv-hy4-flash-nothinking.md](../../bench/results/m6/phase0/repeat2-kriv-hy4-flash-nothinking.md) |
| Repeat 3 | 60.0% (15/25) | 92.0% (23/25) | 40.0% (10/25) | 1.44 | 36 | 47.2% (17/36) | [repeat3-kriv-hy4-flash-nothinking.md](../../bench/results/m6/phase0/repeat3-kriv-hy4-flash-nothinking.md) |
| **Mean** | **61.3% (15.3/25)** | **90.7% (22.7/25)** | **37.3% (9.3/25)** | **1.40** | **35.0** | **48.6% (51/105)** | |
| Range | 60.0–64.0% | 88.0–92.0% | 36.0–40.0% | 1.28–1.48 | 32–37 | 47.2–50.0% | |

### TypeScript repeats (`hy4-flash`, no thinking)

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 96.0% (24/25) | 100.0% (25/25) | 80.0% (20/25) | 0.28 | 7 | 71.4% (5/7) | [repeat1-typescript-hy4-flash-nothinking.md](../../bench/results/m6/phase0/repeat1-typescript-hy4-flash-nothinking.md) |
| Repeat 2 | 88.0% (22/25) | 96.0% (24/25) | 84.0% (21/25) | 0.36 | 9 | 33.3% (3/9) | [repeat2-typescript-hy4-flash-nothinking.md](../../bench/results/m6/phase0/repeat2-typescript-hy4-flash-nothinking.md) |
| Repeat 3 | 88.0% (22/25) | 96.0% (24/25) | 84.0% (21/25) | 0.36 | 9 | 33.3% (3/9) | [repeat3-typescript-hy4-flash-nothinking.md](../../bench/results/m6/phase0/repeat3-typescript-hy4-flash-nothinking.md) |
| **Mean** | **90.7% (22.7/25)** | **97.3% (24.3/25)** | **82.7% (20.7/25)** | **0.33** | **8.3** | **44.0% (11/25)** | |
| Range | 88.0–96.0% | 96.0–100.0% | 80.0–84.0% | 0.28–0.36 | 7–9 | 33.3–71.4% | |

### Measured variance

- **Repeat spread is one task or less for final pass and first draft, and up to two tasks for one-try.** Kriv one-try is 15, 16, 15 (4.0 points); final pass is 22, 23, 23 (4.0 points); first draft is 9, 9, 10 (4.0 points). TypeScript one-try is 24, 22, 22 (8.0 points); final pass is 25, 24, 24 (4.0 points); first draft is 20, 21, 21 (4.0 points). Mean fix rounds range 1.28–1.48 for Kriv and 0.28–0.36 for TypeScript; fix success ranges 47.2–50.0% and 33.3–71.4%.
- **A single run can overstate final pass by one task.** The earlier kept `while-diagnostic` run got 60.0% one-try and 96.0% final pass (24/25); 96.0% is one task above the repeat range (88.0–92.0%). The 3-repeat mean is the baseline for M6.
- **Failures at the limit move between runs.** Kriv failed 3 tasks in repeat 1 (`json-patch-apply` test failure; `mini-interpreter` and `sql-select` compile errors), 2 in repeat 2 (`json-patch-apply` compile error; `sql-select` runtime error), and 2 in repeat 3 (`eval-expr` compile error; `mini-interpreter` test failure). Across the 75 task runs, `json-patch-apply`, `mini-interpreter`, and `sql-select` each passed 1 of 3 repeats, `eval-expr` passed 2 of 3, and the other 21 tasks passed in all three. TypeScript failed `chess-move-validator` in repeats 2 (4 rounds) and 3 (3 rounds); repeat 1 passed all 25.
- **First-draft passes vary by one task.** Kriv first draft passes are 9, 9, 10. Eight tasks passed the first draft in all three repeats (`csv-line-parse`, `json-deep-equal`, `log-summary-write`, `rate-limiter`, `retry-backoff`, `seeded-shuffle`, `shortest-path`, `ttl-cache`); `rle-codec` passed 2 of 3; `validate-user` and `lru-ttl-cache` passed 1 of 3. TypeScript first draft passes are 20, 21, 21; four tasks (`chess-move-validator`, `json-patch-apply`, `ledger-engine`, `mini-interpreter`) missed the first draft in all three repeats, and `eval-expr` missed it only in repeat 1.
- **Round causes.** Kriv: 89 `compile-error-no-fix` (84.8%), 8 `test-failure` (7.6%), 4 `compile-error-with-fix` (3.8%), and 4 `runtime-error` (3.8%) of 105 rounds. TypeScript: 24 `test-failure` (96.0%) and 1 `compile-error-no-fix` (`TS1294`, 4.0%) of 25 rounds.

Kriv shared round cost per repeat:

| Class | Repeat 1 | Repeat 2 | Repeat 3 | Mean | Range |
| --- | ---: | ---: | ---: | ---: | ---: |
| `KRV-E007` | 4.5 | 5.5 | 7.3 | 5.8 | 4.5–7.3 |
| `KRV-E324` | 1.3 | 4.7 | 6.8 | 4.3 | 1.3–6.8 |
| `KRV-E303` | 4.3 | 3.8 | 4.5 | 4.2 | 3.8–4.5 |
| `KRV-E344` | 4.7 | 3.8 | 3.9 | 4.1 | 3.8–4.7 |
| `KRV-E319` | 3.3 | 3.5 | 1.6 | 2.8 | 1.6–3.5 |
| `KRV-T001` | 5.0 | 1.0 | 2.0 | 2.7 | 1.0–5.0 |
| `KRV-E313` | 2.0 | 2.4 | 2.9 | 2.4 | 2.0–2.9 |
| `KRV-E101` | 1.6 | 1.7 | 2.2 | 1.8 | 1.6–2.2 |
| `KRV-E317` | 0.8 | 1.9 | 0.6 | 1.1 | 0.6–1.9 |

`KRV-E332` costs 1.0 in each repeat (mean 1.0). Every other class outside the table has a mean below 0.7; `KRV-R003` appears only in repeat 2 (2.0). Class costs move between repeats: `KRV-E007` varies by 2.8 points, `KRV-E324` by 5.5 points, and `KRV-T001` by 4.0 points. Six classes are in the top eight in every repeat: `KRV-E007`, `KRV-E324`, `KRV-E303`, `KRV-E344`, `KRV-E319`, and `KRV-E313`. The no-fix compile classes at or above cost 2.0 in the repeat mean are `KRV-E007`, `KRV-E324`, `KRV-E303`, `KRV-E344`, `KRV-E319`, and `KRV-E313`; these meet the target rule in [fix-rules.md](fix-rules.md#rules-for-new-fixes). `KRV-T001` is the top test-failure class.

## Held-out v2

Held-out v2 is locked in `bench/tasks/heldout-v2/<id>/`: 12 tasks (the task budget), 9 pure, 1 http, 1 fs, 1 random; 11 hard and 1 medium; 9 files per task; 8–10 matching test blocks per task in both languages. It uses the same task layout, test rules, and Kriv translation rules as held-out, and each Kriv spec ends with its Kriv translation notes. The older held-out set stays as history.

The ceiling check uses the fixed setting: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered.

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| TypeScript | 91.7% (11/12) | 91.7% (11/12) | 66.7% (8/12) | 0.50 | 6 | 50.0% (3/6) | [typescript-heldout-v2-hy4-flash-nothinking.md](../../bench/results/m6/phase0/typescript-heldout-v2-hy4-flash-nothinking.md) |

- TypeScript is below both ceilings, so the set can measure a gap. One task failed at the limit: `unified-diff-apply` (3 rounds, final `test-failure`). Four tasks missed the first draft (`dag-critical-path`, `rational-expression-eval`, `semver-range-match`, `unified-diff-apply`); the first three passed after one round. Round causes: 5 `test-failure` and 1 `compile-error-no-fix` (`TS1294`). Class costs: `test:assertion` 5.0 (primary in 5 rounds, 7 occurrences, 3 tasks) and `TS1294` 1.0 (1 round, 1 task).
- The task list was frozen after this run: do not tune held-out v2 tasks, tests, or specs to the run. The initial `url-normalize` task was replaced by `cidr-aggregate` before the lock because the hosted endpoint returned a WAF 403 on the task's path-traversal examples. Run held-out v2 once per language after the dev gates pass.
