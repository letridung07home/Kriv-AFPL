# Dev results

The dev set has 25 tasks. All runs use hosted `hy4-flash`, thinking off (`KRIV_BENCH_REASONING_EFFORT=none`), concurrency 4, a fresh chat per task, and 4 fix rounds, with fix patches offered unless the run is a `--no-fix` comparison. TypeScript runs use `bench/reference/typescript.md`; M6 Kriv runs use the Kriv reference with `fake.missing_file` (the rejected Phase 2 runs added the TypeScript habits guide and were reverted). The G1, G2, and G3 Phase 2 runs use `bench/reference/kriv-v1.md` with the kept core syntax set active; the G2 runs add the kept functions and closures set, and the G3 runs add the kept generics, interfaces, and type aliases set. The kept G3 Phase 2 three-repeat mean is the current dev baseline (mean final pass 85.3%, mean one-try 69.3%, mean first draft 53.3%, mean fix rounds 1.19, fix success 42.7%); the kept G2 Phase 2 mean is the prior baseline. This page holds the current dev numbers: the G3 generics, interfaces, and type aliases Phase 2 runs, the G2 functions and closures Phase 2 runs, the G1 core syntax set Phase 2 runs, the M6 Phase 0 repeat baseline, the held-out v2 ceiling check, the rejected v1 experiments (`while`, bare statement `match` arms, `from` names, and `?.`/`??`/`?:`; Kriv v1 mode with `bench/reference/kriv-v1.md` and `kriv-v1`; all four features reverted), the v1 Phase 3 adaptation audit, and the v1 Phase 4 final dev gate. Older M5 baselines and post-M5 experiments are in [dev-results-m5.md](../archive/dev-results-m5.md); rejected M6 Phase 1 and Phase 2 detail is in [dev-results-m6.md](../archive/dev-results-m6.md). Report files are listed in [bench/results/README.md](../../bench/results/README.md); plans and outcomes are in the [archive index](../archive/plans/README.md). See [context.md](context.md) for the rules and [m5-report.md](../archive/m5-report.md) for the full M5 results.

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

## v1 Phase 1 while experiment (rejected, 2026-12-25)

