# Baseline reports: what each pair is

This folder holds seven report pairs: the five main pairs in the table below and two exploratory model runs (`baseline-typescript-hy4-flash`, `baseline-typescript-hy4-flash-nonthinking`). Each pair has a readable Markdown report and a JSON file with the same data.

| Report pair | What it is | Result | How to use it |
| --- | --- | --- | --- |
| `baseline-typescript-v1-ceiling` | First run, on the first version of the dev set, with Freebuff coding subagents. | All 25 tasks passed the first check: 0 fix rounds and no error classes. | History only. It shows the first ceiling. The dev set was then made harder in two waves, replacing 9 tasks in total. |
| `baseline-typescript` | Second run, on the final 25-task dev set, again with Freebuff coding subagents. | All 25 tasks passed the first check: 0 fix rounds and no error classes. | **Provisional** history. The subagents shared this chat's conversation, so this was not a fresh context per task. Do not compare Kriv with it. |
| `baseline-typescript-fresh` | Hosted-model run with a fresh chat per task. Model: `nvidia/nemotron-3.5-lightning:free` via OpenRouter. | One-try rate 76.0% (19/25), mean fix rounds 1.00, final pass rate 80.0% (20/25), 5 tasks failed at the limit. Top error class: `test:assertion` (round cost 10.5). | **M1 TypeScript baseline.** Use it for error-class decisions; it is not model-matched to the Kriv run below. |
| `baseline-typescript-hy4-flash-default` | Model-matched TypeScript run on the 25-task dev set. Hosted model `hy4-flash` via the project endpoint, default reasoning settings, fresh chat per task, TypeScript task files. | One-try rate 100.0% (25/25), mean fix rounds 0.00, final pass rate 100.0% (25/25); all 25 tasks passed the first check. | **Model-matched TypeScript baseline for M5.** Compare it with `baseline-kriv` (same model, endpoint, reasoning settings, and protocol). |
| `baseline-kriv` | First Kriv v0 run on the 25-task dev set. Hosted model `hy4-flash` via the project endpoint, default reasoning settings, fresh chat per task, Kriv task files, `fix` patches offered. | One-try rate 92.0% (23/25), mean fix rounds 0.48, final pass rate 100.0% (25/25), 12 fix rounds, fix success rate 75.0% (9/12). Top error classes: `KRV-E007` (round cost 2.0) and `KRV-T001` (2.0). | **First Kriv number for M5.** Compare it with the model-matched `baseline-typescript-hy4-flash-default` run: TypeScript leads on the dev set (one-try 100.0% vs 92.0%, first draft 100.0% vs 64.0%), and both reach 100.0% final pass. The exploratory `hy4-flash` TypeScript runs are context only. |

The first two runs showed no errors and no fix rounds, so they could not set a target. The third run produced the fix rounds and error classes we need. The fourth run is the model-matched TypeScript baseline for M5; it passed every task on the first check, so it hit the ceiling of the dev set with this model. The fifth run is the first Kriv dev-set number. With the same model and settings, TypeScript leads on the dev set; Kriv reaches the same 100.0% final pass within 4 fix rounds. Still open for M5: the held-out set, the no-fix comparison, and the final short report.

## What is in each pair

- `<name>.md`: the short report for reading.
- `<name>.json`: the same summary plus the per-task check logs and final solutions. Anyone can recompute the numbers and check the work from this file.

See the status section in [../README.md](../README.md) and the stage plan in [../../docs/plan-visual.md](../../docs/plan-visual.md) for more context, and [../../docs/m5-decisions.md](../../docs/m5-decisions.md) for the Kriv translation decisions.
