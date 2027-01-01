# Development workflow

This page gives one work block: its order, decision gates, file checklists, and check rules. Language work runs on two tracks: **growth** (features the language needs, taken from [language-target.md](../progress/language-target.md) and judged as sets) and **performance** (fix rounds and first-draft errors, judged by the keep rule). Name the track for every change. Current state and next step: [docs/progress/README.md](../progress/README.md). AI agents: start with [AGENTS.md](../../AGENTS.md), which routes by change type. Owners: [GLOSSARY.md](../../GLOSSARY.md) (terms), [Project context](../progress/context.md) (goal, frozen v0 rules, commands, file map), [fix rules](../progress/fix-rules.md) and [benchmark protocol](../progress/benchmark-protocol.md) (target rule, new-fix rules, setting, M6 protocol), [bench README](../../bench/README.md) and [results README](../../bench/results/README.md) (harness, task format, reports), [spec README](../../kriv/spec/README.md) and [repairs README](../../kriv/spec/repairs/README.md) (catalog, fixtures, spec checks), and [routes.mjs](routes.mjs) (check steps and route check sets, run by [check.mjs](../../check.mjs)). CI: [spec.yml](../../.github/workflows/spec.yml) runs the spec checks; [ci.yml](../../.github/workflows/ci.yml) runs `node check.mjs` on code paths. History: [archive index](../archive/README.md), [archived plans](../archive/plans/README.md). Record results with [templates.md](templates.md).

## 1. Pick one target