The first v1 experiment tests the `while` loop feature in [v1-scope.md](v1-scope.md#1-while-loops) with the locked protocol in [v1-experiments.md](v1-experiments.md): Kriv v1 mode, `bench/reference/kriv-v1.md`, the `kriv-v1` binary, target `KRV-E344`, L = 1, sequential plan (two runs, third only on a split), fixed setting.

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Run 1 | 64.0% (16/25) | 84.0% (21/25) | 36.0% (9/25) | 1.52 | 38 | 36.8% (14/38) | [v1-while-hy4-flash-nothinking.md](../../bench/results/v1/phase1/v1-while-hy4-flash-nothinking.md) |
| Run 2 | 68.0% (17/25) | 92.0% (23/25) | 32.0% (8/25) | 1.20 | 30 | 56.7% (17/30) | [v1-while-repeat2-hy4-flash-nothinking.md](../../bench/results/v1/phase1/v1-while-repeat2-hy4-flash-nothinking.md) |
| Baseline (v0 Phase 0 mean) | 61.3% (15.33/25) | 90.7% (22.67/25) | 37.3% (9.33/25) | 1.40 | 35.0 | 48.6% (51/105) | [M6 Phase 0 repeat baseline](#m6-phase-0-repeat-baseline-2026-12-23) |
| Bar | ≥ 68.0% (17/25) | ≥ 92.0% (23/25) | — | — | — | — | |

- **Target class:** `KRV-E344` is absent from every compile error and round error class in both runs, so its cost is 0 against the baseline mean 4.10 (bar: below 4.10). The model used `while` in 15 of 25 final solutions in each run, and no `while` condition error was left at final. Secondary condition classes: `KRV-E305` cost 0.48 (3 failed-check occurrences, 2 tasks: `eval-expr` and `mini-interpreter`) in run 1 and absent in run 2; `KRV-E306` absent in both runs.
- **Run 1:** missed the keep rule. One-try 16/25 is below 17/25, final pass 21/25 is below 23/25, and two stable-pass tasks failed: `chess-move-validator` (4 rounds, final `runtime-error`, `KRV-R001`) and `http-create-order` (4 rounds, final `compile-error-no-fix`); the other failures are `json-patch-apply` (3 rounds, `test-failure`) and `sql-select` (4 rounds, `compile-error-no-fix`).
- **Run 2:** missed the keep rule on the stable-pass bar. It met the target bar (cost 0), one-try (17/25), and final pass (23/25), but stable-pass task `http-create-order` failed (4 rounds, final `compile-error-no-fix`); `json-patch-apply` also failed (3 rounds, `compile-error-no-fix`).
- **Rounds:** Run 1 causes: 30 `compile-error-no-fix`, 4 `test-failure`, 2 `runtime-error`, 2 `compile-error-with-fix`. Run 2 causes: 23 `compile-error-no-fix`, 4 `runtime-error`, 3 `compile-error-with-fix`.
- **Decision:** reject the `while` feature under the keep rule. Neither run passes on its own, so there is no third run. Both runs pass the target-class bar, but run 1 misses one-try and final pass and fails two stable-pass tasks, and run 2 fails one stable-pass task. The `while` delta is reverted from the v1 files: v1 reference, catalog (`KRV-E344` and the `KRV-E333` needed text), compiler paths, and tests are back to the v0 rules, the v1 catalog and counts are regenerated, and `bench/reference/kriv-v1.md` is synced again. The v1 files, generator, verifier, `kriv-v1` binary, and harness `--kriv-v1` mode stay for the next locked experiment. The v0 Phase 0 baseline stays current. Held-out v2 was not run.

## v1 Phase 1 bare statement match arms experiment (rejected, 2026-12-25)

Experiment 2 tests bare statement `match` arms in [v1-later-features.md](v1-later-features.md#2-bare-statement-match-arms) with the locked protocol in [v1-experiments.md](v1-experiments.md): Kriv v1 mode, `bench/reference/kriv-v1.md`, the `kriv-v1` binary with that feature, baseline v0 Phase 0 (unchanged after the `while` reject), L = 1, sequential plan, fixed setting. Target: `KRV-E007` `roundsCost` below the baseline mean (5.76) and failed-check `expected expression, found return|fail|if` messages below the baseline mean 22.0 per run.

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Run 1 | 68.0% (17/25) | 84.0% (21/25) | 48.0% (12/25) | 1.16 | 29 | 48.3% (14/29) | [v1-match-arms-hy4-flash-nothinking.md](../../bench/results/v1/phase1/v1-match-arms-hy4-flash-nothinking.md) |
| Run 2 | 68.0% (17/25) | 88.0% (22/25) | 40.0% (10/25) | 1.32 | 33 | 48.5% (16/33) | [v1-match-arms-repeat2-hy4-flash-nothinking.md](../../bench/results/v1/phase1/v1-match-arms-repeat2-hy4-flash-nothinking.md) |
| Baseline (v0 Phase 0 mean) | 61.3% (15.33/25) | 90.7% (22.67/25) | 37.3% (9.33/25) | 1.40 | 35.0 | 48.6% (51/105) | [M6 Phase 0 repeat baseline](#m6-phase-0-repeat-baseline-2026-12-23) |
| Bar | ≥ 68.0% (17/25) | ≥ 92.0% (23/25) | — | — | — | — | |

- **Target class:** `KRV-E007` cost is 3.98 in run 1 and 3.26 in run 2, both below the 5.76 baseline mean. Statement-arm messages are 8 in run 1 (5 first-check messages, 2 first-check tasks: `chess-move-validator`, `next-birthday`) and 2 in run 2 (2 first-check messages, 1 task: `next-birthday`), both below the 22.0 baseline mean (baseline first-check mean 13.3; baseline per-run counts 24 / 29 / 13).
- **Run 1:** missed the keep rule. One-try 17/25 met the bar, but final pass 21/25 is below 23/25 and stable-pass task `chess-move-validator` failed (4 rounds, final `runtime-error`, `KRV-R001`). Other failures: `eval-expr` (4 rounds, `test-failure`), `json-patch-apply` (4 rounds, `test-failure`), `mini-interpreter` (4 rounds, `compile-error-no-fix`, `KRV-E315`).
- **Run 2:** missed the keep rule. One-try 17/25 met the bar, but final pass 22/25 is below 23/25 and stable-pass task `next-birthday` failed (4 rounds, `compile-error-no-fix`; final classes `KRV-E007`, `KRV-E315`, `KRV-E313`, `KRV-E101`, `KRV-E303`, `KRV-E305`, `KRV-E321`). Other failures: `json-patch-apply` (3 rounds, `compile-error-no-fix`, `KRV-E319`), `mini-interpreter` (3 rounds, `compile-error-no-fix`, `KRV-E007`).
- **Rounds:** Run 1 causes: 22 `compile-error-no-fix`, 5 `test-failure`, 1 `runtime-error`, 1 `compile-error-with-fix`. Run 2 causes: 21 `compile-error-no-fix`, 6 `test-failure`, 4 `runtime-error`, 2 `compile-error-with-fix`.
- **Decision:** reject bare statement `match` arms under the keep rule. Both runs met one-try and both target bars, but both missed final pass and each failed a stable-pass task, so no third run. The delta is reverted from the v1 files (parser and formatter paths, tests, v1 reference, token counts, and `bench/reference/kriv-v1.md` sync); the v1 scaffold stays, the v0 Phase 0 baseline stays current, and held-out v2 was not run.

## v1 Phase 1 from name experiment (rejected, 2026-12-25)

Experiment 3 tests `from` as a field, parameter, or local name in [v1-later-features.md](v1-later-features.md#3-from-as-a-field-parameter-or-local-name) with the locked protocol in [v1-experiments.md](v1-experiments.md): Kriv v1 mode, `bench/reference/kriv-v1.md`, the `kriv-v1` binary with that feature, baseline v0 Phase 0 (unchanged after the two rejects), L = 1, sequential plan, fixed setting. Target: `KRV-E007` `roundsCost` below the baseline mean 5.7567 and failed-check `KRV-E007` messages ending `found from` below the baseline mean 8.3 per run.

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Run 1 | 48.0% (12/25) | 88.0% (22/25) | 28.0% (7/25) | 1.60 | 40 | 45.0% (18/40) | [v1-from-name-hy4-flash-nothinking.md](../../bench/results/v1/phase1/v1-from-name-hy4-flash-nothinking.md) |
| Run 2 | 60.0% (15/25) | 88.0% (22/25) | 28.0% (7/25) | 1.44 | 36 | 50.0% (18/36) | [v1-from-name-repeat2-hy4-flash-nothinking.md](../../bench/results/v1/phase1/v1-from-name-repeat2-hy4-flash-nothinking.md) |
| Baseline (v0 Phase 0 mean) | 61.3% (15.33/25) | 90.7% (22.67/25) | 37.3% (9.33/25) | 1.40 | 35.0 | 48.6% (51/105) | [M6 Phase 0 repeat baseline](#m6-phase-0-repeat-baseline-2026-12-23) |
| Bar | ≥ 68.0% (17/25) | ≥ 92.0% (23/25) | — | — | — | — | |

- **Target class:** `found from` messages are 0 in both runs (baseline mean 8.3; baseline per-run counts 7 / 10 / 8, and 1 / 2 / 1 task-runs had one, versus 0 in both runs). `KRV-E007` cost is 5.7595 in run 1, which is not below the baseline mean 5.7567, and 6.81 in run 2, so both runs miss the cost bar.
- **Run 1:** missed the keep rule. One-try 12/25 is below 17/25, final pass 22/25 is below 23/25, and stable-pass tasks failed: `ledger-engine` (4 rounds, final `compile-error-no-fix`, `KRV-E324`) and `poker-eval` (4 rounds, final `test-failure`, `KRV-T001`). Other failure: `eval-expr` (3 rounds, `compile-error-no-fix`, `KRV-E007`).
- **Run 2:** missed the keep rule. One-try 15/25 is below 17/25, final pass 22/25 is below 23/25, and stable-pass task `http-create-order` failed (4 rounds, final `compile-error-no-fix`, `KRV-E007`). Other failures: `json-patch-apply` (4 rounds, `test-failure`, `KRV-T001`), `mini-interpreter` (4 rounds, `compile-error-no-fix`, `KRV-E007`).
- **Rounds:** Run 1 causes: 31 `compile-error-no-fix`, 7 `test-failure`, 2 `runtime-error`. Run 2 causes: 27 `compile-error-no-fix`, 5 `test-failure`, 2 `runtime-error`, 2 `compile-error-with-fix`.
- **Decision:** reject the `from` name feature under the keep rule. Neither run passes (both miss the one-try, final-pass, and `KRV-E007` cost bars and each fails stable-pass tasks), so no third run. The delta is reverted from the v1 files (parser paths, tests, v1 reference, `KRV-E107` rule note, token counts, generated tables, and `bench/reference/kriv-v1.md` sync); the v1 scaffold stays, the v0 Phase 0 baseline stays current, and held-out v2 was not run. Phase 1 experiments 1-3 are complete; Experiment 4 (Phase 2) was next from its locked entry.

## v1 Phase 2 null forms experiment (rejected, 2026-12-25)

Experiment 4 tests `?.`, `??`, and `?:` from [v1-later-features.md](v1-later-features.md) with the locked protocol in [v1-experiments.md](v1-experiments.md): Kriv v1 mode, `bench/reference/kriv-v1.md`, the `kriv-v1` binary with that feature, baseline v0 Phase 0 (unchanged after the three Phase 1 rejects), L = 1, sequential plan, fixed setting. Target: `KRV-E324` `roundsCost` below the baseline mean 4.275 (Phase 0 costs 1.33 / 4.71 / 6.78; listed as 4.27).

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Run 1 | 56.0% (14/25) | 72.0% (18/25) | 32.0% (8/25) | 1.88 | 47 | 36.2% (17/47) | [v1-null-forms-hy4-flash-nothinking.md](../../bench/results/v1/phase2/v1-null-forms-hy4-flash-nothinking.md) |
| Run 2 | 48.0% (12/25) | 76.0% (19/25) | 32.0% (8/25) | 1.68 | 42 | 42.9% (18/42) | [v1-null-forms-repeat2-hy4-flash-nothinking.md](../../bench/results/v1/phase2/v1-null-forms-repeat2-hy4-flash-nothinking.md) |
| Baseline (v0 Phase 0 mean) | 61.3% (15.33/25) | 90.7% (22.67/25) | 37.3% (9.33/25) | 1.40 | 35.0 | 48.6% (51/105) | [M6 Phase 0 repeat baseline](#m6-phase-0-repeat-baseline-2026-12-23) |
| Bar | ≥ 68.0% (17/25) | ≥ 92.0% (23/25) | — | — | — | — | |

- **Target class:** `KRV-E324` cost is 0 in run 1 (absent) and 1.33 in run 2 (3 occurrences, 2 tasks), both below the 4.275 baseline mean. Both runs meet the target bar. `KRV-E001` messages with `?` are 0 in both runs (the code is absent; baseline Phase 0 10). `KRV-E319` cost is 1.0 in run 1 (4 occurrences, 1 task) and 1.5 in run 2 (3 occurrences, 2 tasks), below the 2.80 baseline mean. New codes: `KRV-E349`, `KRV-E351`, and `KRV-E352` are absent in both runs; `KRV-E350` (`??` needs a nullable left) is the largest class in both runs: cost 11.08 (25 occurrences, 7 tasks, 10 primary rounds) in run 1 and 9.29 (20 occurrences, 7 tasks) in run 2. The raw check logs name non-nullable left types: `Int`, `String`, `Json`, `Tokens`, `PatchResult`, `LruEntry`, `Node`, and `[Int]`. In the final source text, `??` appears in 6 tasks in run 1 (3 passing) and 5 in run 2 (2 passing); `?.` appears in none, and `?:` appears only in `chess-move-validator`.
- **Run 1:** missed the keep rule. One-try 14/25 is below 17/25, final pass 18/25 is below 23/25, and four stable-pass tasks failed: `chess-move-validator`, `cron-next`, `http-create-order`, and `next-birthday` (all 4 rounds, final `compile-error-no-fix`; the final classes include `KRV-E350` in `chess-move-validator`). Other failures: `json-patch-apply`, `mini-interpreter`, `sql-select` (all 4 rounds, final `compile-error-no-fix`).
- **Run 2:** missed the keep rule. The run was stopped by a runner restart during workspace setup and resumed with the same command and work directory; finished tasks were skipped, and the report keeps the original manifest settings. One-try 12/25 is below 17/25, final pass 19/25 is below 23/25, and three stable-pass tasks failed: `chess-move-validator` (3 rounds, final `runtime-error`, `KRV-R001`/`KRV-T001`), `next-birthday` (4 rounds, final `compile-error-no-fix`, `KRV-E319`/`KRV-E350`), and `read-config` (3 rounds, final `compile-error-no-fix`, `KRV-E007`/`KRV-E313`/`KRV-E101`/`KRV-E303`). Other failures: `json-patch-apply` (4 rounds, `compile-error-no-fix`), `mini-interpreter` (4 rounds, `compile-error-no-fix`, `KRV-E324`), `sql-select` (4 rounds, final `runtime-error`, `KRV-R001`/`KRV-T003`).
- **Rounds:** Run 1 causes: 38 `compile-error-no-fix`, 7 `test-failure`, 1 `runtime-error`, 1 `compile-error-with-fix`. Run 2 causes: 36 `compile-error-no-fix`, 4 `runtime-error`, 2 `test-failure`.
- **Decision:** reject the null forms feature under the keep rule. Neither run passes (both miss one-try and final pass and fail stable-pass tasks), so no third run. Both runs meet the target-class bar, but `KRV-E324` is low while agents write `??` on non-nullable values instead, which adds the large `KRV-E350` cost; `?.` and `?:` barely appear in final solutions. The delta is reverted from the v1 files (lexer, parser, AST, checker, formatter, codegen, tests, v1 reference, catalog rows `KRV-E349`-`KRV-E352`, token counts, generated tables, and `bench/reference/kriv-v1.md` sync); the v1 scaffold stays, the v0 Phase 0 baseline stays current, and held-out v2 was not run. All four locked experiments are complete with no kept feature; Phase 3 from [v1-later-phases.md](v1-later-phases.md) is next.

## v1 Phase 3 adaptation audit (2026-12-25)

The audit uses the eight v1 dev reports (200 task-runs): the six Phase 1 runs (`v1-while`, `v1-match-arms`, `v1-from-name`, and repeats) and the two Phase 2 runs (`v1-null-forms`, and repeat). Each run had one feature delta active; all four deltas are rejected and reverted, so the current v1 rules equal v0. Numbers come from the full report JSON (`checkLog` compile errors, round records, and final solutions). No run was made.

Headline over the eight runs: one-try 60.0% (120/200), final pass 84.0% (168/200), first draft 34.5% (69/200), mean fix rounds 1.48 (295/200), fix success 44.7% (132/295). Of the 131 first-draft misses, the primary classes are `KRV-E344` 47, `KRV-E007` 44, `KRV-T001` 9, `KRV-E324` 7, `KRV-E332` 6, `KRV-E001` 4, `KRV-E319` 3, `KRV-E317` 3, `KRV-E006` 2, `KRV-E350` 2, and `KRV-E316`, `KRV-E303`, `KRV-R003`, `KRV-R001` 1 each. `KRV-E344` appears only in the six runs without the `while` delta; `KRV-E350` only in the two null-forms runs.

Class costs over the eight reports (mean, range, failed-check occurrences, report-task runs with the class in a failed check, first-draft primary):

| Class | Mean cost | Range | Occurrences | Task-runs | First-draft primary |
| --- | ---: | --- | ---: | ---: | ---: |
| `KRV-E007` | 5.28 | 3.26–6.81 | 143 | 72 | 44 |
| `KRV-E344` | 4.37 | 0.00–7.27 | 54 | 53 | 47 |
| `KRV-T001` | 4.19 | 0.50–7.00 | 42 | 28 | 9 |
| `KRV-E303` | 3.35 | 1.65–5.20 | 104 | 55 | 1 |
| `KRV-E319` | 2.62 | 1.00–4.70 | 44 | 25 | 3 |
| `KRV-E350` | 2.55 | 0.00–11.08 | 45 | 14 | 2 |
| `KRV-E324` | 2.40 | 0.00–5.50 | 37 | 19 | 7 |
| `KRV-E101` | 1.79 | 0.78–3.87 | 73 | 42 | 0 |
| `KRV-E313` | 1.72 | 0.25–3.08 | 68 | 36 | 0 |
| `KRV-E332` | 0.75 | 0.00–1.00 | 6 | 6 | 6 |

Occurrences count failed checks that contain the class. `KRV-E350` costs 11.08 and 9.29 in the two null-forms runs and 0 elsewhere; `KRV-E344` costs 0 in the two `while` runs.

### Arrow functions and closures — no closures in v1

- Actual `=>` tokens (`expected newline, found =>`): 140 error-message occurrences in 66 failed checks across all eight reports (128 in 59 checks before the final check); 52 in first checks, across 25 first-check task-runs in six tasks (`chess-move-validator`, `read-config`, `sql-select`, `validate-user`, `http-get-user`, `json-patch-apply`).
- All 66 failed checks with a `=>` token across all rounds trace to match-arm or pattern syntax: 40 statement `match` arms with bare `return`/`fail`/`if`, 14 assignments used as a match-arm expression (`pat => x = ...`), 12 unqualified named-variant patterns (`Found { ... }`); 0 other. First checks split 16/6/3. The 34 later non-final checks are 26 statement or assignment arm cascades in seven tasks and 8 `json-patch-apply` pattern or arm errors.
- No first draft, later round, or passing final solution has a genuine arrow function. The 684 final-solution lines with `=>` follow match-arm syntax; seven failed final solutions still end with match-arm or pattern `=>` errors (12 messages in 7 final checks). This matches the M6 Phase 1 `KRV-E346` diagnostic (two hits in run 1, both statement-arm cascades; none in run 2).
- One first-draft task-run (`sql-select`, `while` run 1) wrote a parenthesized type (`expected type, found (` four times); it cleared after one edit.
- **Decision:** record "no closures in v1." No arrow functions, function values, or partial closure syntax; do not scope a closure change.

### Unchecked `as` casts — keep out

- `found as` messages: 85 error-message occurrences in 32 failed checks in 13 task-runs across all eight reports; 29 first-check occurrences in 11 task-runs across three tasks (`mini-interpreter` in all eight runs, `eval-expr` in two, `rle-codec` in one).
- `as` is the first error in 4 first-draft misses (`mini-interpreter` in both `while` runs, `eval-expr` `while` repeat 2, `rle-codec` `while` run 1). It sits inside `KRV-E007` and is not a top class cost.
- Three failed final solutions still contain an `as` cast (`eval-expr` from-name run 1; `mini-interpreter` from-name repeat 2 and match-arms repeat 2); no passing final solution uses `as`.
- **Decision:** keep unchecked `as` casts out. `match` and narrowing express these cases. Revisit only if a later log shows a top cost that checked conversion cannot express.

### Library adaptation — no comparator sort or special helper

- `KRV-E332` (`sort is not available on [[Int]]`): 6 failed-check occurrences in 6 first-check task-runs, all in one task (`merge-intervals`), in 6 of 8 reports; first-draft primary in all 6; cost 1.0 in each affected run (mean 0.75 over 8).
- `merge-intervals` passes in all eight runs and clears `KRV-E332` in 1–2 rounds.
- **Decision:** no v1 list helper and no `[[Int]]` special case. A comparator sort needs function values, and closures are out; keep the current rule and loop recovery.

### Other TypeScript forms — measured; add none

| Form | Measured in v1 first drafts | Decision |
| --- | --- | --- |
| C-style `for` | 0 (no `expected loop variable` messages; the `found for` messages are `expected top-level declaration, found for` cascades in `http-create-order` (six runs) and `chess-move-validator` (null-forms repeat 2)) | Add none |
| Destructuring | 0 (no `expected variable`, `parameter`, or `field name, found {` or `[`) | Add none |
| `switch`, `const` | 0 | Add none |
| `&&`, `||`, `++` | 0 | Add none |
| `+=` / `-=` (message `expected expression, found =`) | 2 task-runs (`diff-lines`, both `while` runs; 12 first-check occurrences, on the `=` after the operator; the same lines end as `x = x + 1` or `j = j - 1`) | Add none |
| `===` / `!==` | 0 | Add none |
| `!` | 1 task-run (`eval-expr`, match-arms run 1; 11 first-check occurrences; first error `KRV-E001`) | Add none |
| Template strings | 0 (no backtick `KRV-E001`) | Add none |
| `?` (rejected null forms) | 3 task-runs (`eval-expr` `while` run 32, `json-patch-apply` match-arms repeat 2 7, `chess-move-validator` `while` repeat 2 3; 42 first-check occurrences) | Stays with rejected Experiment 4 |

Other root forms seen, all cleared after one edit: `[a..b]` slice syntax in 2 task-runs (`json-patch-apply`, null-forms run and `while` repeat 2; 3 occurrences each); `loop { ... }` in 1 task-run (`eval-expr`, null-forms repeat 2; 2 occurrences plus `break`); ``expected function body `{`, found fn`` in 2 task-runs (`mini-interpreter`, from-name and match-arms repeat 2; 4 occurrences each).

**Decision:** no new form and no alias layer. The named forms measure 0 or 1 task-run, and no named target class or cost supports a pre-registered experiment. Add a form only with a named target class and a pre-registered experiment.

### Remaining type-rule costs — keep the explicit rules

| Class | v1 mean (range) | Phase 0 mean | First-draft primary | v1 reference rule | Decision |
| --- | --- | ---: | ---: | --- | --- |
| `KRV-E303` missing return paths | 3.35 (1.65–5.20) | 4.2 | 1 | "result functions return on every path (KRV-E303)" | Keep the explicit-return rule; no implicit returns |
| `KRV-E313` match coverage | 1.72 (0.25–3.08) | 2.4 | 0 | "Union match covers every variant; literal match needs `_` or a binding." | Keep exhaustive `match`; no default arm |
| `KRV-E324` nullable checks | 2.40 (0.00–5.50) | 4.3 | 7 | Null narrowing paragraph | Keep explicit checks and narrowing; no weak null checks or truthiness |
| `KRV-E319` nullable compares | 2.62 (1.00–4.70) | 2.8 | 3 | "`==` needs matching types (or `T \| Null` against `Null`)." | Keep; compare with `null` or `match` |
| `KRV-T001` test failures | 4.19 (0.50–7.00) | 2.7 | 9 | `expect` reports name, line, expected, actual (KRV-T001) | Does not dominate (below `KRV-E007` 5.28 and `KRV-E344` 4.37); record as the next separate problem if syntax costs fall |

All four type rules already have one concise line in the v1 reference. The null-forms runs cut `KRV-E324` to 0.00 and 1.33 but were rejected under the keep rule, so null forms stay rejected. No new language adaptation, and no extra reference prose (the reference is at the token gate; the Phase 2 guide failed the keep rule).

### Task adaptation check — findings recorded; no task change

- **Interface and `Clock` to capability translations (11 tasks):** `log-summary-write`, `rate-limiter`, `retry-backoff`, `seeded-shuffle`, and `ttl-cache` pass the first draft in all eight runs. `cron-next`, `http-create-order`, `http-get-user`, `lru-ttl-cache`, `next-birthday`, and `read-config` miss first drafts on `while`, statement match arms, nullable or type rules, test failures, or string arithmetic; no capability or interface error is a first-draft primary. One secondary `KRV-E205` (unused `time` in `next-birthday`) appears in one first check; it is a fix class. The interface translations cause no measured first-draft errors.
- **`from` renames:** `json-patch-apply` and `shortest-path` have no `found from` messages in any run; the model follows their notes. `chess-move-validator` (not in the Phase 0 `from` note list) uses `from` and `to` in its spec text, and first drafts write `from` as a parameter, local, or field in all six runs without the rejected `from` feature (55 first-check occurrences; first error in four runs). The two `from`-feature runs have none.
- **`ledger-engine` `kind` rename:** no `found type` messages; its 7 first-draft misses are `KRV-E324` (6) and `KRV-E319` (1) nullable costs, not the rename.
- **`merge-intervals`:** the `KRV-E332` `sort` cost above; final pass in all eight runs.
- **Locked held-out v2:** the `unified-diff-apply` note still says Kriv has no `while` loops; record the caveat in Phase 4 and do not edit the suite.

**Phase 3 decision:** no closures in v1; `as` stays out; no comparator sort or special list helper; no new form or alias layer; keep the explicit type rules; record the task adaptation findings with no task, note, test, or held-out change. No code, spec, task, or run changed; v0 stays frozen. Next: Phase 4 (confirm v1 and close), starting with the v1 dev gate in [v1-later-phases.md](v1-later-phases.md#phase-4-confirm-v1-and-close-planned).

## v1 Phase 4 final dev gate (failed, 2026-12-25)

Phase 4 confirmed the v1 files with no accepted feature, then ran the final v1 dev gate from [v1-later-phases.md](v1-later-phases.md#phase-4-confirm-v1-and-close-planned) and [patch-plan.md](patch-plan.md#stage-goal-and-gates). All four locked experiments were rejected and reverted, so the v1 rules equal the v0 rules. The three repeats use the fixed setting in Kriv v1 mode (`--kriv-v1`, `bench/reference/kriv-v1.md`, the `kriv-v1` binary) with report names `v1-final-repeat1-kriv-hy4-flash-nothinking` through `v1-final-repeat3-kriv-hy4-flash-nothinking`, work dirs `bench/runs/<report-name>`, run IDs `kriv-dev-v1-final-repeat<N>-hy4-flash-nothinking`, and results in `bench/results/v1/phase4/`.

### Scaffold confirmation (no accepted feature)

- `node kriv/compiler/tools/gen_tables_v1.mjs` writes no changes; the regenerated v1 tables (`catalog_v1.rs`, `kriv/spec/v1/no-fix.md`, `kriv/spec/v1/counts.md`) match the live v1 sources.
- `kriv/spec/v1/verify.mjs` passes 21/21, including the token gate, keyword list, catalog, stdlib copy, generated-file checks, links, and the `kriv-v1 spec` output (`kriv/target/release/kriv-v1`: 54 signatures, 88 codes, 56 no-fix reasons).
- **Reference:** `kriv/spec/v1/reference.md` is the compressed v0 rules with no feature delta (no `while` keyword, no `from` name exception, no bare statement `match` arm rule, and no `?.`/`??`/`?:` forms). It has 5,952 characters and 908 words, estimated 1,751 tokens under the CI gate `ceil(chars / 3.4)` with the 2,000 budget; measured `cl100k_base` is 1,741 and `o200k_base` is 1,745 (ledger: [kriv/spec/v1/counts.md](../../kriv/spec/v1/counts.md)). `bench/reference/kriv-v1.md` matches the v1 reference plus the v1 stdlib copy.
- **Catalog:** the v1 catalog has the same 88 codes as v0 (73 compile: 17 `fix`, 56 `no-fix` with reasons; 9 runtime; 6 test). The only row difference is the `KRV-E344` reason, which says "Kriv has no `while` loop" where v0 says "v0 has no `while` loop". The retired codes `KRV-E343`, `KRV-E345`-`KRV-E348`, and the rejected Phase 2 codes `KRV-E349`-`KRV-E352` are absent; `KRV-E344` stays with the v0 template and `no-fix` state, and `KRV-E333` keeps the v0 "inside `for`" needed text.
- **Stdlib and counts:** `kriv/spec/v1/stdlib.md` is an exact copy of the frozen v0 file (54 signatures). The v1 counts match v0 except reference size and token counts, which reflect the compressed wording (ledger: [kriv/spec/v1/counts.md](../../kriv/spec/v1/counts.md)).
- **Local checks:** `node check.mjs` passed all 16 checks: whitespace check, Rust workspace tests, release build, `node kriv/spec/verify.mjs`, `node kriv/spec/v1/verify.mjs`, harness tests and type check, and all nine task validations (dev 25/25, heldout 25/25, heldout-v2 12/12 for TypeScript, Kriv v0, and Kriv v1).

### Final dev gate runs

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 64.0% (16/25) | 84.0% (21/25) | 40.0% (10/25) | 1.44 | 36 | 33.3% (12/36) | [v1-final-repeat1-kriv-hy4-flash-nothinking.md](../../bench/results/v1/phase4/v1-final-repeat1-kriv-hy4-flash-nothinking.md) |
| Repeat 2 | 56.0% (14/25) | 92.0% (23/25) | 44.0% (11/25) | 1.32 | 33 | 51.5% (17/33) | [v1-final-repeat2-kriv-hy4-flash-nothinking.md](../../bench/results/v1/phase4/v1-final-repeat2-kriv-hy4-flash-nothinking.md) |
| Repeat 3 | 64.0% (16/25) | 88.0% (22/25) | 32.0% (8/25) | 1.40 | 35 | 48.6% (17/35) | [v1-final-repeat3-kriv-hy4-flash-nothinking.md](../../bench/results/v1/phase4/v1-final-repeat3-kriv-hy4-flash-nothinking.md) |
| **Mean** | **61.3% (15.33/25)** | **88.0% (22/25)** | **38.7% (9.67/25)** | **1.39** | **34.7** | **44.2% (46/104)** | |
| Gate | ≥ 76.0% (19/25) | ≥ 96.0% (24/25) | — | — | — | each run ≥ 92.0% (23/25); no stable-pass failure | |

- **Gate result:** the dev gate fails on every bar. Mean one-try 61.3% is below 76.0%; mean final pass 88.0% is below 96.0%; repeats 1 (84.0%) and 3 (88.0%) are below the 92.0% single-run floor; and every repeat fails stable-pass tasks. One-try matches the v0 Phase 0 baseline (61.3%; range 60.0-64.0%), but final pass 88.0% is slightly below the baseline mean 90.7% (range 88.0-92.0%), repeat 1 (84.0%) is below the baseline range, and every repeat fails stable-pass tasks that passed in all three Phase 0 repeats. The result is far below TypeScript (90.7% one-try, 97.3% final pass), as expected because v1 rules equal v0 rules with no accepted feature.
- **Stable-pass failures:** repeat 1 failed `http-get-user`, `ledger-engine`, and `read-config`; repeat 2 failed `http-create-order`; repeat 3 failed `next-birthday` and `read-config`. All five are new failures versus Phase 0, where all 21 stable-pass tasks passed in every repeat.
- **Recovered and changed tasks:** among the four tasks that failed a Phase 0 repeat, `mini-interpreter` and `eval-expr` passed in all three Phase 4 repeats, `sql-select` passed repeats 2 and 3 (it still failed repeat 1), and `json-patch-apply` passed repeat 1 and failed repeats 2 and 3.
- **Failures:** repeat 1 failed `http-get-user` (4 rounds, final `compile-error-no-fix`; `KRV-E303`, `KRV-E324`), `ledger-engine` (4 rounds, final `compile-error-no-fix`; `KRV-E007`, `KRV-E313`, `KRV-E101`, `KRV-E303`), `read-config` (4 rounds, final `compile-error-no-fix`; `KRV-E007`, `KRV-E313`, `KRV-E101`, `KRV-E303`), and `sql-select` (4 rounds, final `runtime-error`; `KRV-R001`). Repeat 2 failed `http-create-order` (4 rounds, final `compile-error-no-fix`; `KRV-E315`, `KRV-E101`) and `json-patch-apply` (4 rounds, final `compile-error-no-fix`; `KRV-E315`). Repeat 3 failed `json-patch-apply` (4 rounds, final `compile-error-no-fix`; `KRV-E315`, `KRV-E101`, `KRV-E324`), `next-birthday` (4 rounds, final `compile-error-no-fix`; `KRV-E319`, `KRV-E305`, `KRV-E325`), and `read-config` (3 rounds, final `compile-error-no-fix`; `KRV-E007`, `KRV-E305`, `KRV-E326`, `KRV-E312`, `KRV-E310`, `KRV-E307`).
- **Rounds:** repeat 1 causes: 30 `compile-error-no-fix`, 3 `runtime-error`, 3 `test-failure`. Repeat 2: 31 `compile-error-no-fix`, 1 `runtime-error`, 1 `test-failure`. Repeat 3: 29 `compile-error-no-fix`, 2 `runtime-error`, 4 `test-failure`.
- **Class costs (mean over the three repeats):** `KRV-E007` 6.43 (6.93 / 6.85 / 5.50), `KRV-E344` 4.95 (4.82 / 3.53 / 6.50), `KRV-E303` 3.06 (3.62 / 3.52 / 2.05), `KRV-E324` 2.89 (3.45 / 2.42 / 2.79), `KRV-T001` 2.67 (3.00 / 1.00 / 4.00), `KRV-E313` 2.48 (2.62 / 3.15 / 1.68), `KRV-E319` 2.30 (3.28 / 1.83 / 1.79), `KRV-E101` 2.29 (2.40 / 2.68 / 1.79), and `KRV-E332` 1.00 in each repeat. First-draft primary classes over the 75 task-runs: `KRV-E344` 23, `KRV-E007` 14, `KRV-E324` 3, `KRV-E332` 3, `KRV-E001` 2, `KRV-T001` 1 (46 first-draft misses).

**Phase 4 decision:** the dev gates failed, so held-out v2 was not run and stays locked. No v1 feature is accepted (all four experiments were rejected and reverted), so there is no feature to drop or revert; v1 closes with no accepted feature and no freeze, the v1 plan is complete and kept active pending a new plan, v0 stays frozen and current, and any further language work starts a new plan. The recorded task-note caveat stays accurate: the locked held-out v2 `unified-diff-apply` note says Kriv has no `while` loops, which is true for the current v0 rules; the suite was not edited. Do not retry the rejected features without a new plan.

## G1 core syntax set Phase 2 (2027-01-01)

The G1 core syntax set growth plan (set 1: `while`, bare statement `match` arms, `from` names, and `?.`/`??`/`?:`) ran its design review and three pre-registered dev repeats in Kriv v1 mode, then applied the growth gate in [language-target.md](language-target.md#growth-gate) and the bars in the [archived G1 plan](../archive/plans/2027-01-01-g1-core-syntax-set.md#phase-2-result-2027-01-01). The runs use the fixed setting in Kriv v1 mode (`--kriv-v1`, `bench/reference/kriv-v1.md`, the `kriv-v1` binary) with report names `g1-core-syntax-repeat1-kriv-hy4-flash-nothinking` through `g1-core-syntax-repeat3-kriv-hy4-flash-nothinking`, work dirs `bench/runs/<report-name>`, run IDs `kriv-dev-g1-core-syntax-repeat<N>-hy4-flash-nothinking`, and results in `bench/results/g1/`.

### Design review (2027-01-01)

- A reviewer read the spec delta, implementation, tests, example program, and cost numbers and confirmed the set keeps the Kriv strengths: explicit `Bool` conditions with no truthiness, explicit `T | Null`, exhaustive `match`, `needs` effects, deterministic tests, structured errors, and one formatter. It also confirmed no form is added without a job and no v0 file changed versus the pre-G1 commit.
- No blocking gap. Non-blocking notes: the locked [v1-later-features.md](v1-later-features.md#v1-spec-delta) page keeps its original "struct-literal" wording while the plan and catalog extend `from` to variant-literal and pattern fields (the implementation follows the plan); `?:` has condition-once evaluation by construction, but the planned tests do not include a side-effecting condition test.
- Cost facts confirmed: reference 6,790 characters, 1,042 words, 1,998 estimated tokens (gate max 6,800 / 1,500 / 2,000; measured `cl100k_base` 2,041 and `o200k_base` 2,045); 873 hand-written changed compiler lines (880 with generated `catalog_v1.rs`); 35 focused tests in `v1_core_syntax.rs` plus the updated `v1.rs` baseline test; four no-fix rows `KRV-E349`-`KRV-E352`, `KRV-E344` removed, `KRV-E107` and `KRV-E333` updated; the example passes 3 tests, is canonical, and is idempotent.

### Dev repeats

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 76.0% (19/25) | 92.0% (23/25) | 52.0% (13/25) | 1.00 | 25 | 44.0% (11/25) | [g1-core-syntax-repeat1-kriv-hy4-flash-nothinking.md](../../bench/results/g1/g1-core-syntax-repeat1-kriv-hy4-flash-nothinking.md) |
| Repeat 2 | 80.0% (20/25) | 96.0% (24/25) | 52.0% (13/25) | 0.88 | 22 | 54.5% (12/22) | [g1-core-syntax-repeat2-kriv-hy4-flash-nothinking.md](../../bench/results/g1/g1-core-syntax-repeat2-kriv-hy4-flash-nothinking.md) |
| Repeat 3 | 72.0% (18/25) | 80.0% (20/25) | 48.0% (12/25) | 1.24 | 31 | 45.2% (14/31) | [g1-core-syntax-repeat3-kriv-hy4-flash-nothinking.md](../../bench/results/g1/g1-core-syntax-repeat3-kriv-hy4-flash-nothinking.md) |
| **Mean** | **76.0% (19.0/25)** | **89.3% (22.33/25)** | **50.7% (12.67/25)** | **1.04** | **26.0** | **47.4% (37/78)** | |
| Baseline (M6 Phase 0 mean) | 61.3% (15.33/25) | 90.7% (22.67/25) | 37.3% (9.33/25) | 1.40 | 35.0 | 48.6% (51/105) | [M6 Phase 0 repeat baseline](#m6-phase-0-repeat-baseline-2026-12-23) |
| Bar | — | mean ≥ 88.0% (22/25); each stable-pass failure needs a found cause and a fix | — | — | — | — | |

- **Rounds by cause:** repeat 1: 20 `compile-error-no-fix`, 2 `test-failure`, 2 `compile-error-with-fix`, 1 `runtime-error`; repeat 2: 18 `compile-error-no-fix`, 2 `runtime-error`, 2 `compile-error-with-fix`; repeat 3: 28 `compile-error-no-fix`, 2 `test-failure`, 1 `compile-error-with-fix`. First-draft causes: repeats 1 and 2: 13 pass, 10 `compile-error-no-fix`, 2 `compile-error-with-fix`; repeat 3: 12 pass, 11 `compile-error-no-fix`, 1 `compile-error-with-fix`, 1 `test-failure`. First-draft primary classes over 75 task-runs: `KRV-E007` 17, `KRV-E350` 10, `KRV-E324` 4, `KRV-E332` 3, `KRV-E316` 1, `KRV-E317` 1, `KRV-T001` 1.
- **Class costs (mean over the three repeats):** `KRV-E350` 8.69 (9.08 / 5.32 / 11.68; 12 / 10 / 25 occurrences; 5 / 5 / 8 tasks), `KRV-E007` 2.71 (2.67 / 2.48 / 2.97), `KRV-E324` 2.28 (1.00 / 3.33 / 2.50), `KRV-E319` 2.12 (2.00 / 1.33 / 3.03), `KRV-E101` 1.97 (1.08 / 1.42 / 3.40), `KRV-T001` 1.50 (2.50 / 0.00 / 2.00), `KRV-E328` 1.17 (1.50 / 0.67 / 1.33), `KRV-E332` 1.00 in each repeat, `KRV-E303` 0.83 (0.75 / 0.65 / 1.10), and `KRV-R001` 0.83 (0.50 / 2.00 / 0.00).
- **`KRV-E350` risk:** the top class in every repeat. It appears in the rounds before all four stable-pass failure occurrences. The locked rule (`??` needs a nullable left, including after narrowing) is unchanged; the runs confirm the cost named in the plan's risk list.

### Stable-pass failures and fixes

The stable-pass set is the 21 dev tasks that passed all three M6 Phase 0 repeats (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`). Each failure below was audited from the full report JSON; each fix was applied to a temp copy of the failing workspace and verified with `./check.sh` (all 10 tests pass), with no task, note, or compiler change.

| Run | Task | Final cause and classes | Found cause | Recorded fix (verified) |
| --- | --- | --- | --- | --- |
| Repeat 1 | `chess-move-validator` | `runtime-error`; `KRV-R001` | Promotion length check used `move.len != 8` on `"e7-e8=Q"` (7 characters) with `slice(6, 8)`, so a legal promotion called `fail "invalid move"`. Rounds 1-4 had compile errors (`KRV-E007`/`KRV-E317`/`KRV-E350`/`KRV-E101`, then `KRV-E007`/`KRV-E350`/`KRV-E101`, then two rounds of `KRV-E350`). | Check length 7 and `slice(6, 7)`; all 10 tests pass. Solution-side bug; no set defect. |
| Repeat 1 | `cron-next` | `compile-error-no-fix`; `KRV-E317` | Last-round rewrite of `parse_uint` used `c[0] - 48` (String minus Int character arithmetic); rounds 1-4 were `KRV-E350`/`KRV-E328` (17 `KRV-E350` in the first check). | Parse digits with `str.parse_int` after the digit checks, and fix the weekday mapping to `(day + 4) % 7`; all 10 tests pass. Solution-side bugs; no set defect. |
| Repeat 3 | `chess-move-validator` | `compile-error-no-fix`; `KRV-E007`, `KRV-E350`, `KRV-E101`, `KRV-E303` | Round 4 had only three `KRV-E350` on non-nullable `String` lefts; the model then removed the `??` right operands and wrote malformed `v ??`, `piece ??`, `target ??` (95 errors). Underlying logic also compared a 2-character square in `file_index`/`rank_index` and used `n != 8` for 7-character promotion moves. | Use the narrowed values directly, read `sq[0]`/`sq[1]` in the index helpers, and check `n != 7`; all 10 tests pass. Solution-side bugs; no set defect. |
| Repeat 3 | `cron-next` | `compile-error-no-fix`; `KRV-E350`, `KRV-E328` | After `if v == null { return ... }` narrowed `v` to `Int`/`[Bool]`, the model wrote `v ?? 0` and `v ?? []` (non-nullable left, plus `[]` without an expected type); the weekday mapping was also off by one. | Return the narrowed `v` directly after the null check and use `(day + 4) % 7`; all 10 tests pass. Solution-side bugs; no set defect. |

- **Other failures (non-stable tasks, audited):** repeat 2 `json-patch-apply` (4 rounds, final test-failure `KRV-T001`: `"invalid pointer"` expected, `"not found"` returned); repeat 3 `json-patch-apply` (same test and mismatch), `mini-interpreter` (4 rounds, final `KRV-E350` on a non-nullable `Int` left), and `sql-select` (4 rounds, final test-failure `KRV-T001`: ordering column result order differs). These four tasks are not in the stable-pass set.
- **Recovered and passed tasks:** `eval-expr` passed all three repeats (it failed one Phase 0 repeat); `json-patch-apply` passed repeat 1; `mini-interpreter` passed repeats 1 and 2; `sql-select` passed repeats 1 and 2. All 21 stable-pass tasks passed in at least one repeat; 19 passed all three, and `chess-move-validator` and `cron-next` passed repeat 2.

### Growth gate and decision

- **Gate:** exact spec delta (Phase 1); tests pass (35 focused tests plus the updated `v1.rs` baseline test; full `node check.mjs` passed all 16 checks before the runs); example program (3 tests, canonical, idempotent); cost fits (reference inside the gate; 873 hand-written changed compiler lines; four new no-fix rows); design review confirmed; and no clear regression (mean final pass 89.3% is in the baseline range 88.0-92.0%; every stable-pass failure has a found cause and a verified fix recorded above).
- **Decision:** keep the core syntax set. Set 1 is `kept` in [language-target.md](language-target.md#target-features-in-order); the plan is archived at [2027-01-01-g1-core-syntax-set.md](../archive/plans/2027-01-01-g1-core-syntax-set.md). All four forms stay in the v1 files; v0 stays frozen; no set or reference wording changed in Phase 2.
- **Caveats:** the dev task notes for `json-patch-apply` and `shortest-path` still say `from` is reserved (notes unchanged per the plan); the locked held-out v2 `unified-diff-apply` note still says Kriv has no `while` loops, and held-out v2 was not run and stays locked. The set's mean final pass 89.3% is at the low end of the baseline range and slightly below the Phase 0 mean 90.7%; repeat 3 is 80.0% (20/25), below the baseline range. The mean bar is met. `KRV-E350` remains the top class cost.
- **Next:** no active plan. Plan growth set 2 (first-class functions and closures) from [language-target.md](language-target.md#target-features-in-order) in a new plan; do not retry rejected work or tune to held-out v2.

## G2 functions and closures Phase 2 (2027-01-01)

The G2 functions and closures growth plan (set 2: function types, lambdas and function values, closures and capture, `needs` with function values, comparison rules, and the four `List` helpers) ran its design review and three pre-registered dev repeats in Kriv v1 mode, then applied the growth gate in [language-target.md](language-target.md#growth-gate) and the bars in the [archived G2 plan](../archive/plans/2027-01-01-g2-functions-and-closures.md#phase-2-result-2027-01-01). The runs use the fixed setting in Kriv v1 mode (`--kriv-v1`, `bench/reference/kriv-v1.md`, the `kriv-v1` binary) with report names `g2-functions-repeat1-kriv-hy4-flash-nothinking` through `g2-functions-repeat3-kriv-hy4-flash-nothinking`, work dirs `bench/runs/<report-name>`, run IDs `kriv-dev-g2-functions-repeat<N>-hy4-flash-nothinking`, and results in `bench/results/g2/`.

### Design review (2027-01-01)

- A reviewer read the spec delta, implementation, tests, example program, and cost numbers and confirmed the set keeps the Kriv strengths: explicit `Bool` conditions with no truthiness, explicit `T | Null`, exhaustive `match`, `needs` effects, deterministic tests, structured errors, and one formatter. It also confirmed no form is added without a job and no v0 file changed versus the pre-G2 commit. No blocking gap.
- Cost facts confirmed: reference 7,643 characters, 1,183 words, 2,248 estimated tokens of the 2,250 v1 budget (max 7,650 characters and 1,500 words; measured `cl100k_base` 2,250 and `o200k_base` 2,254); the four stdlib lines add 526 characters (522 text characters plus four line breaks); 4,695 hand-written lines added or changed, with 46 focused tests in `v1_functions.rs` plus the updated `v1.rs` baseline test; two no-fix rows `KRV-E353` and `KRV-E354`; the example has 3 tests, passes twice, and is formatter-canonical and idempotent. The v1-only budget change to 2,250 is justified; v0 stays at 2,000.

### Dev repeats

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 68.0% (17/25) | 84.0% (21/25) | 56.0% (14/25) | 1.16 | 29 | 37.9% (11/29) | [g2-functions-repeat1-kriv-hy4-flash-nothinking.md](../../bench/results/g2/g2-functions-repeat1-kriv-hy4-flash-nothinking.md) |
| Repeat 2 | 64.0% (16/25) | 80.0% (20/25) | 52.0% (13/25) | 1.24 | 31 | 45.2% (14/31) | [g2-functions-repeat2-kriv-hy4-flash-nothinking.md](../../bench/results/g2/g2-functions-repeat2-kriv-hy4-flash-nothinking.md) |
| Repeat 3 | 68.0% (17/25) | 76.0% (19/25) | 52.0% (13/25) | 1.28 | 32 | 34.4% (11/32) | [g2-functions-repeat3-kriv-hy4-flash-nothinking.md](../../bench/results/g2/g2-functions-repeat3-kriv-hy4-flash-nothinking.md) |
| **Mean** | **66.7% (16.67/25)** | **80.0% (20.0/25)** | **53.3% (13.33/25)** | **1.23** | **30.7** | **39.1% (36/92)** | |
| Baseline (kept G1 Phase 2 mean) | 76.0% (19.0/25) | 89.3% (22.33/25) | 50.7% (12.67/25) | 1.04 | 26.0 | 47.4% (37/78) | [G1 core syntax set Phase 2](#g1-core-syntax-set-phase-2-2027-01-01) |
| Bar | — | mean ≥ 80.0% (20/25); each stable-pass failure needs a found cause and a fix | — | — | — | — | |

- **Rounds by cause:** repeat 1: 26 `compile-error-no-fix`, 1 `test-failure`, 1 `compile-error-with-fix`, 1 `runtime-error`; repeat 2: 28 `compile-error-no-fix`, 2 `compile-error-with-fix`, 1 `runtime-error`; repeat 3: 31 `compile-error-no-fix`, 1 `compile-error-with-fix`. First-draft causes: repeat 1: 14 pass, 10 `compile-error-no-fix`, 1 `compile-error-with-fix`; repeat 2: 13 pass, 10 `compile-error-no-fix`, 2 `compile-error-with-fix`; repeat 3: 13 pass, 11 `compile-error-no-fix`, 1 `compile-error-with-fix`. First-draft primary classes over 75 task-runs: `KRV-E007` 23, `KRV-E350` 7, `KRV-E324` 3, `KRV-E317` 1, `KRV-E319` 1.
- **Class costs (mean over the three repeats):** `KRV-E350` 9.90 (7.96 / 10.53 / 11.21; 20 / 23 / 23 occurrences; 7 / 8 / 7 tasks), `KRV-E007` 4.28 (4.36 / 3.48 / 4.99), `KRV-E319` 2.96 (3.03 / 2.33 / 3.50), `KRV-E101` 2.69 (2.58 / 1.70 / 3.79), `KRV-E303` 2.34 (2.94 / 2.28 / 1.79), `KRV-E324` 1.71 (1.53 / 2.58 / 1.00), `KRV-E317` 0.90 (0.42 / 0.75 / 1.53), and `KRV-E328` 0.83 (0.67 / 1.83 / 0.00). `KRV-E353` and `KRV-E354` did not appear in any run.
- **Use of the set:** `List.sort_by` appears in final solutions for `merge-intervals`, `poker-eval`, and `sql-select` in every repeat (9 task-runs); lambdas appear in `merge-intervals` and `sql-select` every repeat (6 task-runs); a named function value appears in `poker-eval`. `List.map`, `List.filter`, and `List.fold` were not used.

### Stable-pass failures and fixes

The stable-pass set is the 21 dev tasks that passed all three G1 repeats (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`). Each failure below was audited from the full report JSON; each fix was applied to a temp copy of the failing workspace and verified with `./check.sh` (all tests pass), with no task, note, or compiler change.

| Run | Task | Final cause and classes | Found cause | Recorded fix (verified) |
| --- | --- | --- | --- | --- |
| Repeat 1 | `chess-move-validator` | `compile-error-no-fix`; `KRV-E007`, `KRV-E350`, `KRV-E303` | The last round wrote malformed `??` with no right operand (`let pv = v ??`, `let p = piece ??`, `let t = target ??`) after null checks had narrowed those values. The promotion check also required length 8 and sliced `(6, 8)` for the 7-character move `e7-e8=Q`. | Use the narrowed values directly; check length 7 and slice `(6, 7)`; all 10 tests pass. Solution-side bugs; no set defect. |
| Repeat 1 | `next-birthday` | `compile-error-no-fix`; `KRV-E350` | `let n = v ?? 0` after `if v == null { return -1 }` narrowed `v` to `Int`; `??` needs a nullable left. The Feb 29 fallback also moved a non-leap year to the next year instead of Mar 1 of the same year. | Return the narrowed `v`; use Mar 1 in a non-leap year and keep leap-year dates unchanged; all 6 tests pass. Solution-side bugs; no set defect. |
| Repeat 2 | `chess-move-validator` | `runtime-error`; `KRV-R001` | The promotion check required length 8 and sliced `(6, 8)`, so the 7-character legal promotion `e7-e8=Q` failed `invalid move` at runtime. | Check length 7 and slice `(6, 7)`; all 10 tests pass. Solution-side bug; no set defect. |
| Repeat 2 | `cron-next` | `compile-error-no-fix`; `KRV-E350`, `KRV-E328` | Wrote `??` on `digit`, `sn`, `v`, `a`, `b`, and `fields` after null checks had narrowed them; `fields ?? []` also gave `KRV-E328` because the empty list had no expected type. The weekday mapping lacked the `+ 4` offset. | Use the narrowed values directly and `let fs: [String] = fields`; map weekdays with `(day + 4) % 7`; all 10 tests pass. Solution-side bugs; no set defect. |
| Repeat 2 | `next-birthday` | `compile-error-no-fix`; `KRV-E319` | After `if ys == null or ms == null or ds == null { return null }` and `if parts == null { fail }`, the checker narrows the locals to non-null types; later `ys == null ? ...` and `parts == null ? ...` compared non-null values with `Null`. | Use the narrowed values directly (`let y = ys`, `let m = ms`, `let d = ds`, `let p = parts`); all 6 tests pass. Solution-side bugs; no set defect. |
| Repeat 3 | `chess-move-validator` | `compile-error-no-fix`; `KRV-E007`, `KRV-E350`, `KRV-E101` | Wrote malformed `??` with no operand in `valid_piece(v ??)`, `let p = piece ??`, and `(target ??)` after narrowing. Promotion length used 8 for a 7-character move, and `file_index`/`rank_index` treated a two-character square as one character. | Use narrowed values, check length 7 and `promoted` length 7, and read `c[0]`/`c[1]` in the index helpers; all 10 tests pass. Solution-side bugs; no set defect. |
| Repeat 3 | `http-get-user` | `compile-error-no-fix`; `KRV-E315`, `KRV-E101`, `KRV-E303` | `match v { Json.Str { value: s } => s, ... }` used a struct pattern for the `Json.Str(String)` payload, matched `Json.Str` directly on `Json | Null`, and did not return a value from the statement match. | Fail on `null` first, then `match v { Json.Str(s) => return s, _ => fail "invalid user response" }` with a trailing `fail`; all 6 tests pass. Solution-side bugs; no set defect. |
| Repeat 3 | `next-birthday` | `compile-error-no-fix`; `KRV-E007` | Used invalid patterns `Int(v)` on a nullable `Int` and `[Int]` on a list; earlier rounds also had `??` and comparison errors after narrowing. | After the null checks, use the narrowed `ys`, `ms`, `ds`, and `parts` directly; all 6 tests pass. Solution-side bugs; no set defect. |

- **Other failures (non-stable tasks, audited):** repeat 1 `json-patch-apply` (4 rounds, final `compile-error-no-fix`: malformed match arm patterns and cascade `KRV-E007`/`KRV-E313`/`KRV-E110`/`KRV-E101`/`KRV-E303`) and `sql-select` (3 rounds, final `compile-error-no-fix`: `expected = found pos` syntax error at line 191 and cascade `KRV-E007`/`KRV-E303`/`KRV-E101`); repeat 2 `json-patch-apply` (4 rounds, final test-failure `KRV-T001`: 3 of 11 tests fail, wrong `PatchResult.Ok` value and `not found` where `invalid pointer` was expected) and `mini-interpreter` (4 rounds, final `KRV-E350` on a non-nullable `Int` at line 176); repeat 3 `json-patch-apply` (same 3 test failures), `mini-interpreter` (4 rounds, final `KRV-E350` at line 147), and `sql-select` (4 rounds, two `KRV-E007` errors, `expected \`=>\`` at lines 9 and 220). These are not in the stable-pass set.
- **Recovered and passed tasks:** `eval-expr` passed all three repeats (it failed one M6 Phase 0 repeat and is non-stable); `mini-interpreter` passed repeat 1; `sql-select` passed repeat 2; `json-patch-apply` passed no repeat. Of the 21 stable-pass tasks, 17 passed all three repeats, 19 passed at least one, and `chess-move-validator` and `next-birthday` failed all three; `cron-next` passed repeats 1 and 3, and `http-get-user` passed repeats 1 and 2.

### Growth gate and decision

- **Gate:** exact spec delta (Phase 1); tests pass (46 focused tests plus the updated `v1.rs` baseline test; full `node check.mjs` passed all 16 checks before the runs); example program (3 tests, canonical, idempotent); cost fits (reference inside the 2,250-token v1 budget; 4,695 hand-written changed lines; two new no-fix rows); design review confirmed; and no clear regression (mean final pass 80.0% is in the G1 baseline range 80.0-96.0% and meets the pass bar; every stable-pass failure has a found cause and a verified fix recorded above).
- **Decision:** keep the functions and closures set. Set 2 is `kept` in [language-target.md](language-target.md#target-features-in-order); the plan is archived at [2027-01-01-g2-functions-and-closures.md](../archive/plans/2027-01-01-g2-functions-and-closures.md). All forms stay in the v1 files with the 2,250-token v1 reference budget; v0 stays frozen; no set, reference, or compiler change was made in Phase 2.
- **Caveats:** the dev task notes for `seeded-shuffle` and `retry-backoff` still say Kriv has no first-class functions or closures, and the notes for `json-patch-apply` and `shortest-path` still say `from` is reserved (notes unchanged per the plan); held-out v2 was not run and stays locked. The set's mean final pass 80.0% is at the low end of the G1 baseline range and below the G1 mean 89.3%; repeat 3 is 76.0% (19/25), below the range. The mean bar is met. Mean one-try 66.7% and mean fix success 39.1% are below the G1 means (76.0%, 47.4%); a flat or lower one-try rate does not block a growth keep. `KRV-E350` remains the top class cost (mean 9.90).
- **Next:** no active plan. Plan growth set 3 (user generics, interfaces, and type aliases) from [language-target.md](language-target.md#target-features-in-order) in a new plan; do not reopen set 1 or set 2, or tune to held-out v2.

## G3 generics, interfaces, and type aliases Phase 2 (2027-01-01)

The G3 generics, interfaces, and type aliases growth plan (set 3: user generic types and functions, generic interfaces and bounds, and type aliases) ran its design review and three pre-registered dev repeats in Kriv v1 mode, then applied the growth gate in [language-target.md](language-target.md#growth-gate) and the bars in the [archived G3 plan](../archive/plans/2027-01-01-g3-generics-interfaces-and-aliases.md#phase-2-result-2027-01-01). The runs use the fixed setting in Kriv v1 mode (`--kriv-v1`, `bench/reference/kriv-v1.md`, the `kriv-v1` binary) with report names `g3-generics-repeat1-kriv-hy4-flash-nothinking` through `g3-generics-repeat3-kriv-hy4-flash-nothinking`, work dirs `bench/runs/<report-name>`, run IDs `kriv-dev-g3-generics-repeat<N>-hy4-flash-nothinking`, and results in `bench/results/g3/`.

### Design review (2027-01-01)

- A reviewer read the spec delta, implementation, tests, example program, and cost numbers and confirmed the set keeps the Kriv strengths: explicit `Bool` conditions with no truthiness, explicit `T | Null`, exhaustive `match`, `needs` effects, deterministic tests, structured errors, and one formatter. It also confirmed no form is added without a job and no v0 file changed versus the pre-G3 commit `a039f6d`. No blocking gap. Non-blocking notes: stale draft wording in [context.md](context.md), [language-target.md](language-target.md), and [GLOSSARY.md](../../GLOSSARY.md) was fixed in the Phase 2 records, the Phase 1 progress-log line-item breakdown omitted the 3 root `README.md` lines (the 6,621 total is correct), and the reference line "printed expanded" means diagnostic output, not formatter output (recorded here; the reference wording is unchanged).
- Cost facts confirmed: reference 9,168 characters, 1,413 words, 2,697 estimated tokens of the 2,700 v1 budget (max 9,180 characters and 1,500 words; measured `cl100k_base` 2,659 and `o200k_base` 2,666); stdlib unchanged at 58 signatures; 6,621 hand-written lines added or changed, with 48 focused tests in `v1_generics.rs` plus the updated `v1.rs` baseline test and the three-file example; seven no-fix rows `KRV-E355`-`KRV-E361` and the row updates; the example has 3 tests, passes twice, and is formatter-canonical and idempotent. The v1-only budget change to 2,700 is justified; v0 stays at 2,000.

### Dev repeats

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 72.0% (18/25) | 88.0% (22/25) | 48.0% (12/25) | 1.16 | 29 | 51.7% (15/29) | [g3-generics-repeat1-kriv-hy4-flash-nothinking.md](../../bench/results/g3/g3-generics-repeat1-kriv-hy4-flash-nothinking.md) |
| Repeat 2 | 68.0% (17/25) | 92.0% (23/25) | 56.0% (14/25) | 1.12 | 28 | 50.0% (14/28) | [g3-generics-repeat2-kriv-hy4-flash-nothinking.md](../../bench/results/g3/g3-generics-repeat2-kriv-hy4-flash-nothinking.md) |
| Repeat 3 | 68.0% (17/25) | 76.0% (19/25) | 56.0% (14/25) | 1.28 | 32 | 28.1% (9/32) | [g3-generics-repeat3-kriv-hy4-flash-nothinking.md](../../bench/results/g3/g3-generics-repeat3-kriv-hy4-flash-nothinking.md) |
| **Mean** | **69.3% (17.33/25)** | **85.3% (21.33/25)** | **53.3% (13.33/25)** | **1.19** | **29.7** | **42.7% (38/89)** | |
| Baseline (kept G2 Phase 2 mean) | 66.7% (16.67/25) | 80.0% (20.0/25) | 53.3% (13.33/25) | 1.23 | 30.7 | 39.1% (36/92) | [G2 functions and closures Phase 2](#g2-functions-and-closures-phase-2-2027-01-01) |
| Bar | — | mean ≥ 76.0% (19/25); each stable-pass failure needs a found cause and a fix | — | — | — | — | |

- **Rounds by cause:** repeat 1: 23 `compile-error-no-fix`, 3 `compile-error-with-fix`, 3 `test-failure`; repeat 2: 24 `compile-error-no-fix`, 3 `compile-error-with-fix`, 1 `test-failure`; repeat 3: 27 `compile-error-no-fix`, 3 `compile-error-with-fix`, 2 `test-failure`. First-draft causes: repeat 1: 12 pass, 9 `compile-error-no-fix`, 3 `compile-error-with-fix`, 1 `test-failure`; repeat 2: 14 pass, 8 `compile-error-no-fix`, 3 `compile-error-with-fix`; repeat 3: 14 pass, 9 `compile-error-no-fix`, 2 `compile-error-with-fix`. First-draft primary classes over 75 task-runs: `KRV-E007` 28, `KRV-E205` 2, `KRV-E319` 1, `KRV-E324` 1, `KRV-E323` 1, `KRV-E350` 1, `KRV-T001` 1.
- **Class costs (mean over the three repeats):** `KRV-E350` 7.34 (7.66 / 8.13 / 6.23; 20 / 14 / 20 occurrences; 6 tasks in each run), `KRV-E007` 4.68 (4.49 / 3.59 / 5.97), `KRV-E303` 2.72 (2.71 / 2.06 / 3.38), `KRV-T001` 2.00 (3.00 / 1.00 / 2.00), `KRV-E328` 1.76 (1.70 / 1.40 / 2.17), `KRV-E319` 1.52 (2.28 / 1.13 / 1.14), `KRV-E324` 1.46 (0.20 / 2.50 / 1.67), `KRV-E101` 1.19 (1.29 / 0.90 / 1.37), `KRV-E316` 0.98 (0.37 / 1.00 / 1.58), and `KRV-E317` 0.85 (1.33 / 0.63 / 0.58).
- **Use of the set and risk note:** the G3 codes `KRV-E355`-`KRV-E361` did not appear in any run, and no final solution declared an `interface` or a generic type or function. `KRV-E350` (the `??` non-nullable-left error) remains the top class cost in every repeat and appears in rounds before the stable failures. The mean final pass 85.3% is above the G2 mean 80.0%; repeat 3 is 76.0%, at the pass bar.

### Stable-pass failures and fixes

The stable-pass set is the 21 dev tasks used by the G1 and G2 baselines (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`). Each failure below was audited from the full report JSON; each fix was applied to a temp copy of the failing workspace and verified with `./check.sh` (all 10 or 6 tests pass), with no task, note, or compiler change.

| Run | Task | Final cause and classes | Found cause | Recorded fix (verified) |
| --- | --- | --- | --- | --- |
| Repeat 1 | `chess-move-validator` | `runtime-error`; `KRV-R001` | `valid_move_text` required length 8, and `has_promo` checked `move.len == 8`, but promotion moves such as `e7-e8=Q` have length 7, so a legal promotion called `fail "invalid move"`. Earlier rounds were compile errors (`KRV-E007`/`KRV-E317`/`KRV-E350`/`KRV-E101`/`KRV-E303`). | Accept length 7 in `valid_move_text` and set `has_promo = move.len == 7`; all 10 tests pass. Solution-side bug; no set defect. |
| Repeat 1 | `next-birthday` | `compile-error-with-fix`; `KRV-E007`, `KRV-E350`, `KRV-E101`, `KRV-E313`, `KRV-E205` | `let y = ys ?? 0` (and `m`/`d`) used `??` after the null guard narrowed `ys`/`ms`/`ds` to `Int`; the final rewrite also used an invalid `[Int]` pattern in `match parts` and did not narrow `parts` before `parts ?? [0, 0, 0]`. | Use the narrowed `ys`, `ms`, `ds` directly, and replace the match with `if parts == null { fail "invalid date" }` followed by `let p = parts`; all 6 tests pass. Solution-side bugs; no set defect. |
| Repeat 2 | `next-birthday` | `compile-error-no-fix`; `KRV-E007` | Used invalid `Int(v)` patterns on nullable `Int` values and an invalid `[Int]` pattern in `match parts` instead of using the values already narrowed by the null guards. Earlier rounds also had `??` after narrowing. | Use the narrowed `ys`, `ms`, `ds`, and `parts` directly after the null checks; all 6 tests pass. Solution-side bugs; no set defect. |
| Repeat 3 | `chess-move-validator` | `runtime-error`; `KRV-R001` | The promotion parser required length 8 and sliced `move.slice(6, 8)`, so the 7-character move `e7-e8=Q` failed `fail "invalid move"`. Earlier rounds had `KRV-E007`/`KRV-E350`/`KRV-E101`/`KRV-E324`/`KRV-E315`/`KRV-E303`. | Check length 7 and slice `move.slice(6, 7)`; all 10 tests pass. Solution-side bug; no set defect. |
| Repeat 3 | `next-birthday` | `compile-error-no-fix`; `KRV-E350` | `let y = by ?? 0` (and `m`/`d`) used `??` after `if by == null or bm == null or bd == null { fail "invalid date" }` narrowed `by`/`bm`/`bd` to `Int`. Earlier rounds also had `KRV-E007`/`KRV-E303`. | Use the narrowed `by`, `bm`, `bd` directly; all 6 tests pass. Solution-side bug; no set defect. |

- **Other failures (non-stable tasks, audited):** repeat 1 `json-patch-apply` (4 rounds, final `compile-error-no-fix`, `KRV-E324`: nullable `old`/`src`/`val` values used after assigning a fallback inside an `if`, because null narrowing ends on reassignment); repeat 2 `json-patch-apply` (4 rounds, final `test-failure` `KRV-T001`: `reports invalid pointers` expected `invalid pointer` for `/arr/01` but got `not found`, because the rejected leading-zero array index falls through as a missing path); repeat 3 `json-patch-apply` (4 rounds, final `compile-error-no-fix`, `KRV-E350`/`KRV-E303`/`KRV-E101`/`KRV-E319`: many `??` on non-null values after null guards plus undeclared `map`/`list` bindings from match rewrites), `eval-expr` (4 rounds, final `compile-error-no-fix`, `KRV-E350`: `d ?? 0` after `if d != null` narrowed `d` to `Int`), `mini-interpreter` (4 rounds, final `test-failure` `KRV-T001`: in `rejects syntax errors`, `run_program("x = ")` returned `"unknown variable"` instead of `"syntax"` because the undeclared target name was checked before the empty right-hand side), and `sql-select` (4 rounds, final `compile-error-no-fix`, `KRV-E315`/`KRV-E350`/`KRV-E328`: redundant `match` null arms after null guards narrowed values to non-null, and `??`/`[]` on already narrowed values). These are not in the stable-pass set.
- **Recovered and passed tasks:** `eval-expr` passed repeats 1 and 2 (2 rounds each; first draft `KRV-E007` with fix) and failed repeat 3; `mini-interpreter` passed repeats 1 and 2 (4 rounds each; first draft `KRV-E007`) and failed repeat 3; `sql-select` passed repeat 1 (3 rounds) and repeat 2 (0 rounds, first draft) and failed repeat 3; `json-patch-apply` passed no repeat. Of the 21 stable-pass tasks, 19 passed all three repeats, `chess-move-validator` passed repeat 2 only, and `next-birthday` failed all three.

### Growth gate and decision

- **Gate:** exact spec delta (Phase 1); tests pass (48 focused tests plus the updated `v1.rs` baseline test; full `node check.mjs` passed all 16 checks before the runs); example program (3 tests, canonical, idempotent); cost fits (reference inside the 2,700-token v1 budget; 6,621 hand-written changed lines; seven new no-fix rows); design review confirmed; and no clear regression (mean final pass 85.3% is above the G2 baseline range 76.0-84.0% and meets the pass bar; every stable-pass failure has a found cause and a verified fix recorded above).
- **Decision:** keep the generics, interfaces, and type aliases set. Set 3 is `kept` in [language-target.md](language-target.md#target-features-in-order); the plan is archived at [2027-01-01-g3-generics-interfaces-and-aliases.md](../archive/plans/2027-01-01-g3-generics-interfaces-and-aliases.md). All forms stay in the v1 files with the 2,700-token v1 reference budget; the kept G3 Phase 2 three-repeat mean is the current dev baseline (mean final pass 85.3%, mean one-try 69.3%, first draft 53.3%, mean fix rounds 1.19, fix success 42.7%), and the G2 Phase 2 mean remains the prior baseline; v0 stays frozen; no set, reference, or compiler change was made in Phase 2.
- **Caveats:** the dev task notes for `json-patch-apply` and `shortest-path` still say `from` is reserved, the notes for `seeded-shuffle` and `retry-backoff` still say Kriv has no first-class functions or closures, and interface parameters in dev task notes still translate to `needs` capabilities (notes unchanged per the plan); held-out v2 was not run and stays locked. Repeat 3 final pass is 76.0% (19/25), at the pass bar. `KRV-E350` remains the top class cost (mean 7.34); the G3 codes did not appear. A flat or higher one-try rate does not block a growth keep.
- **Next:** no active plan. Plan growth set 4 (numbers and text: decimal numbers (`Float`), math helpers, character and text helpers) from [language-target.md](language-target.md#target-features-in-order) in a new plan; do not reopen sets 1-3, or tune to held-out v2.
