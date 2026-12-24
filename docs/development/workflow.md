# Development workflow

This page gives the order of one work block and its decision gates. Rules, settings, commands, and terms have one owner:

- [GLOSSARY.md](../../GLOSSARY.md) owns the domain terms.
- [Project context](../progress/context.md) owns the goal, frozen v0 rules, benchmark setting, rules for new fixes, commands, and file map.
- [Bench README](../../bench/README.md) owns harness commands, task format, classification, and metric definitions.
- [Bench results README](../../bench/results/README.md) owns the report catalogue, shared run conventions, and headline results.
- [Spec README](../../kriv/spec/README.md) and [repairs README](../../kriv/spec/repairs/README.md) own catalog, fixture, and spec-check rules.

Record results with [templates.md](templates.md). Update files with [checklists.md](checklists.md).

## 1. Pick one target

Pick your change type in [AGENTS.md](../../AGENTS.md#1-route-your-change) and read the owner docs it names. Open [patch-plan.md](../progress/patch-plan.md) before any fix or diagnostic work. Check the branch and working tree.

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

For a v1 language feature, do not run the v0 steps below: v0 stays frozen, and the v0 spec, catalog, fixtures, and tests must not change. Work only in the v1 files named in the locked [v1 file layout](../progress/patch-plan.md#v1-file-layout-locked), use the v1 generator and the v1 verifier, and follow checklist F in [checklists.md](checklists.md#f-v1-language-feature). The v1 feature checks live in the route table in [AGENTS.md](../../AGENTS.md#1-route-your-change).

For v0 changes, use this order so generated files and counts stay correct:

1. **Spec first.** Add or change the row in [errors.md](../../kriv/spec/errors.md). Run `node kriv/compiler/tools/gen_tables.mjs` to update the generated tables, `no-fix.md`, and `counts.md`. Never edit generated files by hand.
2. **Fix fixture (safe fix only).** Add a fixture `kriv/spec/repairs/NN-name/` with `broken/`, `fixed/`, and `error.json`; update [repairs/README.md](../../kriv/spec/repairs/README.md). `error.json` has one error and one patch that gives a clean check. A `no-fix` class gets no fixture.
3. **Compiler and tests.** Add the parser, checker, or fixer code. Add focused tests in `kriv/compiler/tests/m4.rs` for error data, scope limits, and recovery. Check the exact error set so one unrelated error cannot slip in.
4. **Counts and docs.** After a fixture or spec change, rerun `node kriv/compiler/tools/gen_tables.mjs` so [counts.md](../../kriv/spec/counts.md) and the generated tables stay current. Then run `node kriv/spec/verify.mjs`; fix every stale count, link, or anchor it reports. Use [checklists.md](checklists.md#counts-and-generated-files) for the fixture-table and test-count rules.
5. **Local checks.** Run the smallest focused test while working. While editing, run `node check.mjs <route>` for your change route. Before the dev run or PR, run `node check.mjs` from the repository root; it checks the required tools and runs every required repo check in order. Route names and check sets are in [routes.mjs](routes.mjs); the generated table in [checklists.md](checklists.md#when-to-run-which-check) lists the checks for each route.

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
