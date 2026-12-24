# Development workflow

This page gives the order of one work block, its decision gates, file checklists, and check rules. Current state, numbers, and the next step stay in [docs/progress/README.md](../progress/README.md). AI agents: start with [AGENTS.md](../../AGENTS.md), which routes by change type.

Rules, settings, commands, and terms have one owner:

- [GLOSSARY.md](../../GLOSSARY.md) owns the domain terms.
- [Project context](../progress/context.md) owns the goal, frozen v0 rules, benchmark setting, rules for new fixes, commands, and file map.
- [Bench README](../../bench/README.md) owns harness commands, task format, classification, and metric definitions.
- [Bench results README](../../bench/results/README.md) owns the report catalogue, shared run conventions, and headline results.
- [Spec README](../../kriv/spec/README.md) and [repairs README](../../kriv/spec/repairs/README.md) own catalog, fixture, and spec-check rules.
- [routes.mjs](routes.mjs) owns the check steps and required checks for each route; [check.mjs](../../check.mjs) runs them.
- [spec.yml](../../.github/workflows/spec.yml) runs the spec checks; [ci.yml](../../.github/workflows/ci.yml) runs `node check.mjs` on code paths.
- [Archive index](../archive/README.md) and [archived plans](../archive/plans/README.md) hold history.

