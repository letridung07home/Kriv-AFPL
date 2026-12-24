# Development templates

Copy and fill these templates. Keep the headings and fields stable so the progress files stay easy to scan. Use plain text report paths until you add the real link. The benchmark run command is in [workflow.md](workflow.md#4-run-and-judge-the-dev-set).

## Progress-log entry

Add a new entry at the top of [progress-log.md](../progress/progress-log.md), under the intro line:

```md
## YYYY-MM-DD — <short title>

- **Goal:** <one sentence>
- **Done:** <files, code, tests, docs, and reports added or changed>
- **Checks:** <commands and results>
- **Dev run at the fixed setting:** <one-try, final pass, first draft, mean rounds, target class result, new failures and recoveries; if blocked, say why and give the exact command> (omit if no run)
- **Decision:** <keep, reject, or docs-only; held-out v2 status; caveats>
- **Next:** <the next target or action>
```

## Fix experiment row

Add a row to the fix table in [dev-results.md](../progress/dev-results.md). Put the full report path in the last cell.

```md
| YYYY-MM-DD | <short commit> | <class and scope> | <one-try %> (<n>/<total>) | <final pass %> (<n>/<total>) | <mean rounds> | <top classes with cost> | <keep or reject> | <report path; new failures and recoveries> |
```

After the table, add a short analysis:

- Compare one-try, final pass, first draft, mean rounds, and fix success with the baseline.
- List every new failure and every recovered task.
- State the reference version difference and first-draft variance when they matter.
- State the keep or reject decision and the reason.
- If rejected, say that the code was reverted; if rejected code stays on a pushed `experiment/` branch, name the branch and commit.

## Diagnostic experiment row

Add a row to the diagnostic table in [dev-results.md](../progress/dev-results.md).

```md
| YYYY-MM-DD | <change and scope; say "no fix class"> | <one-try %> (<n>/<total>) | <final pass %> (<n>/<total>) | <first draft %> (<n>/<total>) | <mean rounds> | <fix success %> (<n>/<rounds>) | <top classes with cost> | <keep or reject> | <report path; cascade result, new failures, recoveries> |
```

After the table, add a short analysis:

- Compare the target cascade count and cost with the baseline.
- Say how often the new error appeared and whether it cleared after one edit.
- List new failures and recovered tasks.
- State the decision. A diagnostic is not a fix class; say whether held-out v2 was skipped.

## Non-fix experiment row

Add a row to the non-fix table in [dev-results.md](../progress/dev-results.md).

```md
| YYYY-MM-DD | <change and scope; say "no fix class"> | <one-try %> (<n>/<total>) | <final pass %> (<n>/<total>) | <first draft %> (<n>/<total>) | <mean rounds> | <top classes with cost> | <keep or reject> | <report path or "run pending"; class cost changes, new failures, recoveries> |
```

After the table, add a short analysis:

- Compare one-try, final pass, first draft, mean rounds, and class costs with the previous run.
- List every new failure and every recovered task.
- State whether held-out v2 was skipped or run once to confirm the gain.
- State the keep or reject decision and the reason. For a rejected non-fix change, name the code revert and the `experiment/` branch if pushed.

## Benchmark naming

Use a name that says what changed, and put the report in the folder for its stage and phase. Keep the report file name and the work directory name the same; do not rename a report when a stage closes. Put `dev`, `heldout`, or `heldout-v2` in the run ID.

- Report folder: the folder for the run's stage and phase under `bench/results/`; see [Folder layout](../../bench/results/README.md#folder-layout). For example, `bench/results/m5/baseline-kriv-hy4-flash-nothinking` for a stage without phases, or the planned folder `bench/results/v1/phase1/<name>` for a v1 phase once the harness v1 mode exists.
- Report file name: `<name>-hy4-flash-nothinking`, with a `.md`, a small summary `.json` tracked in git, and a `.full.json` published to the `bench-runs` GitHub release (not in git). Include the language or suite when the change name alone is not clear (for example `repeat1-kriv-hy4-flash-nothinking`); the locked M6 Phase 0 names are in [benchmark-protocol.md](../progress/benchmark-protocol.md#benchmark-setting).
- Work directory: `bench/runs/<report-name>` (raw runs stay ungrouped under `bench/runs/`).
- Run IDs: `<language>-dev-<name>`, `<language>-heldout-<name>`, or `<language>-heldout-v2-<name>`, where `<language>` is `kriv` or `typescript` (for example `kriv-dev-repeat1-hy4-flash-nothinking`).

Run held-out v2 once per language after the dev gates pass; the older held-out set stays as history.

## Patch-plan entry

Use this shape when a target starts or changes in [patch-plan.md](../progress/patch-plan.md):

```md
## <N>. `<class or topic>`: <short scope> (<status>)

Status: planned / in progress / kept / rejected.

- **Problem:** <what the code does and what error it gets>
- **Proposed class or error:** `<code>` (<provisional if needed>), state `fix` or `no-fix`, message.
- **Patch or recovery:** <exact edit or recovery boundary>
- **Scope limits:** <cases in scope and cases that stay out>
- **Fixture:** <fixture path, for a fix only>
- **Tests:** <positive, negative, and recovery cases>
- **Dev run:** <metrics, result, caveats>
- **Decision:** <keep, reject, or pending>
```

## Archived plan header

Add this header at the top of an archived plan in [docs/archive/plans/](../archive/plans/README.md):

```md
# <Plan name (archived)>

- **Status:** archived
- **Archived:** YYYY-MM-DD
- **Outcome:** <done / replaced / rejected>
- **Replaced by:** <link to current plan, or "None">
- **Original location:** `<path>`

<Original plan text follows. Keep dates, decisions, and links in the history.>
```

## Commit message

```text
<Imperative title: what changed>

<Why it changed and what result it gives.>

🤖 Generated with Freebuff
Co-Authored-By: Freebuff <noreply@freebuff.com>
```

## PR description

```md
## Summary

<What changed and why.>

- <Main code, spec, test, and doc changes>
- <Count or file changes, if any>

## Checks

- `node kriv/spec/verify.mjs`: <result>
- `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`: <result>
- Release build and `git diff --check`: <result>

## Dev run (only if a run was made)

- <One-try, final pass, first draft, mean rounds, fix success>
- <Target class result, new failures, recovered tasks>
- <Caveats and decision>
- Full results: <path in docs/progress/dev-results.md>

## Notes

- <Follow-up, held-out v2 status, or related PRs left unchanged>
```

## Close-out text

```text
Merged into main. Updated docs/progress/README.md, dev-results.md, patch-plan.md, and progress-log.md. Next target: <next target or action>. Held-out v2: <not run / run once per language with result>.
```
