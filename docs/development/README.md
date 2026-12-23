# Development guide

This folder holds the stable workflow for work on Kriv-AFPL. Start here for "how do we do a work block?". Current state, numbers, and the next step stay in [docs/progress/README.md](../progress/README.md).

AI agents: start with [AGENTS.md](../../AGENTS.md). It routes by change type, lists the owner docs for each route, and points to the owners for rules, settings, commands, and the full loop.

## Start here

1. Pick your change type in [AGENTS.md](../../AGENTS.md#1-route-your-change) and read the owner docs in that row.
2. Check the branch and working tree (`git branch --show-current`, `git status --short`).
3. Follow [workflow.md](workflow.md) for the loop and the matching checklist in [checklists.md](checklists.md).
4. Record the work with [templates.md](templates.md), then update the state files that changed.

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
| Agent entry point, change routes, and reading order | [AGENTS.md](../../AGENTS.md) |
| Change routes, check steps, required checks, and generated table sources | [routes.mjs](routes.mjs) |
| Domain terms | [GLOSSARY.md](../../GLOSSARY.md) |
| Spec checks CI (pushes to `main` and PRs) | [.github/workflows/spec.yml](../../.github/workflows/spec.yml) |
| Rust and harness CI (code paths on pushes to `main` and PRs) | [.github/workflows/ci.yml](../../.github/workflows/ci.yml) |
| How to do a work block | This folder: [workflow.md](workflow.md), [checklists.md](checklists.md), [templates.md](templates.md) |
| Current state and next step | [docs/progress/README.md](../progress/README.md) |
| Active plan and experiment history | [docs/progress/patch-plan.md](../progress/patch-plan.md), [docs/progress/dev-results.md](../progress/dev-results.md) |
| Goal, settings, rules, commands, file map | [docs/progress/context.md](../progress/context.md) |
| Stage plan, decisions, and M5 report | [docs/plan-visual.md](../plan-visual.md), [docs/core-plan.md](../core-plan.md), [docs/m5-report.md](../m5-report.md), and the M1-M5 decision records |
| Archived plans | [docs/archive/plans/README.md](../archive/plans/README.md): finished, replaced, or rejected plans and their index |
| Spec, catalog, counts, fixtures, and spec checks | [kriv/spec/README.md](../../kriv/spec/README.md), [counts.md](../../kriv/spec/counts.md), [repairs/README.md](../../kriv/spec/repairs/README.md) |
| Benchmark harness, task format, and reports | [bench/README.md](../../bench/README.md), [bench/results/README.md](../../bench/results/README.md) |

## Agent development needs

What the repo setup gives an AI agent:

- **Entry point:** [AGENTS.md](../../AGENTS.md) routes an agent by change type, links the owner docs for each route, and points to the [glossary](../../GLOSSARY.md) and the code map. The route table and the checklist matrix are generated from [routes.mjs](routes.mjs).
- **Automatic enforcement:** [spec.yml](../../.github/workflows/spec.yml) runs [kriv/spec/verify.mjs](../../kriv/spec/verify.mjs) on pushes to `main` and pull requests. [ci.yml](../../.github/workflows/ci.yml) runs `node check.mjs` on pushes to `main` and pull requests that change `kriv/`, `bench/`, `check.mjs`, `docs/development/routes.mjs`, or workflows, so CI exercises the same full command an agent runs.
- **Drift feedback:** `verify.mjs` checks the generated counts ledger against the spec sources, fixtures, and task sets; that `bench/reference/kriv.md` matches the spec reference and stdlib; that living docs link to the ledger and do not copy spec counts; the repairs README table against the fixtures; every repo doc link and anchor; that every doc is reachable from README or AGENTS; and that the generated AGENTS.md route table and checklist matrix match [routes.mjs](routes.mjs) and that every checklist section heading matches its route, so stale or orphaned docs fail early. `gen_tables.mjs` and `verify.mjs` share one spec-source parser, repair-fixture validator, and ledger calculation in `kriv/spec/spec_sources.mjs`, and the compiler tests read the generated tables and ledger instead of parsing `errors.md` and `stdlib.md`.
- **One local check command:** `node check.mjs` checks the required tools, then runs every required repo check in order and stops at the first failure; `node check.mjs <route>` runs only the checks for one route. Steps and check sets come from [routes.mjs](routes.mjs). It installs benchmark dependencies in `bench/` when they are missing. Prerequisites are in [context.md](../progress/context.md#commands).
- **Blocked handoff:** when a tool, an API key, or another prerequisite is missing, the agent runs the checks it can (or sees `node check.mjs` stop at the missing tool), records what could not run, and gives the exact command. See [workflow.md](workflow.md#4-run-and-judge-the-dev-set).

Open gaps:

- A dev-set run needs hosted model secrets (`KRIV_BENCH_API_KEY`, `KRIV_BENCH_BASE_URL`). An agent cannot finish the keep or reject gate alone; the environment or a person must provide the secrets.
- `verify.mjs` checks the generated AGENTS.md route table and checklist matrix against `routes.mjs`, but it cannot check that the linked owner docs stay true. Reviewers must keep `AGENTS.md` short and link-based.
- Neither CI nor `node check.mjs` runs the hosted-model dev or held-out benchmarks. Those stay manual and need a new report name and work directory.

## Guides

- [workflow.md](workflow.md): the full change loop and decision gates.
- [checklists.md](checklists.md): file-by-file checklists for fixes, diagnostics, docs, benchmarks, and archives, plus the check matrix.
- [templates.md](templates.md): copy-ready rows, log entries, and PR text.
