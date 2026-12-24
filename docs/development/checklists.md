# Development checklists

Use the checklist that matches the change. Each checklist ends with the checks and records required before a PR. The workflow and decision gates are in [workflow.md](workflow.md).

## Before any edit

- [ ] AI agents: pick your change type in [AGENTS.md](../../AGENTS.md#1-route-your-change) and read the owner docs in that row.
- [ ] Read [Current state](../progress/README.md) and open the active [patch plan](../progress/patch-plan.md) before fix or diagnostic work.
- [ ] Know the current branch and working tree (`git branch --show-current`, `git status --short`).
- [ ] Pick one target or one docs change.
- [ ] Confirm the current numbers from the files; do not copy them from memory.
- [ ] Put docs-only work on a fresh `docs/` branch from `main`, separate from code branches.

## A. Safe fix class (`state: fix`)

- [ ] The patch is exact and deterministic: it needs no author value, branch, or name choice.
- [ ] The scope is narrow. Other cases stay in the broad class as `no-fix`.
- [ ] Add the row to [errors.md](../../kriv/spec/errors.md) and run `node kriv/compiler/tools/gen_tables.mjs`.
- [ ] Add at least one repair fixture `kriv/spec/repairs/NN-name/` with `broken/`, `fixed/`, and `error.json`. `error.json` has one error and one patch that gives a clean check; applying the edits to `broken/` gives `fixed/` exactly.
- [ ] Update [repairs/README.md](../../kriv/spec/repairs/README.md).
- [ ] Add positive and negative tests in `kriv/compiler/tests/m4.rs`.
- [ ] Regenerate the generated files as in [Counts and generated files](#counts-and-generated-files); no test count edits are needed.
- [ ] Run the checks in [When to run which check](#when-to-run-which-check).
- [ ] Run the dev set at the fixed setting for the runs the keep rule needs, and apply the keep rule in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates).
- [ ] Record the row, analysis, caveats, and decision in [dev-results.md](../progress/dev-results.md).

## B. No-fix diagnostic (`state: no-fix`)

- [ ] The message, place, `found`, `needed`, and state are exact.
- [ ] Add the row and stored reason to [errors.md](../../kriv/spec/errors.md) and run `node kriv/compiler/tools/gen_tables.mjs`.
- [ ] Add the compiler diagnostic and recovery. The parser or checker skips the bad construct, not the rest of the file.
- [ ] Cover each recovery boundary that matters: nested blocks, wrapped lines, top-level use, or later statements.
- [ ] Test the exact error set and check that no `E007`, `E101`, or later statement error slips in.
- [ ] Add no repair fixture; fixtures are only for `fix` classes.
- [ ] Regenerate the generated files as in [Counts and generated files](#counts-and-generated-files); no test count edits are needed.
- [ ] Run the checks in [When to run which check](#when-to-run-which-check).
- [ ] Run the dev set at the fixed setting for the runs the keep rule needs. Compare the target cascade, clearing after one edit, new failures, and net result, and apply the keep rule in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates).
- [ ] Record the row, analysis, caveats, and decision in [dev-results.md](../progress/dev-results.md). Do not run held-out or held-out v2 for a diagnostic alone.

## C. Docs-only change

- [ ] Every relative link resolves; check changed anchors.
- [ ] Link every new doc from [README.md](../../README.md), [AGENTS.md](../../AGENTS.md), or another doc; `verify.mjs` finds docs and checks reachability.
- [ ] If you add a checklist section, add its route to [routes.mjs](routes.mjs) and run `node docs/development/routes.mjs --write`.
- [ ] Do not copy current counts into docs; link to [kriv/spec/counts.md](../../kriv/spec/counts.md). Run `node kriv/spec/verify.mjs`.
- [ ] Run `git diff --check`.
- [ ] Update [docs/progress/README.md](../progress/README.md) and add a [progress-log.md](../progress/progress-log.md) entry.
- [ ] Keep the docs-only PR separate from code PRs.

## D. Benchmark or report change

- [ ] Build the release compiler after the last code change.
- [ ] Use the fixed setting from [Project context](../progress/context.md#benchmark-setting): `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat, 4 fix rounds, suite `dev`. The harness stops on any other model or thinking value; the held-out v2 rules are in the same section.
- [ ] Run `node kriv/spec/verify.mjs`; it checks that `bench/reference/kriv.md` matches the spec reference and stdlib before new runs.
- [ ] Use a new report name, work directory, and run ID. Keep raw data in `bench/runs/`.
- [ ] Check the run manifest records the model, reasoning effort, concurrency, no-fix mode, and fix-round limit.
- [ ] Add the report pair (`.md` and `.json`) to the folder for its stage and phase under `bench/results/` (see [Benchmark naming](templates.md#benchmark-naming) and [Folder layout](../../bench/results/README.md#folder-layout)).
- [ ] Update [bench/results/README.md](../../bench/results/README.md), [dev-results.md](../progress/dev-results.md), [docs/progress/README.md](../progress/README.md), [patch-plan.md](../progress/patch-plan.md), and [progress-log.md](../progress/progress-log.md).
- [ ] Pull every number from the JSON report. Do not edit report files by hand.
- [ ] Note the reference version, first-draft variance, new failures, and recovered tasks.
- [ ] Run `git diff --check` and check that `bench/runs/` is not staged.

## E. Archive an old plan

Follow [docs/archive/plans/README.md](../archive/plans/README.md) for scope, copy/move rule, header, index row, links, and checks.

- [ ] Archive only a finished, replaced, or rejected plan; keep current plans active.
- [ ] Run `node kriv/spec/verify.mjs` (it checks archived plans automatically) and `git diff --check`.
- [ ] Add a [progress-log.md](../progress/progress-log.md) entry if the move changes current state or links.

## F. v1 language feature

- [ ] Read the v1 plan, the locked spec delta, and the locked experiment for this feature in [patch-plan.md](../progress/patch-plan.md). v0 stays frozen: do not edit v0 spec rows, reference, fixtures, v0 tests, task files, `bench/reference/kriv.md`, or kept v0 reports. The v1 file layout is in [patch-plan.md](../progress/v1-scope.md#v1-file-layout-locked).
- [ ] Add or change the feature only in v1 files: `kriv/spec/v1/`, `kriv/compiler/tools/gen_tables_v1.mjs`, the `kriv-v1` compiler target, and v1 test files. Run the v1 verifier and generator for v1 files; do not run the v0 spec-first steps in [workflow.md](workflow.md#3-implement) for a v1 change.
- [ ] Add the v1 tests listed in the spec delta. They assert exact error sets, runtime evaluation order, formatter output and idempotence, and v1 task validation.
- [ ] Add the v1 spec check step to [routes.mjs](routes.mjs) when the v1 files exist in Phase 1, and update the generated route and check tables.
- [ ] Run the route checks in [When to run which check](#when-to-run-which-check), then the locked experiment at the fixed setting: one feature at a time, the pre-registered report names and runs, and the keep rule in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates).
- [ ] On a reject, revert the v1 files for the feature and record the decision; do not retry it without a new plan. On a keep, refresh the baseline by the baseline refresh rule and record it in [dev-results.md](../progress/dev-results.md).
- [ ] Record the run and decision in [dev-results.md](../progress/dev-results.md), [docs/progress/README.md](../progress/README.md), [progress-log.md](../progress/progress-log.md), and [patch-plan.md](../progress/patch-plan.md). Keep held-out v2 locked until the v1 dev gates pass.

## Counts and generated files

Source of truth:

- Error classes, states, messages, and reasons: `kriv/spec/errors.md`.
- Stdlib signatures and rules: `kriv/spec/stdlib.md`.
- Reference size and token gate: `kriv/spec/reference.md`; measured tokenizer counts: `kriv/spec/reference-tokens.json`.
- Fixtures: `kriv/spec/repairs/` and `kriv/spec/repairs/README.md`.
- Task sets: `bench/tasks/dev/`, `bench/tasks/heldout/`, and `bench/tasks/heldout-v2/`.

Generated by `node kriv/compiler/tools/gen_tables.mjs`; never edit by hand:

- `kriv/compiler/src/catalog.rs`
- `kriv/compiler/src/stdlib.rs`
- `kriv/spec/no-fix.md`
- `kriv/spec/counts.md`

`gen_tables.mjs` and `verify.mjs` share one spec-source reader and ledger calculation in [kriv/spec/spec_sources.mjs](../../kriv/spec/spec_sources.mjs); change parsing, repair-fixture rules, or ledger rules there once.

Change routes and check steps live in [routes.mjs](routes.mjs). It owns each route's owner docs, guide links, checklist section, and required checks. Never edit the generated route table in [AGENTS.md](../../AGENTS.md) or the check matrix under [When to run which check](#when-to-run-which-check) by hand; run `node docs/development/routes.mjs --write` after changing a route, a link, or a check step.

Current counts live in [kriv/spec/counts.md](../../kriv/spec/counts.md): spec counts (error codes, fix share, repair fixtures, stdlib signatures, reference size, token gate, measured tokens) and task-set sizes (dev, held-out, and held-out v2 tasks). Living docs link to it instead of repeating a current count. After you add or change a class, fixture, signature, reference text, or task:

1. If `reference.md` changed, re-measure the token counts and update `kriv/spec/reference-tokens.json`.
2. Run `node kriv/compiler/tools/gen_tables.mjs`. It regenerates the compiler tables, `no-fix.md`, and `counts.md` from the shared `kriv/spec/spec_sources.mjs` reader and ledger; the task rows count directories under `bench/tasks/dev/`, `bench/tasks/heldout/`, and `bench/tasks/heldout-v2/`.
3. Run `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`; the compiler tests read the generated tables and `kriv/spec/counts.md`, so no test count edits are needed.
4. When you add a fixture, add its row and code to `kriv/spec/repairs/README.md`; the shared `kriv/spec/spec_sources.mjs` reader checks that the table lists every fixture directory with the right code.
5. Run `node kriv/spec/verify.mjs`. It reports the repair-fixture problems from `spec_sources.mjs` and checks the counts ledger, the no-fix summary, living-doc ledger links, every link, anchor, and reachable doc, and the generated route table and check matrix.

Frozen records keep the numbers they recorded: the archived stage records (`docs/archive/m1-decisions.md` through `docs/archive/m5-decisions.md`, `docs/archive/m5-report.md`, `docs/archive/core-plan.md`, and `docs/archive/plan-visual.md`), `docs/archive/plans/`, the archived log and results (`docs/archive/progress-log-2026-12.md` and `docs/archive/dev-results-m5.md`), past entries in `docs/progress/progress-log.md` and `docs/progress/dev-results.md`, and benchmark report files under `bench/results/`. Do not rewrite them to match new counts or facts; add a new dated entry or link to the counts ledger instead.

## When to run which check

The table below is generated from [routes.mjs](routes.mjs) by `node docs/development/routes.mjs --write`; [verify.mjs](../../kriv/spec/verify.mjs) fails when it drifts.

Run one route's checks from the repository root with `node check.mjs <route>`, or every required check with `node check.mjs`. It stops at the first failure and installs benchmark dependencies in `bench/` when they are missing. Prerequisites are in [context.md](../progress/context.md#commands); step commands and route check sets live in [routes.mjs](routes.mjs).

<!-- check-routes:start -->
| Change | Required checks |
| --- | --- |
| Safe fix (`state: fix`) · `safe-fix` | `git diff HEAD --check`; `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`; `cargo build --release --offline --manifest-path kriv/Cargo.toml`; `node kriv/spec/verify.mjs` |
| No-fix diagnostic (`state: no-fix`) · `no-fix` | `git diff HEAD --check`; `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`; `cargo build --release --offline --manifest-path kriv/Cargo.toml`; `node kriv/spec/verify.mjs` |
| v1 language feature (new v1 files) · `v1-feature` | `git diff HEAD --check`; `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`; `cargo build --release --offline --manifest-path kriv/Cargo.toml`; `node kriv/spec/verify.mjs` |
| Docs or progress update · `docs` | `git diff HEAD --check`; `node kriv/spec/verify.mjs` |
| Benchmark run, report, or task files · `benchmark` | `git diff HEAD --check`; `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`; `cargo build --release --offline --manifest-path kriv/Cargo.toml`; `node kriv/spec/verify.mjs`; `cd bench && npm test`; `cd bench && npm run typecheck`; `cd bench && node cli.ts validate --suite dev`; `cd bench && node cli.ts validate --suite dev --lang kriv`; `cd bench && node cli.ts validate --suite heldout`; `cd bench && node cli.ts validate --suite heldout --lang kriv`; `cd bench && node cli.ts validate --suite heldout-v2`; `cd bench && node cli.ts validate --suite heldout-v2 --lang kriv` |
| Harness, check, or CI workflow files · `harness` | `git diff HEAD --check`; `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`; `cargo build --release --offline --manifest-path kriv/Cargo.toml`; `node kriv/spec/verify.mjs`; `cd bench && npm test`; `cd bench && npm run typecheck`; `cd bench && node cli.ts validate --suite dev`; `cd bench && node cli.ts validate --suite dev --lang kriv`; `cd bench && node cli.ts validate --suite heldout`; `cd bench && node cli.ts validate --suite heldout --lang kriv`; `cd bench && node cli.ts validate --suite heldout-v2`; `cd bench && node cli.ts validate --suite heldout-v2 --lang kriv` |
| Archive an old plan · `archive` | `git diff HEAD --check`; `node kriv/spec/verify.mjs` |
<!-- check-routes:end -->

Run the smallest focused test while editing. Run the route before the dev run or PR, and the full `node check.mjs` set before you ask for review. Record the exact check results in the progress log and PR.

## Ready to ship

- [ ] The request is checked item by item: paths, names, formats, counts, and links.
- [ ] All required checks pass (`node check.mjs` passes, or `node check.mjs <route>` for this change).
- [ ] CI passes on the pull request (and on push to `main` after merge): the spec checks, and for code paths the full `node check.mjs` set.
- [ ] Progress files are updated: `README.md`, `dev-results.md` (if a run happened), `patch-plan.md` (if the active plan changed), `progress-log.md`.
- [ ] Report files and their entries in benchmark READMEs are added (if a run was kept).
- [ ] `git diff --check` is clean and `git status --short` shows only intended files.
- [ ] No API key, secret, or raw run directory is staged.
- [ ] The branch is fresh from `main`, with only this change.
- [ ] The commit has a clear title and body.
- [ ] The PR targets `main`, includes checks and caveats, and does not change another open PR branch.
