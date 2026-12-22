# Agent guide (Kriv-AFPL)

Entry point for AI agents that work in this repository. It gives the reading order and the few guardrails that are easy to miss. Rules, settings, commands, and counts stay in their owner files; link to the owner instead of copying them here.

Kriv-AFPL is an agent-first programming language. We compare Kriv v0 with TypeScript on the same tasks and tests. The main number is the **one-try rate**.

## Start here

1. Read [Current state](docs/progress/README.md) and [Project context](docs/progress/context.md).
2. Read the active plan in [patch-plan.md](docs/progress/patch-plan.md).
3. Check the branch and working tree: `git branch --show-current`, `git status --short`.
4. Pick one target or change. Follow [workflow.md](docs/development/workflow.md) and the matching checklist in [checklists.md](docs/development/checklists.md).
5. Record the work in [progress-log.md](docs/progress/progress-log.md) and update the state files that changed.

Read only the files for your change:

| Change | Owner docs and guide |
| --- | --- |
| Safe fix (`state: fix`) | [context](docs/progress/context.md), [patch-plan](docs/progress/patch-plan.md), [workflow steps 1-4](docs/development/workflow.md#1-pick-one-target), [checklist A](docs/development/checklists.md#a-safe-fix-class-state-fix), [repairs README](kriv/spec/repairs/README.md) |
| No-fix diagnostic (`state: no-fix`) | [context](docs/progress/context.md), [patch-plan](docs/progress/patch-plan.md), [workflow](docs/development/workflow.md), [checklist B](docs/development/checklists.md#b-no-fix-diagnostic-state-no-fix) |
| Docs only | [progress README](docs/progress/README.md), [development README](docs/development/README.md), [checklist C](docs/development/checklists.md#c-docs-only-change) |
| Benchmark, harness, or task files | [bench README](bench/README.md), [results README](bench/results/README.md), [benchmark setting](docs/progress/context.md#benchmark-setting), [checklist D](docs/development/checklists.md#d-benchmark-or-report-change) |
| Archive an old plan | [archive README](docs/archive/plans/README.md), [checklist E](docs/development/checklists.md#e-archive-an-old-plan) |

## Guardrails

- The rules for targets, safe fixes, no-fix classes, fixtures, generated files, and the benchmark setting live in [context.md](docs/progress/context.md): [Frozen v0 language](docs/progress/context.md#frozen-v0-language), [Benchmark setting](docs/progress/context.md#benchmark-setting), [Rules for new fixes](docs/progress/context.md#rules-for-new-fixes). Read them before you scope a change.
- Run every required local repo check with `node check.mjs`; prerequisites and the step list are in [context.md](docs/progress/context.md#commands). For a faster focused loop while editing, run the checks for your change type from [checklists.md](docs/development/checklists.md#when-to-run-which-check). CI ([spec.yml](.github/workflows/spec.yml), [ci.yml](.github/workflows/ci.yml)) runs the same repo checks.
- Keep secrets and raw runs out of git: raw workspaces stay in `bench/runs/`, report pairs in `bench/results/`, and no API key goes in a file or commit. A dev-set run needs `KRIV_BENCH_API_KEY` and `KRIV_BENCH_BASE_URL` from the environment or project secrets.
- If a check or dev run cannot be made (missing `cargo`, API key, or another prerequisite), do the local checks you can, say exactly what you could not run, and give the exact command from [workflow.md](docs/development/workflow.md#4-run-and-judge-the-dev-set). Do not add a placeholder report or a guessed number. A local check is not a dev result.
- Branch policy and the PR flow are in [workflow.md](docs/development/workflow.md#6-commit-push-and-open-a-pr): fresh branch from `main`, a docs-only change in its own PR, rejected experiments on `experiment/<name>`.
- Each fact has one owner. Update every count and link the checklists name; never edit generated files (`kriv/compiler/src/catalog.rs`, `kriv/compiler/src/stdlib.rs`, `kriv/spec/no-fix.md`) by hand.

## Before you finish

- Run `node check.mjs` from the repository root. It runs every required repo check in order, including the whitespace check.
- Update the records: [progress-log.md](docs/progress/progress-log.md), [docs/progress/README.md](docs/progress/README.md), [dev-results.md](docs/progress/dev-results.md) (if a run happened), and [patch-plan.md](docs/progress/patch-plan.md) (if the active plan changed). Follow [Ready to ship](docs/development/checklists.md#ready-to-ship).
- Confirm the change matches the request: paths, names, formats, counts, and links.
- Do not claim a check passed if you did not run it.
