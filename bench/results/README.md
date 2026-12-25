# Benchmark reports

This folder holds thirty-one kept reports, grouped by the stage and phase that produced them. Each report has three files: a readable report (`<name>.md`), a small summary JSON (`<name>.json`) tracked in git, and a full JSON (`<name>.full.json`) stored outside git in the `bench-runs` GitHub release. The summary JSON has the run `meta` and `metrics` plus a `fullReport` block with the release URL, byte size, and SHA-256 of the full file. The full file holds the same summary plus the per-task check logs and final solutions. Report file names do not change; the folder says when the run belongs.

## Folder layout

| Folder | Stage or phase | Report pairs |
| --- | --- | --- |
| `m5/` | M5 (2026-12-22) | Five reports: the TypeScript and Kriv dev baselines, the Kriv no-fix comparison, and the TypeScript and Kriv held-out runs. |
| `post-m5/` | After M5 close and before the M6 plan | Two dev runs: the kept `while` diagnostic and the rejected error-detail run. |
| `m6/phase0/` | M6 Phase 0 (2026-12-23) | Seven reports: three `hy4-flash` dev repeats per language and the TypeScript held-out v2 ceiling check. |
| `m6/phase1/` | M6 Phase 1 (2026-12-23) | Four reports: two dev runs of the rejected arrow/`as` diagnostic and two dev runs of the rejected statement `match` arm diagnostic. |
| `m6/phase2/` | M6 Phase 2 (2026-12-24) | Two reports: two dev runs of the rejected compact TypeScript habits guide; the guide is reverted. |
| `v1/phase1/` | v1 Phase 1 (2026-12-25) | Six reports: two dev runs each for the rejected `while`, bare statement `match` arm, and `from` name features; all three deltas are reverted, and the v1 files and harness mode stay in place. |
| `v1/phase2/` | v1 Phase 2 (2026-12-25) | Two reports: two dev runs of the rejected `?.`, `??`, `?:` null-forms feature; the delta is reverted, and the v1 files and harness mode stay. |
| `v1/phase4/` | v1 Phase 4 (2026-12-25) | Three reports: the final v1 dev gate repeats in Kriv v1 mode with no accepted feature delta (v1 rules equal v0 rules); the dev gate failed and held-out v2 was not run. |

