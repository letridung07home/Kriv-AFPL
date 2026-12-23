# Progress log

Newest entry first. One short entry per work block: goal, done, checks, decision, next. Update [README.md](README.md) and [dev-results.md](dev-results.md) when the current state or dev numbers change.

## 2026-12-23 — Archive the E319 plan as rejected

- **Goal:** reassess the E319 `Json`/`null` plan (`KRV-E345`) before any code, then archive it if it is not worth doing.
- **Done:** checked every `KRV-E319` error in the Kriv dev and held-out reports; archived the plan with the reassessment evidence in [2026-12-23-e319-json-null.md](../archive/plans/2026-12-23-e319-json-null.md); added it to the [archive index](../archive/plans/README.md); replaced [patch-plan.md](patch-plan.md) with a no-active-plan status and next work; updated [docs/progress/README.md](README.md). No code, fixture, catalog, or count changes.
- **Checks:** `node kriv/spec/verify.mjs` passed 22/22; `git diff --check` clean.
- **Decision:** reject `KRV-E345`; no held-out run. The narrow scope (`Json` compared with literal `null`) has zero dev hits: the dev E319 rounds are `Int` vs `Null` and `String | Null` vs `String`, which stay no-fix. The only held-out hit is `http-list-items` round 2, one round in a task that still passes in 4 rounds. No safe narrow fix remains in the top dev classes; next work is non-fix (reference, examples, or error detail) or a repeat dev run for variance.
- **Next:** pick a non-fix direction or a repeat dev run; add a new plan in [patch-plan.md](patch-plan.md) before any fix or diagnostic.

## 2026-12-23 — Parallelize Kriv task validation

- **Goal:** cut Kriv validation time in `node check.mjs` without weakening checks, after measuring the baseline locally.
- **Done:** `bench/harness/validate.ts` now runs Kriv task validation through the existing bounded worker pool (up to 4 workers, 2 on this 2-CPU VM). Each task still uses the same `validateTask` path with the starter, first reference, and second reference compile and test checks. No workflow change was needed.
- **Checks:** `node cli.ts validate --suite dev --lang kriv` passed 25/25 in 16.5s, down from 24.5s; held-out passed 25/25 in 11.5s, down from 16.8s. A copy test with a broken Kriv reference matched single-task and concurrent results and reported `KRV-E302`. Full `node check.mjs` passed all 10 steps in 52.2s (warm build, `npm ci` skipped), with Kriv dev at 12.9s and held-out at 9.1s. PR #21 CI passed in 1m19s and Spec checks passed.
- **Review:** verified each task uses its own temporary workspace and the compiler uses PID-scoped build folders; single-task and concurrent Kriv results matched for good, broken, and normal tasks. Removed redundant worker-count clamps; full `node check.mjs` passed all 10 steps again.
- **Decision:** keep bounded concurrency on both language validation paths; checks stay identical because each Kriv task calls the same `validateTask` function.
- **Next:** unchanged: reassess E319 (`KRV-E345`) or inspect the remaining top classes; run the 25 dev tasks after each fix.

## 2026-12-23 — Cut task-validation time without fewer checks

- **Goal:** cut CI time without weakening checks, starting with the slow TypeScript task validation.
- **Done:** `bench/harness/checker.ts` now batches the strict `tsc` check for all prepared TypeScript workspaces and falls back to the existing isolated 25s check for every workspace if the batch reports any problem. `bench/harness/validate.ts` shares one state and result path between single-task and batched validation so checks, reason text, and output cannot drift; it keeps all three compile passes (starter, first reference, second reference) and all three test runs, and runs test checks with up to 4 workers. Kriv validation and output are unchanged. CI still runs `node check.mjs`, so no workflow edit was needed.
- **Checks:** `npm test` passed 21/21; `npm run typecheck` passed; all four validation suites passed 25/25; single-task and batched results matched for a good task, a broken reference, a broken starter, and a non-deterministic reference; clean `node check.mjs` passed all 11 checks in 160.5s (2m40s), down from 238.6s (3m59s) before. TypeScript validation: dev 17.9s vs 82.6s, held-out 15.5s vs 78.3s (later full run 20.3s and 16.3s). After the review refactor, `node check.mjs` passed all 10 steps (npm ci skipped because dependencies were present) in 91.5s, with TypeScript dev 15.8s and held-out 12.2s. GitHub CI was not re-run for the uncommitted review edits.
- **Decision:** keep batched TypeScript compile with isolated fallback and bounded test concurrency; leave `.github/workflows/ci.yml` unchanged because it already gets the faster path through `node check.mjs`.
- **Next:** unchanged: reassess E319 (`KRV-E345`) or inspect the remaining top classes; run the 25 dev tasks after each fix.