Pick your change type in [AGENTS.md](../../AGENTS.md#1-route-your-change) and read the owner docs it names. Name the track: growth (a set from [language-target.md](../progress/language-target.md#target-features-in-order)) or performance (a fix, diagnostic, or score-driven change). Open [patch-plan.md](../progress/patch-plan.md) before fix, diagnostic, or feature work. If the task changes frozen v0 (an existing v0 code, message, spec row, or test), check the active plan first: no new v0 work goes in unless the plan allows it. Check the branch and working tree (`git branch --show-current`, `git status --short`).

Use the target rule in [fix-rules.md](../progress/fix-rules.md#rules-for-new-fixes). Reassess a low-cost class before spending work on it; stop when a class no longer appears at the top of round cost. A historical held-out cost can select a target; held-out v2 only confirms a gain after the dev gates pass. Do not tune a fix to held-out, held-out v2, or a task by name.

| Change | Track | What it gives the agent | Fixture | Gate |
| --- | --- | --- | --- | --- |
| Safe fix (`state: fix`) | Performance | One exact patch on the error | At least one repair fixture | Performance keep rule, then held-out v2 after the active plan's gates pass |
| No-fix diagnostic (`state: no-fix`) | Performance | A clear error and recovery, with no patch | None | Diagnostic gate below; the fix keep rule does not apply |
| Language feature set | Growth | New forms or rules the language needs | None | Growth gate below; one set from [language-target.md](../progress/language-target.md) |
| Language feature for one error class | Performance | A familiar form that removes a named first-draft cost | None | Performance keep rule; the v1 feature route and files until a new scaffold exists |
| Docs or progress update | Either | Clearer plan, state, or results | None | Spec checks and diff review |
| Benchmark harness or task change | Either | A better measurement | None | Harness tests, task validation, and a fresh baseline if results change |

## 2. Scope the change

Write the scope before code so the patch stays small. For a safe fix, name the exact code, message, place, `found`, `needed`, and edit; list the cases in scope and the cases that stay `no-fix`; pick the next fixture number and the positive and negative tests. For a no-fix diagnostic, name the same data and state `no-fix`; define the recovery boundary so the parser or checker skips the bad construct and still parses the code after it; list the forms that must not cascade, such as nested blocks, wrapped lines, or top-level use; add a test that checks the exact error set, not only the new error. For both, record the plan in [patch-plan.md](../progress/patch-plan.md). For docs or benchmark work, name the reader, the files to add or change, and the links to update. Do not change language behavior in a docs PR.

For a language feature, state the track and the set. A growth set lists its forms from [language-target.md](../progress/language-target.md#target-features-in-order), the spec delta (grammar, types, evaluation order, formatter, error rows, tests), at least one example program, the reference token cost, and the pass and revert conditions. Scope and test the set as one unit; do not split it into single forms. A performance feature names one error class and the bars from the active plan. Record every planned language feature in [patch-plan.md](../progress/patch-plan.md).

## 3. Implement

For a v1 language feature, do not run the v0 steps below: v0 stays frozen, and the v0 spec, catalog, fixtures, and tests must not change. Work only in the v1 files named in the locked [v1 file layout](../progress/v1-scope.md#v1-file-layout-locked), use the v1 generator and the v1 verifier, and follow [checklist F](#f-v1-language-feature). The v1 feature checks live in the route table in [AGENTS.md](../../AGENTS.md#1-route-your-change). Growth features land in the next-version files too, never in frozen v0. A later version scaffold needs its own file layout, generator, verifier, route, and checklist; add them in the plan that starts that version.

For v0 changes, use this order so generated files and counts stay correct:

1. **Spec first.** Add or change the row in [errors.md](../../kriv/spec/errors.md). Run `node kriv/compiler/tools/gen_tables.mjs` to update the generated tables, `no-fix.md`, and `counts.md`. Never edit generated files by hand.
2. **Fix fixture (safe fix only).** Add a fixture `kriv/spec/repairs/NN-name/` with `broken/`, `fixed/`, and `error.json`, where one error and one patch give a clean check; update [repairs/README.md](../../kriv/spec/repairs/README.md). A `no-fix` class gets no fixture.
3. **Compiler and tests.** Add the parser, checker, or fixer code. Add focused tests in `kriv/compiler/tests/m4.rs` for error data, scope limits, and recovery. Check the exact error set so one unrelated error cannot slip in.
4. **Counts and docs.** After a fixture or spec change, rerun the generator, then `node kriv/spec/verify.mjs`; fix every stale count, link, or anchor it reports. See [Counts and generated files](#counts-and-generated-files) for fixture-table and test-count rules.
5. **Local checks.** Run the smallest focused test while working. Run `node check.mjs <route>` while editing, and `node check.mjs` from the repository root before the dev run or PR. Route names and check sets are in [routes.mjs](routes.mjs); [When to run which check](#when-to-run-which-check) lists them.

## 4. Run and judge the dev set

Use the fixed setting in [benchmark-protocol.md](../progress/benchmark-protocol.md#benchmark-setting) and [bench/README.md](../../bench/README.md): the dev set, hosted `hy4-flash`, thinking off (`KRIV_BENCH_REASONING_EFFORT=none`), concurrency 4, fresh chat per task, 4 fix rounds, and `fix` patches offered (except a `--no-fix` comparison). The harness stops the run on any other model or thinking value.

Before the run:

1. Rebuild the release compiler after the last code change: `cargo build --release --offline --manifest-path kriv/Cargo.toml`. `collect` verifies with the release binary, so an old binary gives wrong results.
2. Run `node kriv/spec/verify.mjs` and the workspace tests; `verify.mjs` also checks that `bench/reference/kriv.md` matches `reference.md` plus `stdlib.md`.
3. Use a new report name, work directory, and run ID. Do not reuse an old work directory.

From `bench/` (use the folder for the run's stage and phase for `<stage-folder>`):

```bash
KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
  node cli.ts run --agent openai --lang kriv --suite dev \
  --out results/<stage-folder>/<name> --work-dir runs/<name> \
  --run-id <id> --concurrency 4 \
  --title "<title>" --note "<scope and decision rule>"
```

The harness runs Kriv v0 by default. Add `--kriv-v1` with `--lang kriv` for a v1 run; it uses `bench/reference/kriv-v1.md` and the `kriv-v1` binary (build both binaries with `cargo build --release --offline --manifest-path kriv/Cargo.toml`), and the report records `krivV1: true` and the Kriv v1 baseline. A v0 run must not be saved under `results/v1/`. Set `KRIV_BENCH_API_KEY` and `KRIV_BENCH_BASE_URL` in the environment or project secrets. Keep raw workspaces in `bench/runs/` (ignored by git). The report entry in its stage/phase folder under `bench/results/` is `<name>.md` plus the small summary `<name>.json`; `collect` and `run` also write the full `<name>.full.json` (gitignored), which goes to the `bench-runs` GitHub release. When `GITHUB_TOKEN` or `GH_TOKEN` is set with release write access, `collect` and `run` upload the full file automatically before they write the summary. Without a token, publish it later from `bench/`:

```bash
node cli.ts publish-full results/<stage-folder>/<name>.full.json
```

If the upload fails, the command stops without writing the summary; the full file and `.md` stay locally. Fix the token or network and run the same command again. If the token is not set, keep the summary and `.md` and give the publish command. Folders and naming: [results/README.md](../../bench/results/README.md#folder-layout), [templates.md](templates.md#benchmark-naming).

If those secrets are not set, finish the local checks, record the dev run as pending, and give the exact run command. Do not add a placeholder report or a guessed number.

Judge by track. A performance change follows the keep rule: it needs more than one dev run at the fixed setting, so repeat with a new report name, work directory, and run ID, and apply the run plan and bars in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates). A growth set runs the dev set at the fixed setting once per set (or more when the active plan says so) to measure its effect and check for a clear regression; a flat score does not block a growth keep. For both tracks, compare each new report with the current baseline before deciding:

- Read numbers from the JSON report. Do not copy or edit report numbers by hand.
- Compare one-try, final pass, first draft, mean fix rounds, fix success, top class costs, and task-by-task changes. Audit every new failure and every recovered task.
- Check the reference and test-set version. A report built with a different reference (for example, one before or after `fake.missing_file`) has a stated caveat.
- Treat a one-task change with care when first-draft passes differ. Run variance can be as large as the gap.

### Decision gates

Name the track before the run. The active plan owns the numeric bars; this table maps each track and change to its gate. The growth gate is defined in [language-target.md](../progress/language-target.md#growth-gate); the performance keep rule is the [stage gates](../progress/patch-plan.md#stage-goal-and-gates) in the active plan.

| Track | Change | Gate | If it fails |
| --- | --- | --- | --- |
| Performance | Safe fix | Apply the keep rule and stage gates in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates). | Reject it. Revert it and record the run; the kept report pair and archived plan are the record. Rejected code may stay on a pushed `experiment/<name>` branch. Do not merge it, and do not retry it without a new plan. |
| Performance | No-fix diagnostic | The error is clear, recovery stops the target cascade, and the error clears after one edit in the tasks that hit it. Record the net dev result and every caveat. | Fix the scope or recovery. If the net result is worse, do not keep it. |
| Growth | Language feature set | Pass the [growth gate](../progress/language-target.md#growth-gate): exact spec delta, tests, at least one example program, reference token cost, and design review. The dev run must show no clear regression: mean final pass stays in the baseline range or better, and each new stable-pass failure has a found cause and a fix. A flat one-try rate does not block a growth keep. | Fix the set or revert it. Record the run and the reason. Do not keep a clear regression. |
| Performance or growth | Held-out v2 check | Run held-out v2 once per language after the active plan's release gate passes, to confirm the gain. The older held-out set stays as history. | Do not tune to held-out or held-out v2. Record the result, and stop work on the class or set if the gain does not hold. |

A diagnostic is not a fix class; the fix keep rule does not apply. Keep any compiler change only when the active plan allows it, and run held-out or held-out v2 only through the gates in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates).

After the decision, update [dev-results.md](../progress/dev-results.md), [docs/progress/README.md](../progress/README.md), [progress-log.md](../progress/progress-log.md), [patch-plan.md](../progress/patch-plan.md), and, for a kept report, [bench/results/README.md](../../bench/results/README.md). Publish the full report JSON to the `bench-runs` release and keep only the summary JSON in git ([results/README.md](../../bench/results/README.md#full-reports-outside-git)).

## 5. Review and check

Run `node check.mjs` from the repository root; it runs every required repo check, including `git diff --check`. Inspect `git status --short`; confirm only the intended files changed, the change matches the request exactly (paths, names, formats, counts, report links), and no secret, token, API key, raw run directory, or `.full.json` is staged. For a large or risky change, run one independent audit after the edits, fix the gaps that matter, and rerun the checks; do not loop on audits.

### Ready to ship

- [ ] The request is checked item by item: paths, names, formats, counts, and links.
- [ ] The required checks pass (`node check.mjs`, or `node check.mjs <route>`), `git diff --check` is clean, `git status --short` shows only intended files, and CI passes on the PR (spec checks; full set on code paths).
- [ ] Records are updated (`docs/progress/README.md`, `dev-results.md` if a run happened, `patch-plan.md` if the plan changed, `language-target.md` if a set status changed, `progress-log.md`, kept report entries); the branch is fresh from `main`; the commit and PR into `main` follow [templates.md](templates.md); no secret or raw run is staged; and no other open PR branch changed.

## 6. Commit, push, and open a PR

Start from the latest `main` and carry only the files for this change:

```bash
git fetch origin main
git switch -c feat/<name> FETCH_HEAD
```

Use a fresh branch for each PR. Never reuse a merged or rejected branch for new work. Do not change another open PR branch. Keep a docs-only PR separate from a code PR. Branch names: `feat/<name>` for a fix, diagnostic, or feature; `docs/<name>` for docs only; `experiment/<name>` for a rejected experiment kept as a record.

Stage only the intended files. Keep raw files in `bench/runs/` out of git. Use the commit and PR templates in [templates.md](templates.md). A PR body states what changed and why, checks and results, the dev result and caveats (if a run was made), the decision and follow-up, and that unrelated PR branches were not changed. Push the branch and open the PR into `main`; check that the branch is clean and the PR base is `main`.

## 7. Close out

After merge:

- Update [docs/progress/README.md](../progress/README.md), [patch-plan.md](../progress/patch-plan.md), and [progress-log.md](../progress/progress-log.md) if the merge changed the state.
- When a plan is finished, replaced, or rejected, archive it with [docs/archive/plans/README.md](../archive/plans/README.md). Keep current plans in their active location.
- Keep rejected work out of the working line: the report pair and archived plan are the record, and rejected code may stay on a pushed `experiment/<name>` branch. Do not copy rejected code back.
- When a growth set is accepted, reordered, or dropped, update its status in [language-target.md](../progress/language-target.md).
- Run held-out v2 once per language only through the stage gates in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates) after the dev gate is met; the older held-out set stays as history.

## File checklists

Use the checklist for your change. Each ends with the checks and records required before a PR.

### Before any edit

- [ ] Pick one target, one growth set, or one docs change. Name the track: growth (a set from [language-target.md](../progress/language-target.md)) or performance (a fix, diagnostic, or score-driven change). Read [Current state](../progress/README.md) and the active [patch plan](../progress/patch-plan.md) before fix, diagnostic, or feature work.
- [ ] Know the current branch and working tree (`git branch --show-current`, `git status --short`).
- [ ] Confirm the current numbers from the files; do not copy them from memory.
- [ ] Put docs-only work on a fresh `docs/` branch from `main`, separate from code branches.

### A. Safe fix class (`state: fix`)

Track: performance.

- [ ] The patch is exact and deterministic (no author value, branch, or name choice); the scope is narrow, and other cases stay in the broad class as `no-fix`.
- [ ] Follow [step 3](#3-implement) for the spec row, generator run, repair fixture (`broken/`, `fixed/`, `error.json`; edits to `broken/` give `fixed/` exactly), [repairs/README.md](../../kriv/spec/repairs/README.md), and positive and negative tests in `kriv/compiler/tests/m4.rs`. No test count edits are needed.
- [ ] Run the checks in [When to run which check](#when-to-run-which-check), then the dev runs the keep rule needs. Apply the performance keep rule in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates) and record the row, analysis, caveats, and decision in [dev-results.md](../progress/dev-results.md).

### B. No-fix diagnostic (`state: no-fix`)

Track: performance.

- [ ] If the change touches frozen v0 (an existing v0 code or message, spec row, or test), check the active plan in [patch-plan.md](../progress/patch-plan.md) first and stop for a decision: no new v0 diagnostics go in unless the plan allows them.
- [ ] The message, place, `found`, `needed`, and state are exact.
- [ ] Follow [step 3](#3-implement): add the row and stored reason to [errors.md](../../kriv/spec/errors.md), run the generator, and add the diagnostic and recovery. The parser or checker skips the bad construct, not the rest of the file; cover nested blocks, wrapped lines, top-level use, and later statements. No repair fixture; no test count edits.
- [ ] Test the exact error set; no `E007`, `E101`, or later statement error may slip in.
- [ ] Run the checks in [When to run which check](#when-to-run-which-check), then the dev runs the keep rule needs. Compare the target cascade, clearing after one edit, new failures, and net result; apply the diagnostic gate in [Decision gates](#decision-gates) and record the row, analysis, caveats, and decision in [dev-results.md](../progress/dev-results.md). Do not run held-out or held-out v2 for a diagnostic alone.

### C. Docs-only change

- [ ] Every relative link resolves; check changed anchors.
- [ ] Link every new doc from [README.md](../../README.md), [AGENTS.md](../../AGENTS.md), or another doc; `verify.mjs` checks reachability.
- [ ] If you add or change a change route, check step, gate, or checklist, update [routes.mjs](routes.mjs), the route table in [AGENTS.md](../../AGENTS.md#1-route-your-change), and [When to run which check](#when-to-run-which-check).
- [ ] Do not copy current counts into docs; link to [kriv/spec/counts.md](../../kriv/spec/counts.md). Run `node kriv/spec/verify.mjs` and `git diff --check`.
- [ ] Update [docs/progress/README.md](../progress/README.md) and add a [progress-log.md](../progress/progress-log.md) entry. Keep the docs-only PR separate from code PRs.

### D. Benchmark or report change

- [ ] Follow [step 4](#4-run-and-judge-the-dev-set) for the build, fixed setting, verify check, report name, and comparison.
- [ ] Check the run manifest records the model, reasoning effort, concurrency, no-fix mode, and fix-round limit; keep raw data in `bench/runs/`.
- [ ] Add the report entry to its stage/phase folder under `bench/results/`: `<name>.md` and the small summary `<name>.json` in git, and the full `<name>.full.json` (gitignored) uploaded to the `bench-runs` GitHub release (automatically by `collect`/`run` when `GITHUB_TOKEN` or `GH_TOKEN` is set, or later with `node cli.ts publish-full`) so `fullReport.url` resolves (see [Benchmark naming](templates.md#benchmark-naming), [Folder layout](../../bench/results/README.md#folder-layout), and [Full reports outside git](../../bench/results/README.md#full-reports-outside-git)). Pull every number from the summary JSON; do not edit report files by hand. Note the reference version, first-draft variance, new failures, and recovered tasks.
- [ ] Update the records listed in [step 4](#4-run-and-judge-the-dev-set); run `git diff --check` and check that `bench/runs/` and any `.full.json` are not staged.

### E. Archive an old plan

Follow [docs/archive/plans/README.md](../archive/plans/README.md) for scope, copy/move rule, header, index row, links, and checks.

- [ ] Archive only a finished, replaced, or rejected plan; keep current plans active.
- [ ] Run `node kriv/spec/verify.mjs` and `git diff --check`.
- [ ] Add a [progress-log.md](../progress/progress-log.md) entry if the move changes current state or links.

### F. v1 language feature

Track: growth for a set from [language-target.md](../progress/language-target.md#target-features-in-order); performance for a single form proposed only to remove a named error class.

- [ ] Read the active plan in [patch-plan.md](../progress/patch-plan.md), the set's entry and order in [language-target.md](../progress/language-target.md#target-features-in-order), the locked [v1 scope and spec delta](../progress/v1-scope.md), and the locked [v1 experiments](../progress/v1-experiments.md). v0 stays frozen: do not edit v0 spec rows, reference, fixtures, v0 tests, task files, `bench/reference/kriv.md`, or kept v0 reports. The v1 file layout is in [v1-scope.md](../progress/v1-scope.md#v1-file-layout-locked).
- [ ] Add or change the feature only in v1 files: `kriv/spec/v1/`, `kriv/compiler/tools/gen_tables_v1.mjs`, the `kriv-v1` compiler target, and v1 test files. Run the v1 verifier and generator for v1 files; do not run the v0 spec-first steps in [Implement](#3-implement) for a v1 change.
- [ ] Add the v1 tests listed in the spec delta: exact error sets, runtime evaluation order, formatter output and idempotence, and v1 task validation. Add at least one example program that uses the set and passes its tests.
- [ ] Keep the v1 spec check step and route entry in [routes.mjs](routes.mjs), the route table in [AGENTS.md](../../AGENTS.md#1-route-your-change), and [When to run which check](#when-to-run-which-check) in sync when the scaffold or route changes.
- [ ] Write the set's pass and revert conditions before the dev run: its spec delta, tests, example program, reference token cost, and what counts as a clear regression. A growth set keeps when it passes the [growth gate](../progress/language-target.md#growth-gate) and the no-regression check in [Decision gates](#decision-gates). A single form proposed as a performance change must pass the keep rule in [patch-plan.md](../progress/patch-plan.md#stage-goal-and-gates).
- [ ] Run the route checks, then the set's dev runs at the fixed setting with the pre-registered report names. On a keep, refresh the baseline by the baseline refresh rule when the score changed and record the decision. On a reject, revert the next-version files for the set and record the decision; do not retry a rejected feature outside a new plan and a growth set.
- [ ] Record the run and decision in [dev-results.md](../progress/dev-results.md), [docs/progress/README.md](../progress/README.md), [progress-log.md](../progress/progress-log.md), and [patch-plan.md](../progress/patch-plan.md), and update the set's status in [language-target.md](../progress/language-target.md#target-features-in-order). Keep held-out v2 locked until the active plan's release gate passes.

## Counts and generated files

Source of truth: `kriv/spec/errors.md` (error classes, states, messages, reasons), `kriv/spec/stdlib.md` (stdlib signatures and rules), `kriv/spec/reference.md` with `kriv/spec/reference-tokens.json` (reference size, token gate, measured tokens), `kriv/spec/repairs/` and its README (fixtures), and `bench/tasks/` (dev, held-out, and held-out v2 task sets). Never edit the files generated by `node kriv/compiler/tools/gen_tables.mjs`: `kriv/compiler/src/catalog.rs`, `kriv/compiler/src/stdlib.rs`, `kriv/spec/no-fix.md`, and `kriv/spec/counts.md`. `gen_tables.mjs` and `verify.mjs` share one spec-source reader and ledger in [kriv/spec/spec_sources.mjs](../../kriv/spec/spec_sources.mjs); change parsing, repair-fixture rules, or ledger rules there once.

Current counts live in [kriv/spec/counts.md](../../kriv/spec/counts.md): spec counts and task-set sizes. Living docs link to it instead of repeating counts. After you add or change a class, fixture, signature, reference text, or task:

1. If `reference.md` changed, re-measure the tokens and update `kriv/spec/reference-tokens.json`.
2. Follow [step 3](#3-implement); the generator counts task directories and checks fixture rows in `kriv/spec/repairs/README.md`, and the compiler tests read the generated tables and `counts.md`, so no test count edits are needed.
3. Run `node kriv/spec/verify.mjs`; it reports repair-fixture problems from `spec_sources.mjs` and checks the counts ledger, the no-fix summary, living-doc ledger links, and every link, anchor, and reachable doc.

Change routes and check steps live in [routes.mjs](routes.mjs): each route has an id, a change label, and a list of required checks. `check.mjs` reads them to run steps; `verify.mjs` checks that ids, labels, and check ids are complete and unique. The route table in [AGENTS.md](../../AGENTS.md#1-route-your-change) and [When to run which check](#when-to-run-which-check) are hand-written; keep them in sync with `routes.mjs`.

Frozen records keep the numbers they recorded: the archived stage records (`docs/archive/m1-decisions.md` through `docs/archive/m5-decisions.md`, `docs/archive/m5-report.md`, `docs/archive/core-plan.md`, and `docs/archive/plan-visual.md`), `docs/archive/plans/`, the archived log and results (`docs/archive/progress-log-2026-12.md`, `docs/archive/dev-results-m5.md`, and `docs/archive/dev-results-m6.md`), past entries in `docs/progress/progress-log.md` and `docs/progress/dev-results.md`, and benchmark report files under `bench/results/`. Do not rewrite them to match new counts or facts; add a new dated entry or link to the counts ledger instead.

## When to run which check

Run one route's checks from the repository root with `node check.mjs <route>`, or every required check with `node check.mjs`. It stops at the first failure and installs benchmark dependencies in `bench/` when they are missing. Prerequisites: [context.md](../progress/context.md#commands); step commands, labels, and route check sets: [routes.mjs](routes.mjs).

| Route ids | Required check steps |
| --- | --- |
| `safe-fix`, `no-fix` | `whitespace`, `rust-tests`, `release-build`, `spec` |
| `v1-feature` | `whitespace`, `rust-tests`, `release-build`, `spec`, `spec-v1`, `validate-dev-kriv-v1` |
| `docs`, `archive` | `whitespace`, `spec` |
| `benchmark`, `harness` | all steps: `whitespace`, `rust-tests`, `release-build`, `spec`, `spec-v1`, `bench-tests`, `bench-typecheck`, and the nine task validations (`validate-dev-typescript`, `validate-dev-kriv`, `validate-dev-kriv-v1`, `validate-heldout-typescript`, `validate-heldout-kriv`, `validate-heldout-kriv-v1`, `validate-heldout-v2-typescript`, `validate-heldout-v2-kriv`, `validate-heldout-v2-kriv-v1`) |

Run the smallest focused test while editing. Run the route before the dev run or PR, and the full set before review. Record the exact check results in the progress log and PR.

## Agent development needs

- **Entry point:** [AGENTS.md](../../AGENTS.md) routes by change type and links owner docs and guide sections; terms: [glossary](../../GLOSSARY.md); code: [file map](../progress/context.md#file-map).
- **Drift feedback:** `verify.mjs` checks the generated counts ledger against spec sources, fixtures, and task sets; `bench/reference/kriv.md` against the spec and stdlib; living-doc ledger links and no copied spec counts; the repairs README table against the fixtures; every doc link, anchor, and reachable doc; and complete route and step data in [routes.mjs](routes.mjs). `gen_tables.mjs` and `verify.mjs` share `kriv/spec/spec_sources.mjs`; compiler tests read the generated tables and ledger. `kriv/spec/v1/verify.mjs` does the same for the v1 tree: token gate, keywords, v1 catalog, stdlib copy, generated v1 files, links, and `bench/reference/kriv-v1.md` sync.
- **Blocked handoff:** when a tool, key, or other prerequisite is missing, run the checks you can, record what could not run, and give the exact command ([step 4](#4-run-and-judge-the-dev-set)). Open gaps: a dev run needs hosted secrets (`KRIV_BENCH_API_KEY`, `KRIV_BENCH_BASE_URL`), so an agent cannot finish the keep or reject gate alone; `verify.mjs` cannot check that owner docs stay true; CI and `check.mjs` do not run hosted benchmarks, so runs stay manual.
