# Agent guide (Kriv-AFPL)

Entry point for AI agents that work in this repository. Pick your change type, read only the docs in its row, then work and finish the checklist. Rules, settings, commands, and counts stay in their owner files; link to the owner instead of copying them here.

Kriv-AFPL is an agent-first programming language. Core value and goal: [Project context: Goal](docs/progress/context.md#goal). Domain terms: [GLOSSARY.md](GLOSSARY.md).

## 1. Route your change

1. Read [Current state](docs/progress/README.md). It is short and names the active plan.
2. Find your change type in the table. Read the owner docs and guide in that row.
3. Check the branch and working tree: `git branch --show-current`, `git status --short`.
4. Do the work, then use [Before you finish](#before-you-finish).

If a change touches two areas, follow both rows. The full loop, file checklists, and check lists are in [workflow.md](docs/development/workflow.md). Route check sets live in [routes.mjs](docs/development/routes.mjs); keep this table in sync with it when a route or check changes.

| Change | Owner docs (facts and rules) | Guide and templates |
| --- | --- | --- |
| Safe fix (`state: fix`) | [context](docs/progress/context.md) · [fix rules](docs/progress/fix-rules.md) · [patch-plan](docs/progress/patch-plan.md) · [repairs README](kriv/spec/repairs/README.md) | [workflow steps 1-4](docs/development/workflow.md#1-pick-one-target) · [checklist A](docs/development/workflow.md#a-safe-fix-class-state-fix) · [templates](docs/development/templates.md) |
| No-fix diagnostic (`state: no-fix`) | [context](docs/progress/context.md) · [fix rules](docs/progress/fix-rules.md) · [patch-plan](docs/progress/patch-plan.md) · [errors](kriv/spec/errors.md) | [workflow steps 1-4](docs/development/workflow.md#1-pick-one-target) · [checklist B](docs/development/workflow.md#b-no-fix-diagnostic-state-no-fix) · [templates](docs/development/templates.md#diagnostic-experiment-row) |
| v1 language feature (new v1 files) | [context](docs/progress/context.md) · [language target](docs/progress/language-target.md) · [patch-plan](docs/progress/patch-plan.md) · [v1 scope](docs/progress/v1-scope.md) · [v1 experiments](docs/progress/v1-experiments.md) · [v0 spec README](kriv/spec/README.md) · [v1 spec README](kriv/spec/v1/README.md) | [workflow steps 1-4](docs/development/workflow.md#1-pick-one-target) · [decision gates](docs/development/workflow.md#decision-gates) · [checklist F](docs/development/workflow.md#f-v1-language-feature) · [templates](docs/development/templates.md) |
| Docs or progress update | [progress README](docs/progress/README.md) · [workflow](docs/development/workflow.md) · [language target](docs/progress/language-target.md) · [glossary](GLOSSARY.md) | [workflow step 2](docs/development/workflow.md#2-scope-the-change) · [checklist C](docs/development/workflow.md#c-docs-only-change) · [templates](docs/development/templates.md#progress-log-entry) |
| Benchmark run, report, or task files | [benchmark setting](docs/progress/benchmark-protocol.md#benchmark-setting) · [bench README](bench/README.md) · [results README](bench/results/README.md) | [workflow step 4](docs/development/workflow.md#4-run-and-judge-the-dev-set) · [checklist D](docs/development/workflow.md#d-benchmark-or-report-change) · [templates](docs/development/templates.md#benchmark-naming) |
| Harness, check, or CI workflow files | [bench README](bench/README.md) · [context commands](docs/progress/context.md#commands) | [workflow step 5](docs/development/workflow.md#5-review-and-check) · [when to run which check](docs/development/workflow.md#when-to-run-which-check) · [ready to ship](docs/development/workflow.md#ready-to-ship) |
| Archive an old plan | [archive README](docs/archive/plans/README.md) | [checklist E](docs/development/workflow.md#e-archive-an-old-plan) |

Language work runs on two tracks from [language target](docs/progress/language-target.md): **growth** (a feature set the language needs, judged as one set by the growth gate) and **performance** (fix rounds and first-draft errors, judged by the keep rule). Name the track before you start. Gates: [workflow.md](docs/development/workflow.md#decision-gates).

Run one route's checks with `node check.mjs <route>`: `safe-fix`, `no-fix`, `v1-feature`, `docs`, `benchmark`, `harness`, `archive`. Run `node check.mjs` for the full set. A task that changes frozen v0 needs an active plan that allows it; check [patch-plan.md](docs/progress/patch-plan.md) before any v0 fix or diagnostic.

Code map: [context.md#file-map](docs/progress/context.md#file-map) lists each module and its role: compiler, spec, runtime, benchmark harness, and reports.

## Guardrails

- The rules for targets, safe fixes, no-fix classes, fixtures, generated files, and the benchmark setting live in [context.md](docs/progress/context.md), [fix-rules.md](docs/progress/fix-rules.md), and [benchmark-protocol.md](docs/progress/benchmark-protocol.md): [Frozen v0 language](docs/progress/context.md#frozen-v0-language), [Benchmark setting](docs/progress/benchmark-protocol.md#benchmark-setting), [Rules for new fixes](docs/progress/fix-rules.md#rules-for-new-fixes). Read them before you scope a change.
- Run one change route's checks with `node check.mjs <route>` (route names are in the table above), or every required local repo check with `node check.mjs`. Routes, step definitions, and check sets live in [routes.mjs](docs/development/routes.mjs); prerequisites and the individual commands are in [context.md](docs/progress/context.md#commands). CI runs the spec checks on pushes to `main` and pull requests ([spec.yml](.github/workflows/spec.yml)) and the full `node check.mjs` set on code paths ([ci.yml](.github/workflows/ci.yml)).
- Keep secrets and raw runs out of git: raw workspaces stay in `bench/runs/`, report entries in the stage/phase folders under `bench/results/` (`<name>.md` and the small summary `<name>.json`), full `<name>.full.json` files stay out of git and go to the `bench-runs` GitHub release (gitignored; `collect`/`run` upload automatically when `GITHUB_TOKEN` or `GH_TOKEN` is set, otherwise `node cli.ts publish-full`), and no API key goes in a file or commit. A dev-set run needs `KRIV_BENCH_API_KEY` and `KRIV_BENCH_BASE_URL` from the environment or project secrets. Hosted runs allow only `hy4-flash` with `KRIV_BENCH_REASONING_EFFORT=none`; the harness stops on any other model or thinking value.
- If a check or dev run cannot be made (missing `cargo`, API key, or another prerequisite), do the local checks you can, say exactly what you could not run, and give the exact command from [workflow.md](docs/development/workflow.md#4-run-and-judge-the-dev-set). Do not add a placeholder report or a guessed number. A local check is not a dev result.
- Branch policy and the PR flow are in [workflow.md](docs/development/workflow.md#6-commit-push-and-open-a-pr): fresh branch from `main`, a docs-only change in its own PR, rejected work reverted or kept on `experiment/<name>`.
- Each fact has one owner. Current counts live in the generated [counts.md](kriv/spec/counts.md); v1 counts live in the generated [kriv/spec/v1/counts.md](kriv/spec/v1/counts.md); do not copy spec counts into living docs and link to the ledger instead. Never edit generated files (`kriv/compiler/src/catalog.rs`, `kriv/compiler/src/stdlib.rs`, `kriv/spec/no-fix.md`, `kriv/spec/counts.md`) by hand: run `node kriv/compiler/tools/gen_tables.mjs` to write them. The v1 generated files (`kriv/compiler/src/catalog_v1.rs`, `kriv/spec/v1/no-fix.md`, `kriv/spec/v1/counts.md`) are written only by `node kriv/compiler/tools/gen_tables_v1.mjs`.

## Before you finish

- Run `node check.mjs` from the repository root. It runs every required repo check in order, including the whitespace check.
- Update the records: [progress-log.md](docs/progress/progress-log.md), [docs/progress/README.md](docs/progress/README.md), [dev-results.md](docs/progress/dev-results.md) (if a run happened), [language-target.md](docs/progress/language-target.md) (if a growth set status changed), and [patch-plan.md](docs/progress/patch-plan.md) (if the active plan changed). Follow [Ready to ship](docs/development/workflow.md#ready-to-ship).
- Confirm the change matches the request: paths, names, formats, counts, and links.
- Do not claim a check passed if you did not run it.
