# Development guide

This folder holds the stable workflow for work on Kriv-AFPL. Start here for "how do we do a work block?". Current state, numbers, and the next step stay in [docs/progress/README.md](../progress/README.md).

## Start here

1. Read [Current state](../progress/README.md) and [Project context](../progress/context.md).
2. Open the active plan in [patch-plan.md](../progress/patch-plan.md).
3. Check the branch and working tree (`git branch --show-current`, `git status --short`).
4. Pick one target or change. Use [workflow.md](workflow.md) and the matching checklist in [checklists.md](checklists.md).
5. Record the work in [progress-log.md](../progress/progress-log.md) and update the state files that changed.

## Workflow map

| Step | Goal | Main output | Guide |
| --- | --- | --- | --- |
| 1. Pick | Choose one target from the data | One class or change with a reason | [workflow.md](workflow.md#1-pick-one-target) |
| 2. Scope | Decide exact behavior, limits, and tests | Plan in `patch-plan.md` | [workflow.md](workflow.md#2-scope-the-change) |
| 3. Build | Spec, code, tests, and docs | Checked local change | [workflow.md](workflow.md#3-implement) |
| 4. Measure | Run the dev tasks at the fixed setting | Report pair and decision | [workflow.md](workflow.md#4-run-and-judge-the-dev-set) |
| 5. Review | Audit, checks, and diff review | Clean, checked change | [workflow.md](workflow.md#5-review-and-check) |
| 6. Ship | Commit, push, PR, and close-out | Small PR into `main` and updated logs | [workflow.md](workflow.md#6-commit-push-and-open-a-pr) |

## Where things live

Each fact has one owner. Link to the owner instead of copying it.

| Area | Owner |
| --- | --- |
| How to do a work block | This folder: [workflow.md](workflow.md), [checklists.md](checklists.md), [templates.md](templates.md) |
| Current state and next step | [docs/progress/README.md](../progress/README.md) |
| Active plan and experiment history | [docs/progress/patch-plan.md](../progress/patch-plan.md), [docs/progress/dev-results.md](../progress/dev-results.md) |
| Goal, settings, rules, terms, commands, file map | [docs/progress/context.md](../progress/context.md) |
| Stage plan, decisions, and M5 report | [docs/plan-visual.md](../plan-visual.md), [docs/core-plan.md](../core-plan.md), [docs/m5-report.md](../m5-report.md), and the M1-M5 decision records |
| Archived plans | [docs/archive/plans/README.md](../archive/plans/README.md): finished, replaced, or rejected plans and their index |
| Spec, catalog, fixtures, and spec checks | [kriv/spec/README.md](../../kriv/spec/README.md), [repairs/README.md](../../kriv/spec/repairs/README.md) |
| Benchmark harness, task format, and reports | [bench/README.md](../../bench/README.md), [bench/results/README.md](../../bench/results/README.md) |

## Guides

- [workflow.md](workflow.md): the full change loop and decision gates.
- [checklists.md](checklists.md): file-by-file checklists for fixes, diagnostics, docs, and benchmarks.
- [templates.md](templates.md): copy-ready rows, log entries, and PR text.
