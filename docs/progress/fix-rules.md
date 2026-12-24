# Rules for new fixes

Rules for v0 safe fixes. V1 feature work follows [v1-scope.md](v1-scope.md) and [v1-experiments.md](v1-experiments.md).

1. Target the no-fix compile classes by round cost: all no-fix classes with cost at least 2.0 on dev, plus classes with cost at least 0.9 on the M5 held-out run. Reassess a low-cost class before spending work on it. A historical held-out cost can select a target; the held-out v2 run only confirms a gain after dev improves. Do not tune a fix to held-out, held-out v2, or a task by name.
2. Add a patch only when it is exact and deterministic and does not need the author's value, branch, or name choice.
3. Do not mark a broad class as `fix` if only a narrow case is safe. Add a narrow fix class and keep the broad class `no-fix` for the other cases.
4. Each fix class needs a repair fixture: `broken/`, `fixed/`, and `error.json` with one error and one patch that gives a clean check. Raw fixture rules are in [repairs/README.md](../../kriv/spec/repairs/README.md).
5. Re-run the dev set after each new fix at the same setting. Apply the current keep rule and gates in [patch-plan.md](patch-plan.md#stage-goal-and-gates). Run held-out v2 once per language after the dev gates pass to confirm a gain.
6. Stop work on a class when it no longer appears at the top of round cost.