Put each new report pair in the folder for its stage and phase, for example `--out results/v1/phase1/<name>` from `bench/`. A stage without phases uses its own folder, like `m5/`; runs between stages use `post-<stage>/`, like `post-m5/`. M6 is complete: its phases 0-2 are in `m6/phase0/`, `m6/phase1/`, and `m6/phase2/`, and no `m6/phase3/` folder was made. The v1 reports use `v1/phase1/`, `v1/phase2/`, and so on; `v1/phase1/` holds the six reports from the three rejected Phase 1 experiments, `v1/phase2/` holds the two reports from the rejected Experiment 4, and `v1/phase4/` holds the three final dev gate repeats (dev gate failed; held-out v2 not run). Raw work directories stay in `runs/<name>` (ignored by git). Naming rules are in [templates.md](../../docs/development/templates.md#benchmark-naming).

## Full reports outside git

Full report JSON files are not tracked in git. They are assets of the GitHub release with tag `bench-runs`:

```text
https://github.com/letridung07home/Kriv-AFPL/releases/download/bench-runs/<name>.full.json
```

- `<name>.full.json` is ignored by git (`bench/results/**/*.full.json`). Raw workspaces still stay in `bench/runs/` (ignored by git).
- `collect` and `run` write all three files next to `--out`: `<name>.md`, the small summary `<name>.json`, and the full `<name>.full.json`. The summary holds only `meta`, `metrics`, and `fullReport` (url, bytes, sha256).
- When `GITHUB_TOKEN` or `GH_TOKEN` is set in the environment, `collect` and `run` upload the full `<name>.full.json` to the `bench-runs` release automatically before they write the summary. If the upload fails, the command fails and the summary is not written; the full file and `.md` stay locally, and you can fix the problem and run the same command again. Without a token, the summary is written and the full file stays local until you publish it.
- Publish a full file by hand after a token-less run from `bench/` (needs `GITHUB_TOKEN` or `GH_TOKEN` with permission to write releases; the command creates the `bench-runs` release if it is missing, skips an asset whose SHA-256 already matches, and needs `--replace` to overwrite a changed file):

```bash
node cli.ts publish-full results/<stage-folder>/<name>.full.json
```

- The 20 existing full files were split out of the old JSON files on 2026-12-24 and uploaded to the `bench-runs` release; the six v1 Phase 1, two v1 Phase 2, and three v1 Phase 4 full files were uploaded by `run` on 2026-12-25. All 31 assets are in the release, and their SHA-256 digests match the local full files. To upload them again by hand from `bench/` (assets whose SHA-256 matches are skipped):

```bash
GITHUB_TOKEN=<token with release write access> node cli.ts publish-full \
  results/m5/*.full.json results/post-m5/*.full.json \
  results/m6/phase0/*.full.json results/m6/phase1/*.full.json results/m6/phase2/*.full.json \
  results/v1/phase1/*.full.json results/v1/phase2/*.full.json results/v1/phase4/*.full.json
```

- The [Publish full benchmark reports](../../.github/workflows/publish-full-reports.yml) workflow does the same upload: open it in the Actions tab and choose **Run workflow**. The workflow's built-in token needs no extra secret. It finds each full file in the newest commit that still has it, then runs `publish-full`, which skips assets whose SHA-256 already matches, so it is safe to run again.

## Conventions

- Terms are defined in [GLOSSARY.md](../../GLOSSARY.md).
- All kept runs use the project hosted endpoint, `hy4-flash`, thinking off (`KRIV_BENCH_REASONING_EFFORT=none`), concurrency 4, a fresh chat per task, and 4 fix rounds. The driver allows only that model and thinking setting, so reports from other models are not kept.
- The M6 Phase 0 and Phase 1 Kriv reports, the revised held-out Kriv run, the `while` diagnostic run, and the error-detail run use the 54-signature Kriv reference (with `fake.missing_file`). The two M6 Phase 2 Kriv reports use the same reference plus the reverted TypeScript habits guide; the reference is back to the same text as Phase 0 and Phase 1. The three M5 dev-set Kriv reports use the earlier 53-signature reference. TypeScript reports use `bench/reference/typescript.md`.
- All manifests record `reasoningEffort` and `concurrency`, and the report headers show them. All seven M6 Phase 0 manifests, the four M6 Phase 1 manifests, the two M6 Phase 2 manifests, the two held-out reports, the six v1 Phase 1 manifests, the two v1 Phase 2 manifests, the three v1 Phase 4 manifests, and the `while` and error-detail manifests record `noFix: false` (`Fix patches | offered`); the no-fix report records `noFix: true` (`Fix patches | removed (no-fix run)`). The two earliest dev reports (TypeScript and Kriv) predate the `noFix` field and that row.
- The six v1 Phase 1 reports, two v1 Phase 2 reports, and three v1 Phase 4 reports use harness v1 mode (`--kriv-v1`), the `kriv-v1` binary, and `bench/reference/kriv-v1.md`; their meta records `krivV1: true` and the Run table shows the Kriv v1 baseline and `Kriv rules | v1`. The Phase 1 and Phase 2 reports ran with the feature under test; the Phase 4 reports ran with no feature delta because all four features (`while`, bare statement `match` arms, `from` names, and `?.`/`??`/`?:`) were rejected under the keep rule and reverted, so the v1 reference and `kriv-v1` apply v0 rules. The Phase 4 final dev gate failed and held-out v2 was not run; the v0 Phase 0 baseline stays current.
- Dev run numbers and analysis are in [docs/progress/dev-results.md](../../docs/progress/dev-results.md). The full M5 comparison is in [docs/archive/m5-report.md](../../docs/archive/m5-report.md).
- To reproduce a report, use the run command in [docs/development/workflow.md](../../docs/development/workflow.md#4-run-and-judge-the-dev-set) with the report's path under `results/` for `--out` (for example, `--out results/m6/phase0/repeat1-kriv-hy4-flash-nothinking`) and the report name for `--work-dir` (`runs/<name>`). The report `meta` block and its Run table record `runId`, `suite`, `language`, `model`, `reasoningEffort`, `concurrency`, `noFix` (newer runs), `krivV1` (v1 runs), and `maxFixRounds`.

## Report pairs

One-try is the main number. Full metrics, class costs, and analysis are in [docs/progress/dev-results.md](../../docs/progress/dev-results.md) and the report files. Each link opens the report's `.md` file; its `.json` file sits in the same folder.

| Report pair | Stage/phase | Suite | What it is | One-try | Outcome | Details |
| --- | --- | --- | --- | ---: | --- | --- |
| [baseline-typescript-hy4-flash-nothinking](m5/baseline-typescript-hy4-flash-nothinking.md) | M5 | dev | M5 TypeScript run, 25 dev tasks. | 96.0% (24/25) | M5 TypeScript dev baseline. | [Baseline runs](../../docs/archive/dev-results-m5.md#baseline-runs) |
| [baseline-kriv-hy4-flash-nothinking](m5/baseline-kriv-hy4-flash-nothinking.md) | M5 | dev | M5 Kriv v0 run, 25 dev tasks, `fix` patches offered. | 56.0% (14/25) | M5 Kriv dev baseline. | [Baseline runs](../../docs/archive/dev-results-m5.md#baseline-runs) |
| [baseline-kriv-hy4-flash-nothinking-nofix](m5/baseline-kriv-hy4-flash-nothinking-nofix.md) | M5 | dev (no-fix) | M5 Kriv no-fix comparison on the same dev set; `--no-fix` removes offered patches from compile feedback. | 56.0% (14/25) | M5 no-fix comparison. | [Baseline runs](../../docs/archive/dev-results-m5.md#baseline-runs) |
| [baseline-typescript-heldout-hy4-flash-nothinking](m5/baseline-typescript-heldout-hy4-flash-nothinking.md) | M5 | held-out | M5 TypeScript run, 25 held-out tasks (final revised tests). | 100.0% (25/25) | M5 held-out TypeScript run. | [Held-out reference](../../docs/archive/dev-results-m5.md#held-out-reference) |
| [baseline-kriv-heldout-hy4-flash-nothinking](m5/baseline-kriv-heldout-hy4-flash-nothinking.md) | M5 | held-out | M5 Kriv v0 run, 25 held-out tasks (final revised tests), `fix` patches offered. | 88.0% (22/25) | M5 held-out Kriv run. | [Held-out reference](../../docs/archive/dev-results-m5.md#held-out-reference) |
| [while-diagnostic-hy4-flash-nothinking](post-m5/while-diagnostic-hy4-flash-nothinking.md) | Post-M5 | dev | Post-M5 dev run with the `KRV-E344` `while` no-fix diagnostic; no fix class. | 60.0% (15/25) | Kept diagnostic. | [Diagnostic experiments](../../docs/archive/dev-results-m5.md#diagnostic-experiments) |
| [error-detail-hy4-flash-nothinking](post-m5/error-detail-hy4-flash-nothinking.md) | Post-M5 | dev | Rejected post-M5 dev run: stored `reason` plus `found` and `needed` in compile feedback. The changes are reverted; the pair is the record. | 76.0% (19/25) | Rejected. | [Non-fix experiments](../../docs/archive/dev-results-m5.md#non-fix-experiments) |
| [repeat1-kriv-hy4-flash-nothinking](m6/phase0/repeat1-kriv-hy4-flash-nothinking.md) | M6 Phase 0 | dev | M6 Phase 0 Kriv dev repeat 1, `fix` patches offered. | 60.0% (15/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| [repeat2-kriv-hy4-flash-nothinking](m6/phase0/repeat2-kriv-hy4-flash-nothinking.md) | M6 Phase 0 | dev | M6 Phase 0 Kriv dev repeat 2, `fix` patches offered. | 64.0% (16/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| [repeat3-kriv-hy4-flash-nothinking](m6/phase0/repeat3-kriv-hy4-flash-nothinking.md) | M6 Phase 0 | dev | M6 Phase 0 Kriv dev repeat 3, `fix` patches offered. | 60.0% (15/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| [repeat1-typescript-hy4-flash-nothinking](m6/phase0/repeat1-typescript-hy4-flash-nothinking.md) | M6 Phase 0 | dev | M6 Phase 0 TypeScript dev repeat 1. | 96.0% (24/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| [repeat2-typescript-hy4-flash-nothinking](m6/phase0/repeat2-typescript-hy4-flash-nothinking.md) | M6 Phase 0 | dev | M6 Phase 0 TypeScript dev repeat 2. | 88.0% (22/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| [repeat3-typescript-hy4-flash-nothinking](m6/phase0/repeat3-typescript-hy4-flash-nothinking.md) | M6 Phase 0 | dev | M6 Phase 0 TypeScript dev repeat 3. | 88.0% (22/25) | Repeat baseline. | [M6 Phase 0 repeat baseline](../../docs/progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| [typescript-heldout-v2-hy4-flash-nothinking](m6/phase0/typescript-heldout-v2-hy4-flash-nothinking.md) | M6 Phase 0 | held-out v2 | M6 Phase 0 TypeScript ceiling check on the 12 held-out v2 tasks. | 91.7% (11/12) | TypeScript below both ceilings; suite locked. | [Held-out v2](../../docs/progress/dev-results.md#held-out-v2) |
| [arrow-as-hy4-flash-nothinking](m6/phase1/arrow-as-hy4-flash-nothinking.md) | M6 Phase 1 | dev | M6 Phase 1 experiment 1 run 1: `KRV-E346` arrow functions and `KRV-E347` `as` casts, `no-fix`; codes retired after the reject. | 64.0% (16/25) | Rejected. | [M6 Phase 1 diagnostic experiments](../../docs/archive/dev-results-m6.md#m6-phase-1-diagnostic-experiments-2026-12-23) |
| [arrow-as-repeat2-hy4-flash-nothinking](m6/phase1/arrow-as-repeat2-hy4-flash-nothinking.md) | M6 Phase 1 | dev | M6 Phase 1 experiment 1 repeat 2: `KRV-E346` arrow functions and `KRV-E347` `as` casts, `no-fix`; codes retired after the reject. | 64.0% (16/25) | Rejected. | [M6 Phase 1 diagnostic experiments](../../docs/archive/dev-results-m6.md#m6-phase-1-diagnostic-experiments-2026-12-23) |
| [match-arms-hy4-flash-nothinking](m6/phase1/match-arms-hy4-flash-nothinking.md) | M6 Phase 1 | dev | M6 Phase 1 experiment 2 run 1: `KRV-E348` statement `match` arm blocks, `no-fix`; code retired after the reject. | 68.0% (17/25) | Rejected. | [M6 Phase 1 diagnostic experiments](../../docs/archive/dev-results-m6.md#m6-phase-1-diagnostic-experiments-2026-12-23) |
| [match-arms-repeat2-hy4-flash-nothinking](m6/phase1/match-arms-repeat2-hy4-flash-nothinking.md) | M6 Phase 1 | dev | M6 Phase 1 experiment 2 repeat 2: `KRV-E348` statement `match` arm blocks, `no-fix`; code retired after the reject. | 60.0% (15/25) | Rejected. | [M6 Phase 1 diagnostic experiments](../../docs/archive/dev-results-m6.md#m6-phase-1-diagnostic-experiments-2026-12-23) |
| [ts-guide-hy4-flash-nothinking](m6/phase2/ts-guide-hy4-flash-nothinking.md) | M6 Phase 2 | dev | M6 Phase 2 run 1: compact TypeScript habits guide in the reference; guide reverted after the reject. | 64.0% (16/25) | Rejected. | [M6 Phase 2 TypeScript habits guide](../../docs/archive/dev-results-m6.md#m6-phase-2-typescript-habits-guide-2026-12-24) |
| [ts-guide-repeat2-hy4-flash-nothinking](m6/phase2/ts-guide-repeat2-hy4-flash-nothinking.md) | M6 Phase 2 | dev | M6 Phase 2 repeat 2: compact TypeScript habits guide in the reference; guide reverted after the reject. | 68.0% (17/25) | Rejected. | [M6 Phase 2 TypeScript habits guide](../../docs/archive/dev-results-m6.md#m6-phase-2-typescript-habits-guide-2026-12-24) |
| [v1-while-hy4-flash-nothinking](v1/phase1/v1-while-hy4-flash-nothinking.md) | v1 Phase 1 | dev | v1 Phase 1 experiment 1 run 1: `while` loops in Kriv v1; feature rejected and reverted after the runs. | 64.0% (16/25) | Rejected. | [v1 Phase 1 `while` experiment](../../docs/progress/dev-results.md#v1-phase-1-while-experiment-rejected-2026-12-25) |
| [v1-while-repeat2-hy4-flash-nothinking](v1/phase1/v1-while-repeat2-hy4-flash-nothinking.md) | v1 Phase 1 | dev | v1 Phase 1 experiment 1 run 2: `while` loops in Kriv v1; feature rejected and reverted after the runs. | 68.0% (17/25) | Rejected. | [v1 Phase 1 `while` experiment](../../docs/progress/dev-results.md#v1-phase-1-while-experiment-rejected-2026-12-25) |
| [v1-match-arms-hy4-flash-nothinking](v1/phase1/v1-match-arms-hy4-flash-nothinking.md) | v1 Phase 1 | dev | v1 Phase 1 experiment 2 run 1: bare statement `match` arms in Kriv v1; feature rejected and reverted after the runs. | 68.0% (17/25) | Rejected. | [v1 Phase 1 bare statement match arms experiment](../../docs/progress/dev-results.md#v1-phase-1-bare-statement-match-arms-experiment-rejected-2026-12-25) |
| [v1-match-arms-repeat2-hy4-flash-nothinking](v1/phase1/v1-match-arms-repeat2-hy4-flash-nothinking.md) | v1 Phase 1 | dev | v1 Phase 1 experiment 2 run 2: bare statement `match` arms in Kriv v1; feature rejected and reverted after the runs. | 68.0% (17/25) | Rejected. | [v1 Phase 1 bare statement match arms experiment](../../docs/progress/dev-results.md#v1-phase-1-bare-statement-match-arms-experiment-rejected-2026-12-25) |
| [v1-from-name-hy4-flash-nothinking](v1/phase1/v1-from-name-hy4-flash-nothinking.md) | v1 Phase 1 | dev | v1 Phase 1 experiment 3 run 1: `from` as field, parameter, or local name in Kriv v1; feature rejected and reverted after the runs. | 48.0% (12/25) | Rejected. | [v1 Phase 1 from name experiment](../../docs/progress/dev-results.md#v1-phase-1-from-name-experiment-rejected-2026-12-25) |
| [v1-from-name-repeat2-hy4-flash-nothinking](v1/phase1/v1-from-name-repeat2-hy4-flash-nothinking.md) | v1 Phase 1 | dev | v1 Phase 1 experiment 3 run 2: `from` as field, parameter, or local name in Kriv v1; feature rejected and reverted after the runs. | 60.0% (15/25) | Rejected. | [v1 Phase 1 from name experiment](../../docs/progress/dev-results.md#v1-phase-1-from-name-experiment-rejected-2026-12-25) |
| [v1-null-forms-hy4-flash-nothinking](v1/phase2/v1-null-forms-hy4-flash-nothinking.md) | v1 Phase 2 | dev | v1 Phase 2 experiment 4 run 1: `?.`, `??`, and `?:` in Kriv v1; feature rejected and reverted after the runs. | 56.0% (14/25) | Rejected. | [v1 Phase 2 null forms experiment](../../docs/progress/dev-results.md#v1-phase-2-null-forms-experiment-rejected-2026-12-25) |
| [v1-null-forms-repeat2-hy4-flash-nothinking](v1/phase2/v1-null-forms-repeat2-hy4-flash-nothinking.md) | v1 Phase 2 | dev | v1 Phase 2 experiment 4 run 2: `?.`, `??`, and `?:` in Kriv v1; feature rejected and reverted after the runs. | 48.0% (12/25) | Rejected. | [v1 Phase 2 null forms experiment](../../docs/progress/dev-results.md#v1-phase-2-null-forms-experiment-rejected-2026-12-25) |
| [v1-final-repeat1-kriv-hy4-flash-nothinking](v1/phase4/v1-final-repeat1-kriv-hy4-flash-nothinking.md) | v1 Phase 4 | dev | v1 Phase 4 final dev gate repeat 1: Kriv v1 mode with no accepted feature delta (v1 rules equal v0 rules). | 64.0% (16/25) | Dev gate failed; held-out v2 not run. | [v1 Phase 4 final dev gate](../../docs/progress/dev-results.md#v1-phase-4-final-dev-gate-failed-2026-12-25) |
| [v1-final-repeat2-kriv-hy4-flash-nothinking](v1/phase4/v1-final-repeat2-kriv-hy4-flash-nothinking.md) | v1 Phase 4 | dev | v1 Phase 4 final dev gate repeat 2: Kriv v1 mode with no accepted feature delta (v1 rules equal v0 rules). | 56.0% (14/25) | Dev gate failed; held-out v2 not run. | [v1 Phase 4 final dev gate](../../docs/progress/dev-results.md#v1-phase-4-final-dev-gate-failed-2026-12-25) |
| [v1-final-repeat3-kriv-hy4-flash-nothinking](v1/phase4/v1-final-repeat3-kriv-hy4-flash-nothinking.md) | v1 Phase 4 | dev | v1 Phase 4 final dev gate repeat 3: Kriv v1 mode with no accepted feature delta (v1 rules equal v0 rules). | 64.0% (16/25) | Dev gate failed; held-out v2 not run. | [v1 Phase 4 final dev gate](../../docs/progress/dev-results.md#v1-phase-4-final-dev-gate-failed-2026-12-25) |

Older reports were removed on 2026-12-22: the default-thinking M5 pair, the exploratory `hy4-flash` TypeScript runs, the two subagent history runs, and the M1 TypeScript baseline (`baseline-typescript-fresh`, `nvidia/nemotron-3.5-lightning:free`). They stay in git history.

## What is in each report

The tracked files sit in the folder for the run's stage and phase; the full file is in the `bench-runs` release (and in the same folder locally, gitignored, until published).

- `<name>.md`: the short report for reading.
- `<name>.json`: the small summary kept in git: `meta`, `metrics`, and `fullReport` (`url`, `bytes`, `sha256`). It is the part to read for numbers; pull one number from it, never by hand.
- `<name>.full.json`: the full report in the release: the same summary plus the per-task check logs and final solutions. Anyone can download it from `fullReport.url`, check its SHA-256, and recompute the numbers and check the work.

See [../README.md](../README.md) for the harness, [../translation.md](../translation.md) for the Kriv translation rules, [../../docs/archive/m5-report.md](../../docs/archive/m5-report.md) for the M5 results, and [../../docs/progress/dev-results.md](../../docs/progress/dev-results.md) for dev run analysis.