Record results with [templates.md](templates.md). Each checklist in [File checklists](#file-checklists) ends with the checks and records required before a PR.

## 1. Pick one target

Pick your change type in [AGENTS.md](../../AGENTS.md#1-route-your-change) and read the owner docs it names. Open [patch-plan.md](../progress/patch-plan.md) before any fix or diagnostic work. Check the branch and working tree (`git branch --show-current`, `git status --short`).

Use the target rule in [Project context](../progress/context.md#rules-for-new-fixes). Reassess a low-cost class before spending work on it. Stop work on a class when it no longer appears at the top of round cost.

A historical held-out cost can select a target. The held-out v2 run only confirms a gain after the dev gates pass. Do not tune a fix to held-out, held-out v2, or a task by name.

Classify the change before you edit files:

| Change | What it gives the agent | Fixture | Gate |
| --- | --- | --- | --- |
| Safe fix (`state: fix`) | One exact patch on the error | At least one repair fixture | Dev keep rule, then held-out v2 after the dev gates pass |
| No-fix diagnostic (`state: no-fix`) | A clear error and recovery, with no patch | None | Target cascade, net dev result, and the keep rule in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates); fix keep rule does not apply |
| Docs or progress update | Clearer plan, state, or results | None | Spec checks and diff review |
| Benchmark harness or task change | A better measurement | None | Harness tests, task validation, and a fresh baseline if results change |

## 2. Scope the change

Write the scope before code so the patch stays small.

For a safe fix:

- Name the exact code, message, place, `found`, `needed`, and edit.
- List the cases in scope and the cases that stay `no-fix`.
- Pick the next fixture number and the positive and negative tests.
- Record the plan in [patch-plan.md](../progress/patch-plan.md).

For a no-fix diagnostic:

- Name the exact code, message, place, `found`, `needed`, and state `no-fix`.
- Define the recovery boundary. The parser or checker must skip the bad construct and still parse the code after it.
- List the forms that must not cascade, such as nested blocks, wrapped lines, or top-level use.
- Add a test that checks the exact error set, not only the new error.
- Record the plan in [patch-plan.md](../progress/patch-plan.md).

For docs or benchmark work, name the reader, the files to add or change, and the links to update. Do not change language behavior in a docs PR.

## 3. Implement

For a v1 language feature, do not run the v0 steps below: v0 stays frozen, and the v0 spec, catalog, fixtures, and tests must not change. Work only in the v1 files named in the locked [v1 file layout](../progress/v1-scope.md#v1-file-layout-locked), use the v1 generator and the v1 verifier, and follow [checklist F](#f-v1-language-feature). The v1 feature checks live in the route table in [AGENTS.md](../../AGENTS.md#1-route-your-change).

For v0 changes, use this order so generated files and counts stay correct:

1. **Spec first.** Add or change the row in [errors.md](../../kriv/spec/errors.md). Run `node kriv/compiler/tools/gen_tables.mjs` to update the generated tables, `no-fix.md`, and `counts.md`. Never edit generated files by hand.
2. **Fix fixture (safe fix only).** Add a fixture `kriv/spec/repairs/NN-name/` with `broken/`, `fixed/`, and `error.json`; update [repairs/README.md](../../kriv/spec/repairs/README.md). `error.json` has one error and one patch that gives a clean check. A `no-fix` class gets no fixture.
3. **Compiler and tests.** Add the parser, checker, or fixer code. Add focused tests in `kriv/compiler/tests/m4.rs` for error data, scope limits, and recovery. Check the exact error set so one unrelated error cannot slip in.
4. **Counts and docs.** After a fixture or spec change, rerun `node kriv/compiler/tools/gen_tables.mjs` so [counts.md](../../kriv/spec/counts.md) and the generated tables stay current. Then run `node kriv/spec/verify.mjs`; fix every stale count, link, or anchor it reports. Use [Counts and generated files](#counts-and-generated-files) for the fixture-table and test-count rules.
5. **Local checks.** Run the smallest focused test while working. While editing, run `node check.mjs <route>` for your change route. Before the dev run or PR, run `node check.mjs` from the repository root; it checks the required tools and runs every required repo check in order. Route names and check sets are in [routes.mjs](routes.mjs); [When to run which check](#when-to-run-which-check) lists the checks for each route.

## 4. Run and judge the dev set

Use the fixed setting from [Project context](../progress/context.md#benchmark-setting) and [bench/README.md](../../bench/README.md): the dev set, hosted `hy4-flash`, thinking off (`KRIV_BENCH_REASONING_EFFORT=none`), concurrency 4, fresh chat per task, 4 fix rounds, and `fix` patches offered (except a `--no-fix` comparison). The harness enforces the setting: `KRIV_BENCH_MODEL` must be `hy4-flash` and `KRIV_BENCH_REASONING_EFFORT` must be `none` when set (both are the defaults when unset), and any other value stops the run before it starts.

Before the run:

1. Rebuild the release compiler after the last code change: `cargo build --release --offline --manifest-path kriv/Cargo.toml`. `collect` verifies with the release binary, so an old binary gives wrong results.
2. Run the spec checks and workspace tests. `node kriv/spec/verify.mjs` also checks that `bench/reference/kriv.md` matches `reference.md` plus `stdlib.md`.
3. Use a new report name, work directory, and run ID. Do not reuse an old work directory.

From `bench/` (use the folder for the run's stage and phase for `<stage-folder>`):

```bash
KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
  node cli.ts run --agent openai --lang kriv --suite dev \
  --out results/<stage-folder>/<name> --work-dir runs/<name> \
  --run-id <id> --concurrency 4 \
  --title "<title>" --note "<scope and decision rule>"
```

The harness runs v0 Kriv only. A v0 run must not be saved under `results/v1/`; a v1 run starts only after the harness v1 mode exists (v1 plan, Phase 1). Set `KRIV_BENCH_API_KEY` and `KRIV_BENCH_BASE_URL` in the environment or project secrets. Keep raw workspaces in `bench/runs/` (ignored by git). Keep the report pair (`<name>.md` and `<name>.json`) in the folder for its stage and phase under `bench/results/` (folders and naming: [results/README.md](../../bench/results/README.md#folder-layout) and [templates.md](templates.md#benchmark-naming)).

If those secrets are not set, finish the local checks, record the dev run as pending, and give the exact run command. Do not add a placeholder report or a guessed number.

The keep rule needs more than one dev run at the fixed setting: repeat the run with a new report name, work directory, and run ID, and apply the run plan and bars in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates).

Compare each new report with the current baseline before deciding:

- Read numbers from the JSON report. Do not copy or edit report numbers by hand.
- Compare one-try, final pass, first draft, mean fix rounds, fix success, top class costs, and task-by-task changes.
- Audit every new failure and every recovered task.
- Check the reference and test-set version. A report built with a different reference (for example, one before or after `fake.missing_file`) has a stated caveat.
- Treat a one-task change with care when first-draft passes differ. Run variance can be as large as the gap.

### Decision gates

| Change | Gate | If it fails |
| --- | --- | --- |
| Safe fix | Apply the keep rule and stage gates in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates). | Reject it. Revert it and record the run; the kept report pair and archived plan are the record. Rejected code may stay on a pushed `experiment/<name>` branch. Do not merge it, and do not retry it without a new plan. |
| No-fix diagnostic | The error is clear, recovery stops the target cascade, and the error clears after one edit in the tasks that hit it. Record the net dev result and every caveat. | Fix the scope or recovery. If the net result is worse, do not keep it. |
| Held-out v2 check | Run held-out v2 once per language after the dev gates pass to confirm the gain. The older held-out set stays as history. | Do not tune to held-out or held-out v2. Record the result, and stop work on the class if the gain does not hold. |

A diagnostic is not a fix class, so the fix keep rule does not apply. The diagnostic gate above still applies, and the keep rule in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates) applies when the active plan says to keep a compiler change. Do not run held-out or held-out v2 for a diagnostic alone; confirm on held-out v2 only through the stage gates in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates).

After the decision, update the records:

- Add the row and analysis to [dev-results.md](../progress/dev-results.md).
- Update [docs/progress/README.md](../progress/README.md) with the new state and next step.
- Add a dated entry to [progress-log.md](../progress/progress-log.md).
- Update [patch-plan.md](../progress/patch-plan.md).
- If the report is kept, file its pair in the folder for its stage and phase and add it to [bench/results/README.md](../../bench/results/README.md).

## 5. Review and check

Before commit:

1. Run `node check.mjs` from the repository root; it runs every required repo check, including `git diff HEAD --check`.
2. Inspect `git status --short` and confirm only the intended files changed.
3. Confirm the change matches the request exactly: paths, names, formats, counts, and report links.
4. For a large or risky change, run one independent audit after the edits. Fix the gaps that matter, then rerun the checks. Do not loop on audits.
5. Check that no secret, token, API key, or raw run directory is staged.

CI runs the spec checks on pull requests and pushes to `main` ([.github/workflows/spec.yml](../../.github/workflows/spec.yml)), and the full `node check.mjs` set on code paths ([.github/workflows/ci.yml](../../.github/workflows/ci.yml)). Open a pull request and fix any failure before merge.

## 6. Commit, push, and open a PR

Start from the latest `main` and carry only the files for this change:

```bash
git fetch origin main
git switch -c feat/<name> FETCH_HEAD
```

Use a fresh branch for each PR. Never reuse a merged or rejected branch for new work. Do not change another open PR branch. Keep a docs-only PR separate from a code PR.

Recommended branch names:

- `feat/<name>`: a fix, diagnostic, or feature.
- `docs/<name>`: docs only.
- `experiment/<name>`: a rejected experiment kept as a record.

Stage only the intended files. Keep raw files in `bench/runs/` out of git. Use the commit and PR templates in [templates.md](templates.md). A PR body states what changed and why, checks and results, the dev result and caveats (if a run was made), the decision and follow-up, and that unrelated PR branches were not changed.

Push the branch and open the PR into `main`. Check that the branch is clean and the PR base is `main`.

## 7. Close out

After merge:

- Update [docs/progress/README.md](../progress/README.md), [patch-plan.md](../progress/patch-plan.md), and add a [progress-log.md](../progress/progress-log.md) entry if the merge changed the state.
- When a plan is finished, replaced, or rejected, archive it with the steps in [docs/archive/plans/README.md](../archive/plans/README.md). Keep current plans in their active location.
- Keep rejected work out of the working line: the report pair and archived plan are the record, and rejected code may stay on a pushed `experiment/<name>` branch. Do not copy rejected code back to the working line.
- Run held-out v2 once per language only when the dev gate is met and the stage is ready to confirm. Held-out v2 uses the same one-run gate; the older held-out set stays as history.

## File checklists

Use the checklist that matches the change. Each checklist ends with the checks and records required before a PR. The workflow and decision gates are above.

### Before any edit

- [ ] AI agents: pick your change type in [AGENTS.md](../../AGENTS.md#1-route-your-change) and read the owner docs in that row.
- [ ] Read [Current state](../progress/README.md) and open the active [patch plan](../progress/patch-plan.md) before fix or diagnostic work.
- [ ] Know the current branch and working tree (`git branch --show-current`, `git status --short`).
- [ ] Pick one target or one docs change.
- [ ] Confirm the current numbers from the files; do not copy them from memory.
- [ ] Put docs-only work on a fresh `docs/` branch from `main`, separate from code branches.

### A. Safe fix class (`state: fix`)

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

### B. No-fix diagnostic (`state: no-fix`)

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

### C. Docs-only change

- [ ] Every relative link resolves; check changed anchors.
- [ ] Link every new doc from [README.md](../../README.md), [AGENTS.md](../../AGENTS.md), or another doc; `verify.mjs` finds docs and checks reachability.
- [ ] If you add or change a change route or check step, update [routes.mjs](routes.mjs), the route table in [AGENTS.md](../../AGENTS.md#1-route-your-change), and [When to run which check](#when-to-run-which-check).
- [ ] Do not copy current counts into docs; link to [kriv/spec/counts.md](../../kriv/spec/counts.md). Run `node kriv/spec/verify.mjs`.
- [ ] Run `git diff --check`.
- [ ] Update [docs/progress/README.md](../progress/README.md) and add a [progress-log.md](../progress/progress-log.md) entry.
- [ ] Keep the docs-only PR separate from code PRs.

### D. Benchmark or report change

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

### E. Archive an old plan

Follow [docs/archive/plans/README.md](../archive/plans/README.md) for scope, copy/move rule, header, index row, links, and checks.

- [ ] Archive only a finished, replaced, or rejected plan; keep current plans active.
- [ ] Run `node kriv/spec/verify.mjs` (it checks archived plans automatically) and `git diff --check`.
- [ ] Add a [progress-log.md](../progress/progress-log.md) entry if the move changes current state or links.

### F. v1 language feature

- [ ] Read the v1 plan, the locked spec delta, and the locked experiment for this feature in [patch-plan.md](../progress/patch-plan.md). v0 stays frozen: do not edit v0 spec rows, reference, fixtures, v0 tests, task files, `bench/reference/kriv.md`, or kept v0 reports. The v1 file layout is in [patch-plan.md](../progress/v1-scope.md#v1-file-layout-locked).
- [ ] Add or change the feature only in v1 files: `kriv/spec/v1/`, `kriv/compiler/tools/gen_tables_v1.mjs`, the `kriv-v1` compiler target, and v1 test files. Run the v1 verifier and generator for v1 files; do not run the v0 spec-first steps in [Implement](#3-implement) for a v1 change.
- [ ] Add the v1 tests listed in the spec delta. They assert exact error sets, runtime evaluation order, formatter output and idempotence, and v1 task validation.
- [ ] Add the v1 spec check step to [routes.mjs](routes.mjs) when the v1 files exist in Phase 1, and update the route table in [AGENTS.md](../../AGENTS.md#1-route-your-change) and [When to run which check](#when-to-run-which-check).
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

Change routes and check steps live in [routes.mjs](routes.mjs): each route has an id, a change label, and a list of required checks. `check.mjs` reads them to select and run steps; `verify.mjs` checks that ids, labels, and check ids are complete and unique. The route table in [AGENTS.md](../../AGENTS.md#1-route-your-change) and [When to run which check](#when-to-run-which-check) are written by hand; keep them in sync with `routes.mjs` when a route or check changes.

Current counts live in [kriv/spec/counts.md](../../kriv/spec/counts.md): spec counts (error codes, fix share, repair fixtures, stdlib signatures, reference size, token gate, measured tokens) and task-set sizes (dev, held-out, and held-out v2 tasks). Living docs link to it instead of repeating a current count. After you add or change a class, fixture, signature, reference text, or task:

1. If `reference.md` changed, re-measure the token counts and update `kriv/spec/reference-tokens.json`.
2. Run `node kriv/compiler/tools/gen_tables.mjs`. It regenerates the compiler tables, `no-fix.md`, and `counts.md` from the shared `kriv/spec/spec_sources.mjs` reader and ledger; the task rows count directories under `bench/tasks/dev/`, `bench/tasks/heldout/`, and `bench/tasks/heldout-v2/`.
3. Run `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`; the compiler tests read the generated tables and `kriv/spec/counts.md`, so no test count edits are needed.
4. When you add a fixture, add its row and code to `kriv/spec/repairs/README.md`; the shared `kriv/spec/spec_sources.mjs` reader checks that the table lists every fixture directory with the right code.
5. Run `node kriv/spec/verify.mjs`. It reports the repair-fixture problems from `spec_sources.mjs` and checks the counts ledger, the no-fix summary, living-doc ledger links, every link, anchor, and reachable doc.

Frozen records keep the numbers they recorded: the archived stage records (`docs/archive/m1-decisions.md` through `docs/archive/m5-decisions.md`, `docs/archive/m5-report.md`, `docs/archive/core-plan.md`, and `docs/archive/plan-visual.md`), `docs/archive/plans/`, the archived log and results (`docs/archive/progress-log-2026-12.md` and `docs/archive/dev-results-m5.md`), past entries in `docs/progress/progress-log.md` and `docs/progress/dev-results.md`, and benchmark report files under `bench/results/`. Do not rewrite them to match new counts or facts; add a new dated entry or link to the counts ledger instead.

## When to run which check

Run one route's checks from the repository root with `node check.mjs <route>`, or every required check with `node check.mjs`. It stops at the first failure and installs benchmark dependencies in `bench/` when they are missing. Prerequisites are in [context.md](../progress/context.md#commands); step commands, labels, and route check sets live in [routes.mjs](routes.mjs).

| Route ids | Required check steps |
| --- | --- |
| `safe-fix`, `no-fix`, `v1-feature` | `whitespace`, `rust-tests`, `release-build`, `spec` |
| `docs`, `archive` | `whitespace`, `spec` |
| `benchmark`, `harness` | all steps: `whitespace`, `rust-tests`, `release-build`, `spec`, `bench-tests`, `bench-typecheck`, and the six task validations (`validate-dev-typescript`, `validate-dev-kriv`, `validate-heldout-typescript`, `validate-heldout-kriv`, `validate-heldout-v2-typescript`, `validate-heldout-v2-kriv`) |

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

## Agent development needs

What the repo setup gives an AI agent:

- **Entry point:** [AGENTS.md](../../AGENTS.md) routes an agent by change type, links the owner docs and guide sections for each route, and points to the [glossary](../../GLOSSARY.md) and the code map.
- **Automatic enforcement:** [spec.yml](../../.github/workflows/spec.yml) runs [kriv/spec/verify.mjs](../../kriv/spec/verify.mjs) on pushes to `main` and pull requests. [ci.yml](../../.github/workflows/ci.yml) runs `node check.mjs` on pushes to `main` and pull requests that change `kriv/`, `bench/`, `check.mjs`, `docs/development/routes.mjs`, or workflows, so CI exercises the same full command an agent runs.
- **Drift feedback:** `verify.mjs` checks the generated counts ledger against the spec sources, fixtures, and task sets; that `bench/reference/kriv.md` matches the spec reference and stdlib; that living docs link to the ledger and do not copy spec counts; the repairs README table against the fixtures; every repo doc link and anchor; and that every doc is reachable from README or AGENTS. It also checks that route and step data in [routes.mjs](routes.mjs) is complete. `gen_tables.mjs` and `verify.mjs` share one spec-source parser, repair-fixture validator, and ledger calculation in `kriv/spec/spec_sources.mjs`, and the compiler tests read the generated tables and ledger instead of parsing `errors.md` and `stdlib.md`.
- **One local check command:** `node check.mjs` checks the required tools, then runs every required repo check in order and stops at the first failure; `node check.mjs <route>` runs only the checks for one route. Steps and check sets come from [routes.mjs](routes.mjs). It installs benchmark dependencies in `bench/` when they are missing. Prerequisites are in [context.md](../progress/context.md#commands).
- **Blocked handoff:** when a tool, an API key, or another prerequisite is missing, the agent runs the checks it can (or sees `node check.mjs` stop at the missing tool), records what could not run, and gives the exact command. See [step 4](#4-run-and-judge-the-dev-set).

Open gaps:

- A dev-set run needs hosted model secrets (`KRIV_BENCH_API_KEY`, `KRIV_BENCH_BASE_URL`). An agent cannot finish the keep or reject gate alone; the environment or a person must provide the secrets.
- `verify.mjs` cannot check that the linked owner docs stay true. Reviewers must keep `AGENTS.md` short and link-based.
- Neither CI nor `node check.mjs` runs the hosted-model dev or held-out benchmarks. Those stay manual and need a new report name and work directory.
