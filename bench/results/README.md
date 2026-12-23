# Benchmark reports

This folder holds fourteen report pairs: the three M5 dev-set runs (TypeScript, Kriv, and the Kriv no-fix comparison), the two M5 held-out runs (TypeScript and Kriv), the post-M5 `while` diagnostic dev run, the rejected error-detail dev run, and the seven M6 Phase 0 runs (three `hy4-flash` dev repeats per language and the TypeScript held-out v2 ceiling check). Each pair is a readable report (`<name>.md`) and a JSON file (`<name>.json`) with the same summary plus per-task check logs and final solutions.

## Conventions

- Terms are defined in [GLOSSARY.md](../../GLOSSARY.md).
- All kept runs use the project hosted endpoint, `hy4-flash`, thinking off (`KRIV_BENCH_REASONING_EFFORT=none`), concurrency 4, a fresh chat per task, and 4 fix rounds. The driver allows only that model and thinking setting, so reports from other models are not kept.
- The M6 Phase 0 Kriv repeat reports, the revised held-out Kriv run, the `while` diagnostic run, and the error-detail run use the 54-signature Kriv reference (with `fake.missing_file`). The three M5 dev-set Kriv reports use the earlier 53-signature reference. TypeScript reports use `bench/reference/typescript.md`.
- All manifests record `reasoningEffort` and `concurrency`, and the report headers show them. All seven M6 Phase 0 manifests, the two held-out, `while`, and error-detail manifests record `noFix: false` (`Fix patches | offered`); the no-fix report records `noFix: true` (`Fix patches | removed (no-fix run)`). The two earliest dev reports (TypeScript and Kriv) predate the `noFix` field and that row.
- Dev run numbers and analysis are in [docs/progress/dev-results.md](../../docs/progress/dev-results.md). The full M5 comparison is in [docs/m5-report.md](../../docs/m5-report.md).
- To reproduce a report, use the run command in [docs/development/workflow.md](../../docs/development/workflow.md#4-run-and-judge-the-dev-set) with the report name for `--out` and `--work-dir`. The report `meta` block and its Run table record `runId`, `suite`, `language`, `model`, `reasoningEffort`, `concurrency`, `noFix` (newer runs), and `maxFixRounds`.

## Report pairs

One-try is the main number. Full metrics, class costs, and analysis are in [docs/progress/dev-results.md](../../docs/progress/dev-results.md) and the report files.

| Report pair | What it is | One-try | Outcome | Details |
| --- | --- | ---: | --- | --- |
| `baseline-typescript-hy4-flash-nothinking` | M5 TypeScript run, 25 dev tasks. | 96.0% (24/25) | M5 TypeScript dev baseline. | [Baseline runs](../../docs/progress/dev-results.md#baseline-runs) |
| `baseline-kriv-hy4-flash-nothinking` | M5 Kriv v0 run, 25 dev tasks, `fix` patches offered. | 56.0% (14/25) | M5 Kriv dev baseline. | [Baseline runs](../../docs/progress/dev-results.md#baseline-runs) |
| `baseline-kriv-hy4-flash-nothinking-nofix` | M5 Kriv no-fix comparison on the same dev set; `--no-fix` removes offered patches from compile feedback. | 56.0% (14/25) | M5 no-fix comparison. | [Baseline runs](../../docs/progress/dev-results.md#baseline-runs) |
| `while-diagnostic-hy4-flash-nothinking` | Post-M5 dev run with the `KRV-E344` `while` no-fix diagnostic; no fix class. | 60.0% (15/25) | Kept diagnostic. | [Diagnostic experiments](../../docs/progress/dev-results.md#diagnostic-experiments) |
| `error-detail-hy4-flash-nothinking` | Rejected post-M5 dev run: stored `reason` plus `found` and `needed` in compile feedback. The changes are reverted; the pair is the record. | 76.0% (19/25) | Rejected. | [Non-fix experiments](../../docs/progress/dev-results.md#non-fix-experiments) |
| `baseline-typescript-heldout-hy4-flash-nothinking` | M5 TypeScript run, 25 held-out tasks (final revised tests). | 100.0% (25/25) | M5 held-out TypeScript run. | [Held-out reference](../../docs/progress/dev-results.md#held-out-reference) |
| `baseline-kriv-heldout-hy4-flash-nothinking` | M5 Kriv v0 run, 25 held-out tasks (final revised tests), `fix` patches offered. | 88.0% (22/25) | M5 held-out Kriv run. | [Held-out reference](../../docs/progress/dev-results.md#held-out-reference) |
| `repeat1-kriv-hy4-flash-nothinking` | M6 Phase 0 Kriv dev repeat 1, `fix` patches offered. | 60.0% (15/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| `repeat2-kriv-hy4-flash-nothinking` | M6 Phase 0 Kriv dev repeat 2, `fix` patches offered. | 64.0% (16/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| `repeat3-kriv-hy4-flash-nothinking` | M6 Phase 0 Kriv dev repeat 3, `fix` patches offered. | 60.0% (15/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| `repeat1-typescript-hy4-flash-nothinking` | M6 Phase 0 TypeScript dev repeat 1. | 96.0% (24/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| `repeat2-typescript-hy4-flash-nothinking` | M6 Phase 0 TypeScript dev repeat 2. | 88.0% (22/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| `repeat3-typescript-hy4-flash-nothinking` | M6 Phase 0 TypeScript dev repeat 3. | 88.0% (22/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| `typescript-heldout-v2-hy4-flash-nothinking` | M6 Phase 0 TypeScript ceiling check on the 12 held-out v2 tasks. | 91.7% (11/12) | TypeScript below both ceilings; suite locked. | [Held-out v2](../../docs/progress/dev-results.md#held-out-v2) |

Older reports were removed on 2026-12-22: the default-thinking M5 pair, the exploratory `hy4-flash` TypeScript runs, the two subagent history runs, and the M1 TypeScript baseline (`baseline-typescript-fresh`, `nvidia/nemotron-3.5-lightning:free`). They stay in git history.

## What is in each pair

- `<name>.md`: the short report for reading.
- `<name>.json`: the same summary plus the per-task check logs and final solutions. Anyone can recompute the numbers and check the work from this file.

See [../README.md](../README.md) for the harness, [../../docs/m5-decisions.md](../../docs/m5-decisions.md) for the Kriv translation decisions, [../../docs/m5-report.md](../../docs/m5-report.md) for the M5 results, and [../../docs/progress/dev-results.md](../../docs/progress/dev-results.md) for dev run analysis.
