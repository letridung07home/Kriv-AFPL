# Development checklists

Use the checklist that matches the change. Each checklist ends with the checks and records required before a PR. The workflow and decision gates are in [workflow.md](workflow.md).

## Before any edit

- [ ] AI agents: read [AGENTS.md](../../AGENTS.md) first.
- [ ] Read [Current state](../progress/README.md), [Project context](../progress/context.md), and the active [patch plan](../progress/patch-plan.md).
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
- [ ] Update every count and generated file in [Counts and generated files](#counts-and-generated-files).
- [ ] Run the checks in [When to run which check](#when-to-run-which-check).
- [ ] Run the 25 dev tasks at the M5 setting and apply the fix keep rule.
- [ ] Record the row, analysis, caveats, and decision in [dev-results.md](../progress/dev-results.md).

## B. No-fix diagnostic (`state: no-fix`)

- [ ] The message, place, `found`, `needed`, and state are exact.
- [ ] Add the row and stored reason to [errors.md](../../kriv/spec/errors.md) and run `node kriv/compiler/tools/gen_tables.mjs`.
- [ ] Add the compiler diagnostic and recovery. The parser or checker skips the bad construct, not the rest of the file.
- [ ] Cover each recovery boundary that matters: nested blocks, wrapped lines, top-level use, or later statements.
- [ ] Test the exact error set and check that no `E007`, `E101`, or later statement error slips in.
- [ ] Add no repair fixture; fixtures are only for `fix` classes.
- [ ] Update every count and generated file in [Counts and generated files](#counts-and-generated-files).
- [ ] Run the checks in [When to run which check](#when-to-run-which-check).
- [ ] Run the 25 dev tasks at the M5 setting. Compare the target cascade, clearing after one edit, new failures, and net result.
- [ ] Record the row, analysis, caveats, and decision in [dev-results.md](../progress/dev-results.md). Do not run held-out for a diagnostic alone.

## C. Docs-only change

- [ ] Every relative link resolves; check changed anchors.
- [ ] Add new docs to the link list in `kriv/spec/verify.mjs`.
- [ ] Update stale counts only if the docs change them; run `node kriv/spec/verify.mjs`.
- [ ] Run `git diff --check`.
- [ ] Update [docs/progress/README.md](../progress/README.md) and add a [progress-log.md](../progress/progress-log.md) entry.
- [ ] Keep the docs-only PR separate from code PRs.

## D. Benchmark or report change

- [ ] Build the release compiler after the last code change.
- [ ] Use the M5 setting from [Project context](../progress/context.md#benchmark-setting): `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat, 4 fix rounds, suite `dev`.
- [ ] Use a new report name, work directory, and run ID. Keep raw data in `bench/runs/`.
- [ ] Check the run manifest records the model, reasoning effort, concurrency, no-fix mode, and fix-round limit.
- [ ] Add the report pair (`.md` and `.json`) to `bench/results/`.
- [ ] Update [bench/README.md](../../bench/README.md), [bench/results/README.md](../../bench/results/README.md), [dev-results.md](../progress/dev-results.md), [docs/progress/README.md](../progress/README.md), [patch-plan.md](../progress/patch-plan.md), and [progress-log.md](../progress/progress-log.md).
- [ ] Pull every number from the JSON report. Do not edit report files by hand.
- [ ] Note the reference version, first-draft variance, new failures, and recovered tasks.
- [ ] Run `git diff --check` and check that `bench/runs/` is not staged.

## E. Archive an old plan

Follow [docs/archive/plans/README.md](../archive/plans/README.md) for scope, copy/move rule, header, index row, links, and checks.

- [ ] Archive only a finished, replaced, or rejected plan; keep current plans active.
- [ ] Run `node kriv/spec/verify.mjs` (it checks archived plans automatically) and `git diff --check`.
- [ ] Add a [progress-log.md](../progress/progress-log.md) entry if the move changes current state or links.

## Counts and generated files

Source of truth:

- Error classes, states, messages, and reasons: `kriv/spec/errors.md`.
- Fixtures: `kriv/spec/repairs/` and `kriv/spec/repairs/README.md`.
- Counts in tests and docs must match the catalog and fixture set.

Generated by `node kriv/compiler/tools/gen_tables.mjs`; never edit by hand:

- `kriv/compiler/src/catalog.rs`
- `kriv/compiler/src/stdlib.rs`
- `kriv/spec/no-fix.md`

Update counts in every place that states them:

- `docs/m1-decisions.md`
- `docs/plan-visual.md`
- `docs/core-plan.md`
- `README.md`
- `kriv/spec/README.md`
- `kriv/spec/repairs/README.md`
- `kriv/compiler/tests/m2.rs`
- `kriv/compiler/tests/m4.rs`
- `kriv/spec/verify.mjs` (fixture count and list checks)
- `docs/progress/README.md`
- `docs/progress/context.md`
- `docs/progress/patch-plan.md`

Run `node kriv/spec/verify.mjs` first. It reports stale numbers in the exact lines it checks. Then search the other files for the old counts.

## When to run which check

Run every check in the table below with one command from the repository root: `node check.mjs`. Prerequisites and the step list are in [context.md](../progress/context.md#commands). It stops at the first failure and installs benchmark dependencies in `bench/` when they are missing.

Use the row for your change type for a focused loop while editing. Run `node check.mjs` before the dev run or PR.

| Change | Required checks |
| --- | --- |
| Docs only | `node kriv/spec/verify.mjs`; `git diff --check` |
| Spec, catalog, fixture, compiler, parser, or test | `node kriv/spec/verify.mjs`; `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`; release build; `git diff --check` |
| Error-detail or other non-fix compiler/harness change | `node kriv/spec/verify.mjs`; `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`; release build; `cd bench && npm test` and `npm run typecheck`; `cd bench && node cli.ts validate --suite dev --lang kriv` and `--suite heldout --lang kriv`; `git diff --check` |
| Benchmark harness or task files | `cd bench && npm test`; `node cli.ts validate --suite dev --lang kriv`; `node cli.ts validate --suite heldout --lang kriv`; `node kriv/spec/verify.mjs`; release build before any report; `git diff --check` |
| Kept dev report | Release build first; spec verify; workspace tests; `git diff --check` |

Run the smallest focused test while editing. Run the full row before the dev run or PR. Record the exact check results in the progress log and PR.

## Ready to ship

- [ ] The request is checked item by item: paths, names, formats, counts, and links.
- [ ] All required checks pass (`node check.mjs` passes, or each required check for this change).
- [ ] CI passes on the pushed branch: the spec checks, and for code paths the full `node check.mjs` set.
- [ ] Progress files are updated: `README.md`, `dev-results.md` (if a run happened), `patch-plan.md` (if the active plan changed), `progress-log.md`.
- [ ] Report files and their entries in benchmark READMEs are added (if a run was kept).
- [ ] `git diff --check` is clean and `git status --short` shows only intended files.
- [ ] No API key, secret, or raw run directory is staged.
- [ ] The branch is fresh from `main`, with only this change.
- [ ] The commit has a clear title and body.
- [ ] The PR targets `main`, includes checks and caveats, and does not change another open PR branch.