## 2026-12-22 — Fix CI checkout for pull requests

- **Goal:** make the new CI workflows run on PR #19. Both failed at the checkout step because `actions/checkout@v4` could not fetch the PR merge ref.
- **Done:** updated `.github/workflows/spec.yml` and `.github/workflows/ci.yml` to `actions/checkout@v7` and `actions/setup-node@v7`; checkout now uses the PR head repository and `ref: ${{ github.head_ref || github.ref }}`, so PR runs check out the PR branch and push runs check out `main`.
- **Checks:** `node kriv/spec/verify.mjs` passed 22/22; `git diff --check` clean. On PR #19, Spec checks and CI ("Full local check set") passed for commit `2a1fa14`.
- **Decision:** keep the branch checkout for PR runs; the workflows test the pushed branch directly.
- **Next:** unchanged: reassess E319 (`KRV-E345`) or inspect the remaining top classes; run the 25 dev tasks after each fix.

## 2026-12-22 — Add one local check command

- **Goal:** give AI agents one local command that runs every required repo check, so they do not pick commands from checklist rows. This closes the open gap in the previous entry.
- **Done:** added root `check.mjs`; it checks Node.js 24+ and the required tools (`git`, `cargo`, `rustc`, `npm`, and `cc` or `KRIV_CC`), then runs in order and stops at the first failure: `git diff HEAD --check`, Rust workspace tests, release compiler build, `node kriv/spec/verify.mjs`, `npm ci` in `bench/` when dependencies are missing, harness tests, harness typecheck, and Kriv and TypeScript task validation for the dev and held-out sets. `.github/workflows/ci.yml` now runs `node check.mjs` instead of repeating its steps (and triggers on `check.mjs` changes). Updated AGENTS.md, README, workflow, checklists, development README agent needs, context commands and file map, and progress README.
- **Checks:** `node --check check.mjs` passed. `node check.mjs` stopped at the tool check here and named the missing tools (`cargo`, `rustc`). With temporary fake `cargo` and `rustc` wrappers and `bench/node_modules` installed, `node check.mjs` passed steps 1-7 (whitespace, Rust commands with the wrappers, spec checks 22/22, harness tests 20 pass and 1 skipped, typecheck, TypeScript dev validation 25/25) and stopped at step 8 with `KRIV-BIN` because no real compiler binary exists. `node kriv/spec/verify.mjs` passed 22/22; `git diff --check` clean. `cargo` is not installed here, so the real Rust tests, release build, and Kriv task validation were not run; CI runs `node check.mjs` on code changes.
- **Decision:** keep `node check.mjs` as the single full local check command and the CI owner for code paths; use the checklist rows for a focused loop while editing.
- **Next:** unchanged: reassess E319 (`KRV-E345`) or inspect the remaining top classes; run the 25 dev tasks after each fix.

## 2026-12-22 — Add agent guide, CI, and stronger doc checks

