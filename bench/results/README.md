# Baseline reports: what each pair is

This folder holds three report pairs: the two M5 dev-set baselines and one M1 report kept for history. Both M5 runs use the same model (`hy4-flash`), endpoint, reasoning effort (`none`, thinking off), concurrency (4), protocol, and fresh chat per task. Each pair has a readable Markdown report and a JSON file with the same data.

| Report pair | What it is | Result | How to use it |
| --- | --- | --- | --- |
| `baseline-typescript-hy4-flash-nothinking` | M5 TypeScript run on the 25-task dev set. Hosted model `hy4-flash` via the project endpoint, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, TypeScript task files. | One-try rate 96.0% (24/25), first draft pass 80.0% (20/25), mean fix rounds 0.32, final pass rate 96.0% (24/25), 8 fix rounds, fix success rate 50.0% (4/8). Top error class: `test:assertion` (round cost 7.0). | **TypeScript baseline for M5.** Compare it with `baseline-kriv-hy4-flash-nothinking` (same model, reasoning effort, concurrency, and protocol). |
| `baseline-kriv-hy4-flash-nothinking` | M5 Kriv v0 run on the 25-task dev set. Hosted model `hy4-flash` via the project endpoint, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, Kriv task files, `fix` patches offered. | One-try rate 56.0% (14/25), first draft pass 40.0% (10/25), mean fix rounds 1.36, final pass rate 92.0% (23/25), 34 fix rounds, fix success rate 41.2% (14/34). Top error classes: `KRV-E007` (round cost 5.5), `KRV-E303` (5.2), `KRV-T001` (5.0). | **Kriv dev-set baseline for M5.** Compare it with `baseline-typescript-hy4-flash-nothinking`: TypeScript leads on every pass-rate and fix-round measure on the dev set, and neither run hit the ceiling. |
| `baseline-typescript-fresh` | M1 TypeScript run on the 25-task dev set, with a fresh chat per task. Model: `nvidia/nemotron-3.5-lightning:free` via OpenRouter. | One-try rate 76.0% (19/25), mean fix rounds 1.00, final pass rate 80.0% (20/25), 25 fix rounds, 5 tasks failed at the limit. Top error class: `test:assertion` (round cost 10.5). | **M1 TypeScript baseline.** Use it for the error-class decisions in the M1 and M4 docs and `kriv/spec/m0-errors.md`. It is not model-matched to the M5 runs. |

Older reports from mixed models and reasoning settings (the default-thinking M5 pair, the exploratory `hy4-flash` TypeScript runs, and the two subagent history runs) were removed on 2026-12-22. They stay in git history.

The M1 run did not hit a ceiling but used a different model. The M5 pair uses one fixed model and reasoning setting, so it is the fair language comparison: `hy4-flash` with `reasoning_effort=none`. With that setting, neither run hit the ceiling. TypeScript leads on the dev set: one-try rate 96.0% vs 56.0%, first draft pass 80.0% vs 40.0%, mean fix rounds 0.32 vs 1.36, final pass rate 96.0% vs 92.0%. Both runs store `reasoningEffort` and `concurrency` in the manifest and show them in the report header. Still open for M5: the held-out set, the no-fix comparison, and the final short report.

## What is in each pair

- `<name>.md`: the short report for reading.
- `<name>.json`: the same summary plus the per-task check logs and final solutions. Anyone can recompute the numbers and check the work from this file.

See the status section in [../README.md](../README.md) and the stage plan in [../../docs/plan-visual.md](../../docs/plan-visual.md) for more context, and [../../docs/m5-decisions.md](../../docs/m5-decisions.md) for the Kriv translation decisions.
