# Baseline reports: why there are three pairs

This folder holds three report pairs from three runs. Each pair has a readable Markdown report and a JSON file with the same data. Only the newest pair is the baseline for M1.

| Report pair | What it is | Result | How to use it |
| --- | --- | --- | --- |
| `baseline-typescript-v1-ceiling` | First run, on the first version of the dev set, with Freebuff coding subagents. | All 25 tasks passed the first check: 0 fix rounds and no error classes. | History only. It shows the first ceiling. The dev set was then made harder in two waves, replacing 9 tasks in total. |
| `baseline-typescript` | Second run, on the final 25-task dev set, again with Freebuff coding subagents. | All 25 tasks passed the first check: 0 fix rounds and no error classes. | **Provisional** history. The subagents shared this chat's conversation, so this was not a fresh context per task. Do not compare Kriv with it. |
| `baseline-typescript-fresh` | Hosted-model run with a fresh chat per task. Model: `nvidia/nemotron-3.5-lightning:free` via OpenRouter. | One-try rate 76.0% (19/25), mean fix rounds 1.00, final pass rate 80.0% (20/25), 5 tasks failed at the limit. Top error class: `test:assertion` (round cost 10.5). | **Current baseline for M1.** Use this report for decisions and for the Kriv comparison. |

The first two runs showed no errors and no fix rounds, so they could not set a target. The third run produced the fix rounds and error classes we need.

## What is in each pair

- `<name>.md`: the short report for reading.
- `<name>.json`: the same summary plus the per-task check logs and final solutions. Anyone can recompute the numbers and check the work from this file.

See the status section in [../README.md](../README.md) and the stage plan in [../../docs/plan-visual.md](../../docs/plan-visual.md) for more context.
