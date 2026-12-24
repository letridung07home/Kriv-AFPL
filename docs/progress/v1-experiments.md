# v1 locked experiments (locked 2026-12-24)

Status: locked in v1 Phase 0 (2026-12-24). Moved from [patch-plan.md](patch-plan.md) on 2026-12-24; the locked text is unchanged apart from link targets and heading levels. Gates and keep rule: [patch-plan.md](patch-plan.md#stage-goal-and-gates). Evidence, spec delta, and reference draft: [v1-scope.md](v1-scope.md).

## Locked experiments

All four experiments use the fixed setting, L = 1 task, and a sequential plan: run 1 and run 2; run a third tie-breaker only when run 1 and run 2 split (one passes, one fails). Keep if both runs pass, reject if neither passes; on a split, decide from the pooled three-run bars (75 task-runs). Do not add, drop, or swap runs after seeing results. A single run passes only when target cost is below the baseline mean, one-try is at least the single-run bar, final pass is at least 23/25 (92.0%), and no stable-pass task fails. Report folders are under `bench/results/v1/`; each report pair uses `<report-name>.md` and `<report-name>.json`; raw work directories are `bench/runs/<report-name>`.

**Baseline for experiment 1 (v0 Phase 0 repeats, locked):** reports `bench/results/m6/phase0/repeat1-kriv-hy4-flash-nothinking`, `repeat2-kriv-hy4-flash-nothinking`, and `repeat3-kriv-hy4-flash-nothinking`. One-try 15 / 16 / 15 (mean 15.33/25), final pass 22 / 23 / 23 (mean 22.67/25), target costs recomputed in [Phase 0 evidence](v1-scope.md#phase-0-evidence). For L = 1: single-run one-try bar `ceil(15.33 + 1) = 17/25`; single-run final pass at least 23/25; no stable-pass failure; pooled one-try at least 46 + 3 = 49/75; pooled final pass at least 68/75; pooled target mean below baseline mean; no stable-pass task fails in two or more runs. The stable-pass set is the 21 v0 tasks above and does not change.

**Baseline refresh rule:** after each kept feature, run three new v1 Kriv baseline repeats at the fixed setting before the next experiment's run 1. Use report names `after-<label>-repeat1-kriv-hy4-flash-nothinking`, `...repeat2...`, `...repeat3...`; work dirs `bench/runs/<report-name>`; run IDs `kriv-dev-after-<label>-repeat<N>-hy4-flash-nothinking`; results folder is the same phase folder as the kept feature. Labels are `while`, `match-arms`, `from-name`, and `null-forms`. Record the baseline in the results folder and in [dev-results.md](dev-results.md), then recompute before the next run 1: target baseline mean from the three reports; one-try single-run bar `ceil(mean + 1)`; pooled one-try bar baseline pooled count + 3; pooled final pass bar baseline pooled count; target-class mean below baseline mean. If a feature is rejected, keep the previous baseline and remove its code and spec delta from v1 before the next experiment.

**Experiment 1 — `while` (Phase 1).**
- Target class: `KRV-E344`. Exact target measure: harness `roundsCost` for `KRV-E344`; because the class is removed from the v1 catalog, it must be absent from every compile error and round error class (absence counts as cost 0, below the 4.10 baseline mean). v0 Phase 0 target costs: 4.65 / 3.79 / 3.87, mean 4.10. Record condition errors `KRV-E305`/`KRV-E306` as secondary measures.
- L = 1; sequential plan; baseline = v0 Phase 0 repeats above; results folder `bench/results/v1/phase1/`.
- Run 1: report `v1-while-hy4-flash-nothinking`; work dir `bench/runs/v1-while-hy4-flash-nothinking`; run ID `kriv-dev-v1-while-hy4-flash-nothinking`.
- Run 2: report `v1-while-repeat2-hy4-flash-nothinking`; work dir `bench/runs/v1-while-repeat2-hy4-flash-nothinking`; run ID `kriv-dev-v1-while-repeat2-hy4-flash-nothinking`.
- Tie-breaker (split only): report `v1-while-repeat3-hy4-flash-nothinking`; work dir `bench/runs/v1-while-repeat3-hy4-flash-nothinking`; run ID `kriv-dev-v1-while-repeat3-hy4-flash-nothinking`.
- If kept: refresh the baseline with `after-while-repeat1-kriv-hy4-flash-nothinking` through `repeat3` in `bench/results/v1/phase1/`, run IDs `kriv-dev-after-while-repeat1-hy4-flash-nothinking` through `repeat3`.

**Experiment 2 — bare statement `match` arms (Phase 1).**
- Target class: `KRV-E007` statement-arm messages. Exact target measure: harness `KRV-E007` `roundsCost` below the current baseline mean (v0 5.76) **and** failed-check occurrences of `expected expression, found return|fail|if` in statement-match arms below the baseline mean (v0 Phase 0 per-run counts 24 / 29 / 13, mean 22.0; pooled baseline 66). First-check statement-arm occurrences (v0 10 / 21 / 9, mean 13.3) and affected first-check tasks (v0 5 / 7 / 5) are recorded as secondary measures. On a split, the pooled mean statement-arm count must be below 22.0 per run (equivalently below 66 over 75 task-runs).
- L = 1; sequential plan; baseline = current v1 baseline (after kept experiment 1, if any; otherwise v0 Phase 0). Recompute the target and bars by the baseline refresh rule before run 1; with the v0 baseline the single-run bars are 17/25 one-try and 23/25 final pass, pooled 49/75 one-try and 68/75 final pass.
- Run 1: report `v1-match-arms-hy4-flash-nothinking`; work dir `bench/runs/v1-match-arms-hy4-flash-nothinking`; run ID `kriv-dev-v1-match-arms-hy4-flash-nothinking`.
- Run 2: report `v1-match-arms-repeat2-hy4-flash-nothinking`; work dir `bench/runs/v1-match-arms-repeat2-hy4-flash-nothinking`; run ID `kriv-dev-v1-match-arms-repeat2-hy4-flash-nothinking`.
- Tie-breaker (split only): report `v1-match-arms-repeat3-hy4-flash-nothinking`; work dir `bench/runs/v1-match-arms-repeat3-hy4-flash-nothinking`; run ID `kriv-dev-v1-match-arms-repeat3-hy4-flash-nothinking`.
- Results folder: `bench/results/v1/phase1/`. If kept: refresh with `after-match-arms-repeat1-kriv-hy4-flash-nothinking` through `repeat3`; run IDs `kriv-dev-after-match-arms-repeat<N>-hy4-flash-nothinking`.

**Experiment 3 — `from` name (Phase 1).**
- Target class: `KRV-E007` `from` name messages. Exact target measure: harness `KRV-E007` `roundsCost` below the current baseline mean (v0 5.76) **and** failed-check `KRV-E007` messages ending `found from` per run below the baseline mean (v0 Phase 0 counts 7 / 10 / 8, mean 8.3; pooled baseline 25). On a split, the pooled mean `found from` count must be below 8.3 per run. Secondary: task-runs with a `found from` message (v0 12/225; Phase 0 1 / 2 / 1).
- L = 1; sequential plan; baseline = current v1 baseline (after kept experiments 1-2, if any; otherwise v0 Phase 0); bars recomputed by the baseline refresh rule before run 1.
- Run 1: report `v1-from-name-hy4-flash-nothinking`; work dir `bench/runs/v1-from-name-hy4-flash-nothinking`; run ID `kriv-dev-v1-from-name-hy4-flash-nothinking`.
- Run 2: report `v1-from-name-repeat2-hy4-flash-nothinking`; work dir `bench/runs/v1-from-name-repeat2-hy4-flash-nothinking`; run ID `kriv-dev-v1-from-name-repeat2-hy4-flash-nothinking`.
- Tie-breaker (split only): report `v1-from-name-repeat3-hy4-flash-nothinking`; work dir `bench/runs/v1-from-name-repeat3-hy4-flash-nothinking`; run ID `kriv-dev-v1-from-name-repeat3-hy4-flash-nothinking`.
- Results folder: `bench/results/v1/phase1/`. If kept: refresh with `after-from-name-repeat1-kriv-hy4-flash-nothinking` through `repeat3`; run IDs `kriv-dev-after-from-name-repeat<N>-hy4-flash-nothinking`.

**Experiment 4 — `?.`, `??`, `?:` (Phase 2).**
- Target class: `KRV-E324` nullable checks. Exact target measure: harness `KRV-E324` `roundsCost` below the current baseline mean (v0 4.27; Phase 0 costs 1.33 / 4.71 / 6.78). Secondary measures, recorded and not separate keep bars: `KRV-E001` messages with `?` (v0 Phase 0 10; seven pre-Phase-2 reports 76; expect 0), `KRV-E319` cost (v0 2.80), and occurrences/costs of the new codes `KRV-E349`-`KRV-E352`.
- L = 1; sequential plan; baseline = current v1 baseline (after kept experiments 1-3, if any; otherwise v0 Phase 0); bars recomputed by the baseline refresh rule before run 1.
- Run 1: report `v1-null-forms-hy4-flash-nothinking`; work dir `bench/runs/v1-null-forms-hy4-flash-nothinking`; run ID `kriv-dev-v1-null-forms-hy4-flash-nothinking`.
- Run 2: report `v1-null-forms-repeat2-hy4-flash-nothinking`; work dir `bench/runs/v1-null-forms-repeat2-hy4-flash-nothinking`; run ID `kriv-dev-v1-null-forms-repeat2-hy4-flash-nothinking`.
- Tie-breaker (split only): report `v1-null-forms-repeat3-hy4-flash-nothinking`; work dir `bench/runs/v1-null-forms-repeat3-hy4-flash-nothinking`; run ID `kriv-dev-v1-null-forms-repeat3-hy4-flash-nothinking`.
- Results folder: `bench/results/v1/phase2/`. If kept: refresh with `after-null-forms-repeat1-kriv-hy4-flash-nothinking` through `repeat3`; run IDs `kriv-dev-after-null-forms-repeat<N>-hy4-flash-nothinking`.

All report names, work directories, and run IDs above are new; none exists in the repository now. No experiment starts without this entry; these entries are locked as of 2026-12-24.