- **Goal:** improve how AI agents work in the repo: one root entry point, automatic checks, and earlier feedback on stale docs.
- **Done:** added [AGENTS.md](../../AGENTS.md) as a short router (reading order by change type, guardrails, links to owners); added [.github/workflows/spec.yml](../../.github/workflows/spec.yml) (spec, count, link, and anchor checks on every push and PR) and [.github/workflows/ci.yml](../../.github/workflows/ci.yml) (Rust tests and release build, `kriv spec` check, harness tests and typecheck, Kriv and TypeScript task validation on changes to `kriv/`, `bench/`, and workflows); extended `kriv/spec/verify.mjs` to check link anchors (with underscore and duplicate-heading slugs), link `AGENTS.md`, and check summary counts in README, kriv/spec/README, and context; recorded agent needs and open gaps in the [development guide](../development/README.md#agent-development-needs); updated the root README, development guide, workflow, checklists, progress-log template wording, context file map, spec README, and progress README; changed the stale verify check count in `docs/m1-decisions.md` to "passes every check".
- **Checks:** `node kriv/spec/verify.mjs` passed 22/22; `cd bench && npm test` passed 20 with 1 skipped (no built kriv binary); `git diff --check` clean. `cargo` is not installed here, so the Rust tests, release build, and task validation were not run; CI runs them.
- **Decision:** keep AGENTS.md as the entry router and the owner docs as the single source of rules and commands; keep count and anchor checks in `verify.mjs` so drift fails early.
- **Next:** unchanged: reassess E319 (`KRV-E345`) or inspect the remaining top classes; run the 25 dev tasks after each fix. Open agent gaps: dev-set runs need hosted model secrets, and no single local command runs every check.

## 2026-12-22 — Add an archive folder for old plans

- **Goal:** add a clear folder and index for finished, replaced, or rejected plans so current plans stay focused.
- **Done:** added `docs/archive/plans/README.md` as the single owner of archive scope, naming, copy/move rules, steps, and the index; archived the finished while diagnostic plan and the rejected E007 plan as the first two entries; moved those details out of the active [patch-plan.md](patch-plan.md); linked the archive from the root README, progress README, project context, visual stage plan, and the development guide; `verify.mjs` now scans archived plans automatically.
- **Checks:** `node kriv/spec/verify.mjs` passed 21/21; changed anchors resolve; `git diff --check` clean.
- **Decision:** current plans stay in `docs/core-plan.md`, `docs/plan-visual.md`, and `docs/progress/patch-plan.md`; archive a plan only when it is finished, replaced, or rejected.
- **Next:** use the archive folder when the active patch plan is replaced or a stage plan closes.

## 2026-12-22 — Add structured development guide

- **Goal:** make the day-to-day workflow straightforward with one structured guide, checklists, and templates.
- **Done:** added `docs/development/` with [README.md](../development/README.md), [workflow.md](../development/workflow.md), [checklists.md](../development/checklists.md), and [templates.md](../development/templates.md); linked it from the root README, progress README, project context, visual stage plan, and the `verify.mjs` link check list. The guide covers target selection, scope, implementation order, the M5 dev setting, fix and diagnostic decision gates, review, branch and PR steps, and close-out.
- **Checks:** `node kriv/spec/verify.mjs` passed 21/21; `git diff --check` clean.
- **Decision:** keep stable how-to guides in `docs/development/`, current state and results in `docs/progress/`, and stage history in the M1-M5 docs.
- **Next:** use the development guide for the next E319 reassessment or other fix work.

## 2026-12-22 — Add the while no-fix diagnostic (KRV-E344)

- **Goal:** add a clear no-fix error for `while` that says Kriv uses `for`, recover at the loop so it does not cascade into `KRV-E007`, run the spec checks, workspace tests, and 25 dev tasks at the M5 setting, and record the results.
- **Done:** added `KRV-E344` (`Kriv uses for loops, not while`, found `while`, needed `for`, state `no-fix`) to `errors.md` and regenerated `catalog.rs` and `no-fix.md`; added parser recovery that scans wrapped header lines and skips the balanced body block so later statements parse normally; added an m4 test for nested loops, parenthesized and wrapped conditions, top-level `while`, and later functions; updated counts to 88 codes (73 compile: 17 `fix`, 56 `no-fix`; 9 runtime; 6 test) and 19 fixtures; added the dev report to [dev-results.md](dev-results.md).
- **Checks:** `node kriv/spec/verify.mjs` passed 21/21; `cargo test --workspace --manifest-path kriv/Cargo.toml --offline` passed (14 m2, 13 m3, 14 m4); release build passed; `git diff --check` clean.
- **Dev run at the M5 setting:** one-try 60.0% (15/25), final pass 96.0% (24/25), first draft 32.0% (8/25), mean fix rounds 1.36, fix success 55.9% (19/34); top classes E007 4.7, E324 4.4, E344 4.1, E303 3.1, T001 3.0, E319 2.7. No `while is not declared` (baseline 33 errors); E344 cleared after one edit in all 9 tasks that hit it; E007 cost 5.5 to 4.7 and E101 cost 4.1 to 1.6. `http-create-order` and `json-patch-apply` recovered; `eval-expr` is a new failure.
- **Decision:** keep the diagnostic; no held-out run (no fix class, net final pass +1 task, one new failure noted).
- **Audit follow-up:** fixed unparenthesized multi-line `while` conditions (`and` at line end or start) so they also skip the header and body without E007/E303; extended the m4 test to five loops (nested, parenthesized, two wrapped forms, top-level) and an exact error count. No dev check had a wrapped-header cascade, so the dev results stand.
- **Next:** reassess E319 (planned `KRV-E345`) or inspect the remaining top classes; run the 25 dev tasks after each fix.

## 2026-12-22 — Revert the E007 narrow fix

- **Goal:** remove `KRV-E343` from the working line on a fresh branch from `main`, and keep the pushed experiment branch as the record.
- **Done:** created `revert/e007-narrow-fix` from `main` (`11aee90`); confirmed `main` never merged `e3138c1`, so this branch has no E343 code, fixtures, catalog entry, or extra counts; updated the progress docs to mark the experiment rejected and point to `experiment/e007-narrow-fix` for the record.
- **Checks:** `node kriv/spec/verify.mjs` passed 21/21; `cargo test --workspace` passed (14 m2, 13 m3, 13 m4); `git diff --check` clean.
- **Decision:** E343 is not kept; no held-out run. The pushed `experiment/e007-narrow-fix` branch (`e3138c1`) holds the code, fixtures, and report.
- **Next:** reassess E319 (dev cost 0.5, held-out 1.0) before work; inspect the remaining top E007 cases or other top classes.

## 2026-12-22 — Audit pass on the progress folder

- **Goal:** check the new progress files against the M5 reports, raw logs, and spec checks.
- **Done:** corrected E007 evidence from the raw logs (10 failing dev checks in 5 tasks; `next-birthday` is `found if`), noted that the one-error E007 fixture depends on parser recovery, added the full count-update checklist, fixed cause labels and the `gen_tables.mjs` wording, and removed repeated rules.
- **Checks:** `node kriv/spec/verify.mjs` passed 21/21 checks, and `git diff --check` was clean.
- **Next:** implement the E007 narrow fix first, then E319, per [patch-plan.md](patch-plan.md).

## 2026-12-22 — Add the progress folder

- **Goal:** create one place for project context, dev numbers, and the next fix plan.
- **Done:** added `docs/progress/` with [README.md](README.md), [context.md](context.md), [dev-results.md](dev-results.md), [patch-plan.md](patch-plan.md), and this log; linked the folder from the root [README.md](../../README.md).
- **Checks:** `node kriv/spec/verify.mjs` passed 21/21 checks, and all relative links resolved.
- **Decision:** keep current state, stable context, dev results, and the patch plan in separate files; raw reports stay in `bench/results/`.
- **Next:** implement the E007 narrow fix first, then E319, per [patch-plan.md](patch-plan.md).

## 2026-12-22 — E007 and E319 feasibility review

- **Goal:** review the top no-fix compile classes from the M5 report and find safe deterministic patches.
- **Done:** reviewed all 9 target classes against the compiler rules and the dev and held-out error logs.
- **Decision:** two narrow safe patches only: E007 statement-position match arm statement (`fail`/`return`) wrapped in `{ ... }`, and E319 `Json` compared with literal `null` changed to `Json.Null`. The other 7 classes stay no-fix.
- **Next:** fixture plan and catalog changes in [patch-plan.md](patch-plan.md).

## 2026-12-22 — M5 close-out

- **Goal:** publish the final M5 short report and mark M5 complete.
- **Done:** added [m5-report.md](../m5-report.md); updated M5 status in docs and README; PR #14 merged into `main` at `d2f6fa0`.
- **Checks:** `node kriv/spec/verify.mjs` passed 21/21; `git diff --check` was clean before the merge.
- **Decision:** next step is **more fixes**, focused on the top no-fix compile classes; the success measure is in [m5-report.md](../m5-report.md).
- **Next:** feasibility pass on the top classes; baseline dev numbers are in [dev-results.md](dev-results.md).
