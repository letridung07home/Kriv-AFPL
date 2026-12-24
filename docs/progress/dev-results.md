# Dev results

The dev set has 25 tasks. All M5 runs and all kept M6 Phase 0 and Phase 1 runs use hosted `hy4-flash`, thinking off (`KRIV_BENCH_REASONING_EFFORT=none`), concurrency 4, a fresh chat per task, and 4 fix rounds, with fix patches offered unless the run is a `--no-fix` comparison. All M6 Phase 0 and Phase 1 Kriv runs use the 54-signature Kriv reference (with `fake.missing_file`). The two M6 Phase 2 Kriv runs use the same reference plus the TypeScript habits guide; Phase 2 was rejected and the reference is back to the Phase 1 text. TypeScript runs use `bench/reference/typescript.md`. This page is the one place for dev run numbers and analysis. Report files are listed in [bench/results/README.md](../../bench/results/README.md); plans and outcomes are in the [archive index](../archive/plans/README.md). See [context.md](context.md) for the rules and [m5-report.md](../m5-report.md) for the full M5 results.

## M6 Phase 0 repeat baseline (2026-12-23)

Three repeat runs per language on the same 25 dev tasks. Each repeat has a new report name, work directory, and run ID. Protocol and settings: [context.md](context.md#benchmark-setting).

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

`KRV-E332` costs 1.0 in each repeat (mean 1.0). Every other class outside the table has a mean below 0.7; `KRV-R003` appears only in repeat 2 (2.0). Class costs move between repeats: `KRV-E007` varies by 2.8 points, `KRV-E324` by 5.5 points, and `KRV-T001` by 4.0 points. Six classes are in the top eight in every repeat: `KRV-E007`, `KRV-E324`, `KRV-E303`, `KRV-E344`, `KRV-E319`, and `KRV-E313`. The no-fix compile classes at or above cost 2.0 in the repeat mean are `KRV-E007`, `KRV-E324`, `KRV-E303`, `KRV-E344`, `KRV-E319`, and `KRV-E313`; these meet the target rule in [context.md](context.md#rules-for-new-fixes). `KRV-T001` is the top test-failure class.

## M6 Phase 1 diagnostic experiments (2026-12-23)

No-fix diagnostics for TypeScript forms, tested one at a time at the fixed setting. Compare with the [M6 Phase 0 repeat baseline](#m6-phase-0-repeat-baseline-2026-12-23); the keep rule is in [patch-plan.md](patch-plan.md#stage-goal-and-gates). Both experiments are rejected and their code is reverted. Outcome labels: a **stable-pass failure** is one of the 21 stable-pass tasks (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`) that failed; an **unstable task pass** is one of those four tasks that passed (each passed in at least one Phase 0 repeat, so none is a recovery from a 0/3 baseline); **failed tasks** lists every task that failed in that run.

### Experiment 1: arrow functions and `as` casts (`KRV-E346`/`KRV-E347`, no fix class; rejected)

| Date | Change | One-try | Final pass | First draft | Mean fix rounds | Fix success | Top classes (cost) | Decision | Notes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| 2026-12-23 | `KRV-E346` arrow functions and `KRV-E347` `as` casts with recovery (no fix class; codes retired) | 64.0% (16/25) | 88.0% (22/25) | 44.0% (11/25) | 1.28 | 40.6% (13/32) | T001 4.8, E344 4.2, E007 3.6, E324 2.9, E303 2.8, E313 1.8 | rejected (reverted) | [Run 1](../../bench/results/m6/phase1/arrow-as-hy4-flash-nothinking.md); E007 cost 3.6; E347 cost 1.25 (2 checks in 2 tasks, cleared after one edit); E346 cost 0.5 (2 tasks, both left-over match arm cascades); stable-pass failures: `chess-move-validator`, `ledger-engine`; failed: `chess-move-validator`, `ledger-engine`, `sql-select`; unstable task passed: `json-patch-apply`, `mini-interpreter` |
| 2026-12-23 | same change, repeat 2 | 64.0% (16/25) | 80.0% (20/25) | 44.0% (11/25) | 1.28 | 31.3% (10/32) | T001 5.5, E007 5.2, E344 2.8, E303 2.5, E313 2.4, E001 2.3 | rejected (reverted) | [Run 2](../../bench/results/m6/phase1/arrow-as-repeat2-hy4-flash-nothinking.md); E007 cost 5.2; E347 cost 0.2 (1 check, cleared after one edit); E346 absent; stable-pass failures: `chess-move-validator`, `http-create-order`, `poker-eval`; failed: `chess-move-validator`, `http-create-order`, `json-patch-apply`, `poker-eval`, `sql-select`; unstable task passed: `mini-interpreter` |

Compared with the Phase 0 repeat baseline (one-try mean 61.3%, final pass mean 90.7%, first draft mean 37.3%, mean fix rounds 1.40, fix success mean 48.6%, `KRV-E007` mean cost 5.8):

- Both runs raised one-try to 64.0% (16/25) and mean `KRV-E007` cost over the two runs fell to 4.4. Final pass fell in both runs (88.0% and 80.0% against 90.7%), and stable-pass tasks failed in both runs (the 21 stable-pass tasks are every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`).
- `KRV-E347` hit 2 checks in 2 tasks in run 1 and 1 check in run 2; each cleared after one edit. `KRV-E346` hit 2 tasks in run 1, both left-over statement `match` arm cascades (`http-get-user`, `ledger-engine`), not genuine arrow functions; it did not appear in run 2. The logs show that most `found =>` hits were later arms of statement `match` cascades.
- Failed tasks: run 1 `chess-move-validator` (final E001/E319), `ledger-engine` (E324/E319), and `sql-select` (test failure); run 2 `chess-move-validator` (R003/T001), `http-create-order` (E007/E101/E303), `json-patch-apply` (test failure), `poker-eval` (test failure), and `sql-select` (E105/E101). Unstable tasks passed: run 1 `json-patch-apply` and `mini-interpreter`; run 2 `mini-interpreter`. Stable-pass failures: run 1 `chess-move-validator` and `ledger-engine`; run 2 `chess-move-validator`, `http-create-order`, and `poker-eval`. The failures came from other forms (`?` optional chaining, `from`, `match` arm statements, and test assertions), not from the new diagnostics.
- **Decision: reject both runs (do not keep).** The keep rule needs fewer target-class rounds, a higher one-try rate, and no stable-pass task failure. Target-class rounds and one-try met the bar, but final pass fell and stable-pass tasks failed in both runs. The compiler, spec table, generated files, and tests are reverted; `KRV-E346` and `KRV-E347` are retired and not reused. No held-out run. The report pairs stay in `bench/results/m6/phase1/` as the record.

### Experiment 2: statement `match` arm forms (`KRV-E348`, no fix class; rejected)

| Date | Change | One-try | Final pass | First draft | Mean fix rounds | Fix success | Top classes (cost) | Decision | Notes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| 2026-12-23 | `KRV-E348` statement match arm blocks with recovery (no fix class; code retired) | 68.0% (17/25) | 92.0% (23/25) | 48.0% (12/25) | 1.12 | 60.7% (17/28) | T001 5.0, E007 4.1, E324 3.9, E344 3.9, E348 2.5, E303 2.1 | rejected (reverted) | [Run 1](../../bench/results/m6/phase1/match-arms-hy4-flash-nothinking.md); E007 cost 4.1; E348 cost 2.5 (5 tasks, hit check 1 only and cleared after one edit); no stable-pass failure; failed: `json-patch-apply`, `sql-select`; unstable task passed: `mini-interpreter` |
| 2026-12-23 | same change, repeat 2 | 60.0% (15/25) | 80.0% (20/25) | 40.0% (10/25) | 1.36 | 32.4% (11/34) | T001 6.0, E324 5.3, E007 4.7, E348 4.7, R001 3.0, E344 2.3 | rejected (reverted) | [Run 2](../../bench/results/m6/phase1/match-arms-repeat2-hy4-flash-nothinking.md); E007 cost 4.7; E348 cost 4.7 (5 tasks; stayed in later checks of `http-create-order` and `json-patch-apply`); stable-pass failures: `chess-move-validator`, `http-create-order`; failed: `chess-move-validator`, `http-create-order`, `json-patch-apply`, `mini-interpreter`, `sql-select` |

Compared with the Phase 0 repeat baseline and experiment 1:

- Run 1 met every keep-rule bar: one-try rose to 68.0% (17/25) against the 61.3% baseline mean, final pass rose to 92.0% (23/25) against 90.7%, first draft rose to 48.0% (12/25), mean fix rounds fell to 1.12, fix success rose to 60.7% (17/28), and no stable-pass task failed. `KRV-E007` cost fell from 5.8 to 4.1 and the new `KRV-E348` cost 2.5. E348 hit check 1 only in all five tasks that hit it (`chess-move-validator`, `http-create-order`, `http-get-user`, `read-config`, `sql-select`) and cleared after one edit. Unstable task passed: `mini-interpreter` (3 rounds). Failed tasks: `json-patch-apply` and `sql-select`; `http-create-order` and `http-get-user` passed in 1 round, `chess-move-validator` in 2, `read-config` in 1, and `sql-select` failed its tests at the limit.
- Repeat 2 failed the keep rule: one-try fell to 60.0% (15/25), below the 15.3/25 baseline mean; final pass fell to 80.0% (20/25); mean fix rounds rose to 1.36; fix success fell to 32.4% (11/34); and two stable-pass tasks failed (`chess-move-validator`, `http-create-order`). `KRV-E007` cost was 4.7 and `KRV-E348` cost was 4.7. E348 cleared after one edit in 3 of the 5 tasks that hit it (`http-get-user`, `read-config`, `sql-select`) and persisted in `http-create-order` (checks 1, 2, 4) and `json-patch-apply` (checks 5, 6). `eval-expr` (unstable task) passed in 2 rounds; `mini-interpreter` failed at 3 rounds.
- Mean over the two runs: one-try 64.0% (16/25), final pass 86.0% (21.5/25), first draft 44.0% (11/25), mean fix rounds 1.24, mean `KRV-E007` cost 4.4 against the 5.8 baseline. No task failed in run 1 because of an E348 cascade. In run 2, E348 cleared after one edit in 3 of the 5 tasks that hit it; the two tasks where it persisted (`http-create-order`, `json-patch-apply`) ran out of rounds or moved to other errors.
- **Decision: reject (do not keep).** Run 1 was a clear gain, but the keep rule requires both independent runs to meet the bar, and repeat 2 did not: one-try was below the baseline mean, final pass fell, and stable-pass tasks failed. The mean final pass over the two runs is below the baseline. The compiler, spec table, generated files, and tests are reverted; `KRV-E348` is retired and not reused. No held-out run. The report pairs stay in `bench/results/m6/phase1/` as the record. Phase 1 is complete; do not retry these diagnostics without a new plan.

**Rule note (2026-12-24):** the M6 keep rule was revised after Phase 1. The decisions above were made under the earlier rule and stand; `KRV-E348` stays rejected and reverted. The new rule applies to future changes: [patch-plan.md](patch-plan.md#stage-goal-and-gates).

## M6 Phase 2 TypeScript habits guide (2026-12-24)

A compact `## TypeScript habits` section was added to the reference for two dev runs at the fixed setting. The reference stayed inside the token gate (6,769 characters, 1,090 words, estimated 1,991 of 2,000; measured 1,974 `cl100k_base` and 1,979 `o200k_base`) by trimming wording elsewhere. Both runs are rejected, and the reference, token measurements, bench reference, generated counts, and sync check are reverted; the report pairs stay as the record.

The pre-registered plan (before run 1; [archived M6 plan](../archive/plans/2026-12-24-m6-translation-errors.md#phase-2-compact-typescript-to-kriv-guidance-done-2026-12-24)): target class `KRV-E007` below the 5.8 baseline mean, minimum one-try lift L = 1 task per run (17/25 single-run bar), sequential plan (run 1 and run 2; run 3 only if they split), and a single run passes only with final pass at least 23/25 and no stable-pass task failure. Stable-pass tasks are the 21 dev tasks except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`.

| Date | Change | One-try | Final pass | First draft | Mean fix rounds | Fix success | Top classes (cost) | Decision | Notes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| 2026-12-24 | TypeScript habits guide in `reference.md` (reverted) | 64.0% (16/25) | 88.0% (22/25) | 40.0% (10/25) | 1.40 | 42.9% (15/35) | T001 9.5, E319 4.1, E303 3.6, E324 3.1, E007 2.7 | rejected (reverted) | [Run 1](../../bench/results/m6/phase2/ts-guide-hy4-flash-nothinking.md); E007 cost 2.74; E344 cost 0.67; failed: `json-patch-apply`, `sql-select`, `validate-user`; stable-pass failure: `validate-user`; unstable tasks passed: `eval-expr`, `mini-interpreter` |
| 2026-12-24 | same change, repeat 2 | 68.0% (17/25) | 84.0% (21/25) | 36.0% (9/25) | 1.32 | 42.4% (14/33) | T001 7.3, E007 3.5, E317 3.0, E319 2.8, E313 2.4 | rejected (reverted) | [Run 2](../../bench/results/m6/phase2/ts-guide-repeat2-hy4-flash-nothinking.md); E007 cost 3.53; E344 cost 0.96; failed: `chess-move-validator`, `eval-expr`, `json-patch-apply`, `poker-eval`; stable-pass failures: `chess-move-validator`, `poker-eval`; unstable tasks passed: `mini-interpreter`, `sql-select` |

Compared with the Phase 0 repeat baseline (one-try mean 61.3%, final pass mean 90.7%, first draft mean 37.3%, mean fix rounds 1.40, fix success mean 48.6%, `KRV-E007` mean cost 5.8):

- **Target class fell in both runs.** `KRV-E007` cost was 2.74 and 3.53 (bar: below 5.8), and `unexpected character ?` (E001) did not appear in either run. `KRV-E344` cost fell to 0.81 (from 4.1), and `KRV-E324` (2.3), `KRV-E303` (3.0), and `KRV-E313` (2.1) were below their baseline means. `as` casts and `=>`/match arm forms still produced E007 errors, mainly in `json-patch-apply`, `eval-expr`, `mini-interpreter`, and `sql-select`. `KRV-E319` (3.5) and `KRV-E317` (2.4) were above their baseline means (2.8 and 1.1), and `KRV-T001` rose to 8.4 against 2.7.
- **One-try met the bar in one run only.** Run 1 had 16/25 (bar 17/25); run 2 met it with 17/25. Mean one-try was 66.0% (33/50 task-runs) against 61.3% baseline.
- **Final pass fell in both runs.** Run 1 got 22/25 (88.0%) and run 2 got 21/25 (84.0%) against the 23/25 bar and the 90.7% baseline mean; mean final pass was 86.0% (43/50 task-runs). Round causes over the two runs were 43 `compile-error-no-fix` (63.2%), 16 `test-failure` (23.5%), 5 `runtime-error` (7.4%), and 4 `compile-error-with-fix` (5.9%) of 68 rounds.
- **Stable-pass tasks failed in both runs.** Run 1 failed `validate-user`; run 2 failed `chess-move-validator` and `poker-eval`. The unstable tasks passed: `eval-expr` and `mini-interpreter` in run 1; `mini-interpreter` and `sql-select` in run 2. Run 1 final causes: `json-patch-apply` R003, `sql-select` R001, `validate-user` T001. Run 2 final causes: `chess-move-validator` R001/T001, `eval-expr` E007 compile, `json-patch-apply` T001, `poker-eval` T001.
- **Decision: reject (do not keep).** Neither run passes on its own, so the sequential plan rejects without run 3. The reference, token measurements, bench reference, generated counts, and sync check are reverted to the Phase 1 text; no compiler, spec, or fixture behavior changed. The report pairs stay in `bench/results/m6/phase2/` as the record. No held-out run. Do not retry this guide without a new plan.

## Held-out v2

Held-out v2 is locked in `bench/tasks/heldout-v2/<id>/`: 12 tasks (the task budget), 9 pure, 1 http, 1 fs, 1 random; 11 hard and 1 medium; 9 files per task; 8–10 matching test blocks per task in both languages. It uses the same task layout, test rules, and Kriv translation rules as held-out, and each Kriv spec ends with its Kriv translation notes. The older held-out set stays as history.

The ceiling check uses the fixed setting: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered.

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| TypeScript | 91.7% (11/12) | 91.7% (11/12) | 66.7% (8/12) | 0.50 | 6 | 50.0% (3/6) | [typescript-heldout-v2-hy4-flash-nothinking.md](../../bench/results/m6/phase0/typescript-heldout-v2-hy4-flash-nothinking.md) |

- TypeScript is below both ceilings, so the set can measure a gap. One task failed at the limit: `unified-diff-apply` (3 rounds, final `test-failure`). Four tasks missed the first draft (`dag-critical-path`, `rational-expression-eval`, `semver-range-match`, `unified-diff-apply`); the first three passed after one round. Round causes: 5 `test-failure` and 1 `compile-error-no-fix` (`TS1294`). Class costs: `test:assertion` 5.0 (primary in 5 rounds, 7 occurrences, 3 tasks) and `TS1294` 1.0 (1 round, 1 task).
- The task list was frozen after this run: do not tune held-out v2 tasks, tests, or specs to the run. The initial `url-normalize` task was replaced by `cidr-aggregate` before the lock because the hosted endpoint returned a WAF 403 on the task's path-traversal examples. Run held-out v2 once per language after dev improves.

## Baseline runs

| Run | Date | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| TypeScript baseline | 2026-12-22 | 96.0% (24/25) | 96.0% (24/25) | 80.0% (20/25) | 0.32 | 8 | 50.0% (4/8) | [baseline-typescript-hy4-flash-nothinking.md](../../bench/results/m5/baseline-typescript-hy4-flash-nothinking.md) |
| Kriv baseline | 2026-12-22 | 56.0% (14/25) | 92.0% (23/25) | 40.0% (10/25) | 1.36 | 34 | 41.2% (14/34) | [baseline-kriv-hy4-flash-nothinking.md](../../bench/results/m5/baseline-kriv-hy4-flash-nothinking.md) |
| Kriv no-fix comparison | 2026-12-22 | 56.0% (14/25) | 88.0% (22/25) | 32.0% (8/25) | 1.60 | 40 | 45.0% (18/40) | [baseline-kriv-hy4-flash-nothinking-nofix.md](../../bench/results/m5/baseline-kriv-hy4-flash-nothinking-nofix.md) |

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

The full class list and method notes are in [m5-decisions.md](../m5-decisions.md) and the [Kriv baseline report](../../bench/results/m5/baseline-kriv-hy4-flash-nothinking.md).

## Fix experiments

One fix experiment has been tested. Add one row after each dev re-run at the same setting. Apply the keep rule in [context.md](context.md): keep a fix only if its class needs fewer rounds and one-try rises without new failures.

| Date | Commit | Change | One-try | Final pass | Mean fix rounds | Top classes (cost) | Decision | Notes |
| --- | --- | --- | ---: | ---: | ---: | --- | --- | --- |
| 2026-12-22 | — | M5 baseline (no new fix yet) | 56.0% (14/25) | 92.0% (23/25) | 1.36 | E007 5.5, E303 5.2, T001 5.0, E101 4.1, E313 2.5, E324 2.0 | baseline | [Kriv baseline report](../../bench/results/m5/baseline-kriv-hy4-flash-nothinking.md) |
| 2026-12-22 | e3138c1 | E007 narrow fix (`KRV-E343`, fixtures 20-21) | 60.0% (15/25) | 84.0% (21/25) | 1.52 | E007 5.0, E303 5.0, E343 4.3, E101 4.2, T001 3.3, E324 3.3 | rejected | Pushed `experiment/e007-narrow-fix` holds the code, fixtures, and full report; 3 new failures |

The E007 run compared with the M5 Kriv baseline:

- One-try rose by 1 task (56.0% to 60.0%), but final pass fell by 2 tasks (92.0% to 84.0%). New failures: `chess-move-validator`, `mini-interpreter`, and `sql-select`. `http-create-order` moved from fail at the limit to pass in 1 round.
- The baseline used the 53-signature benchmark reference; this run used the 54-signature reference with `fake.missing_file`. This does not change the reject decision.
- **Decision: reject (do not keep).** New failures appeared and final pass dropped, so the keep rule fails. Do not run the held-out set. The pushed `experiment/e007-narrow-fix` branch at `e3138c1` is the record for the code, fixtures, report, and full results.

## Diagnostic experiments

These runs add no fix class. Judge them by the target cascade and the net dev result, not by the fix keep rule.

| Date | Change | One-try | Final pass | First draft | Mean fix rounds | Fix success | Top classes (cost) | Decision | Notes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| 2026-12-22 | `KRV-E344` `while` no-fix error with loop recovery (no fix class) | 60.0% (15/25) | 96.0% (24/25) | 32.0% (8/25) | 1.36 | 55.9% (19/34) | E007 4.7, E324 4.4, E344 4.1, E303 3.1, T001 3.0, E319 2.7, E101 1.6 | kept (diagnostic; no held-out run) | [report](../../bench/results/post-m5/while-diagnostic-hy4-flash-nothinking.md); no `while is not declared`; `http-create-order` and `json-patch-apply` recovered; `eval-expr` is a new failure |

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
| 2026-12-23 | No-fix compile feedback: stored `reason` plus `found` and `needed` (no fix class) | 76.0% (19/25) | 88.0% (22/25) | 44.0% (11/25) | 1.16 | E007 5.7, E303 4.8, E344 3.3, E313 2.1, E101 1.9, E317 1.5, E324 1.4 | rejected | [report](../../bench/results/post-m5/error-detail-hy4-flash-nothinking.md); new failures: `http-create-order`, `json-patch-apply`, `mini-interpreter`; recovered: `eval-expr` |

Compared with `while-diagnostic-hy4-flash-nothinking`:

- One-try rose from 60.0% (15/25) to 76.0% (19/25), and first draft rose from 32.0% (8/25) to 44.0% (11/25). Mean fix rounds fell from 1.36 to 1.16 and fix rounds from 34 to 29. Final pass fell from 96.0% (24/25) to 88.0% (22/25), and fix success fell from 55.9% (19/34) to 44.8% (13/29). Round causes moved from no-fix 28 / test 3 / runtime 2 / with-fix 1 to no-fix 27 / runtime 1 / with-fix 1; no round had a test-failure cause.
- Shared class costs fell for `KRV-E324` (4.4 to 1.4), `KRV-E319` (2.7 to 1.3), `KRV-E344` (4.1 to 3.3), `KRV-E305` (0.8 to 0.4), `KRV-E328` (0.6 to 0.2), `KRV-E301` (0.7 to 0.4), and `KRV-E326` (0.4 to 0.1). They rose for `KRV-E007` (4.7 to 5.7), `KRV-E303` (3.1 to 4.8), `KRV-E313` (1.5 to 2.1), `KRV-E317` (0.8 to 1.5), `KRV-E101` (1.6 to 1.9), `KRV-E310` (0.1 to 0.4), `KRV-E322` (0.1 to 0.4), `KRV-E320` (0.1 to 0.6), and `KRV-E321` (0.1 to 0.6). New classes `KRV-E325` and `KRV-E330` cost 0.4 each; `KRV-T001` fell from 3.0 to 0.
- New failures: `http-create-order` (pass in 1 round to fail at 4 rounds), `json-patch-apply` (pass in 4 rounds to fail at 4 rounds), and `mini-interpreter` (pass in 3 rounds to fail at 4 rounds). The recovered task was `eval-expr` (fail at 3 rounds to pass in 1 round). Rounds fell in `csv-line-parse` (2 to 0), `ledger-engine` (3 to 0), `http-get-user` (2 to 1), `merge-intervals` (2 to 1), `rle-codec` (1 to 0), and `validate-user` (3 to 2); `diff-lines` rose from 2 to 4. The other 14 tasks did not change.
- The run used the new compiler release build with the new feedback; 14 of 25 workspaces had `reason:` in their check logs. Both runs used the 54-signature reference; only the preamble sentence differed. Run variance is a factor: first-draft passes moved by 3 tasks.
- **Decision: reject (do not keep).** The keep rule needs falling rounds and class costs with no new task failures. Mean rounds fell and some no-fix costs fell, but three tasks newly failed, final pass fell by 2 tasks, and `KRV-E007` and `KRV-E303` rose. The one-try rise came with lower final pass, so it does not meet the gate. Do not run held-out: it needs a dev gain without new failures. The compiler, harness, spec, test, and preamble edits are reverted. No `experiment/` branch was pushed. The report pair is kept in `bench/results/post-m5/` as the record; the plan is archived in [2026-12-23-error-detail.md](../archive/plans/2026-12-23-error-detail.md).

## Held-out reference

The older held-out set stays as history after M6 Phase 0. Held-out v2 is the confirmation set (see [context.md](context.md#benchmark-setting)); do not use the older set to choose a fix.

| Run | One-try | Final pass | First draft | Mean fix rounds | Report |
| --- | ---: | ---: | ---: | ---: | --- |
| Held-out TypeScript | 100.0% (25/25) | 100.0% (25/25) | 88.0% (22/25) | 0.12 | [baseline-typescript-heldout-hy4-flash-nothinking.md](../../bench/results/m5/baseline-typescript-heldout-hy4-flash-nothinking.md) |
| Held-out Kriv | 88.0% (22/25) | 96.0% (24/25) | 68.0% (17/25) | 0.56 | [baseline-kriv-heldout-hy4-flash-nothinking.md](../../bench/results/m5/baseline-kriv-heldout-hy4-flash-nothinking.md) |

Kriv failed one held-out task at the limit: `business-days` (3 rounds, final test failure). The held-out Kriv run had no fix-class rounds.
