# Progress log

Newest entry first. One short entry per work block: goal, done, checks, decision, next. Update [README.md](README.md) and [dev-results.md](dev-results.md) when the current state or dev numbers change.

## 2026-12-23 — Plan M6: measure first, then cut translation errors

- **Goal:** write the next-stage M6 plan as the active plan before any compiler work.
- **Done:** replaced [patch-plan.md](patch-plan.md) with the active M6 plan: Phase 0 repeats the baseline and builds a harder held-out set; Phase 1 tests targeted `no-fix` diagnostics and parser recovery for TypeScript forms (`=>` and `as`, then statement `match` arms); Phase 2 is conditional reference guidance; Phase 3 confirms and decides between keeping v0 and planning v1. Updated [README.md](README.md) current state, file table, and next steps; updated the root [README.md](../../README.md) progress link. No compiler, spec, fixture, harness, task, benchmark, or report change; no dev run.
- **Checks:** `node kriv/spec/verify.mjs` passed 28/28; `node check.mjs docs` passed its 2 steps; `node check.mjs` passed all 10 steps; `git diff --check` clean.
- **Decision:** docs-only. M6 is active; Phase 0 has not started. Keep v0 frozen and do not add new safe-fix classes; E007/E319 narrow fixes and error detail stay rejected.
- **Next:** start Phase 0: lock the repeat-baseline protocol and held-out v2 scope, then scope the arrow/`as` diagnostic experiment in [patch-plan.md](patch-plan.md).

## 2026-12-23 — Review the route and fixture-ownership changes

- **Goal:** review the route-module and repair-fixture-ownership changes with fresh eyes and simplify code without changing behavior.
- **Done:** [spec_sources.mjs](../../kriv/spec/spec_sources.mjs) drops a redundant untouched-file loop (the full patched-file comparison already catches any unchanged file that differs), stores parsed fixtures in a `byName` map instead of an array searched per README row, uses one `errorText` helper for caught errors, and moves the fixture directory list into `repairs.dirs`; `loadSpecSources` no longer has a separate top-level fixture list. [verify.mjs](../../kriv/spec/verify.mjs) reads the fixture 05 example from the map and the numbering note from `repairs.dirs`; [gen_tables.mjs](../../kriv/compiler/tools/gen_tables.mjs) reads the fixture count from `repairs.dirs` and writes the same output. [routes.mjs](../development/routes.mjs), [check.mjs](../../check.mjs), and [m4.rs](../../kriv/compiler/tests/m4.rs) needed no change after review. Probe: a changed untouched file in fixture 19 failed the fixture check (`patched extra.txt differs from fixed/extra.txt`); removed it and verify passed again.
- **Checks:** `node kriv/spec/verify.mjs` passed 28/28; `node kriv/compiler/tools/gen_tables.mjs` wrote no changes (88 codes, 54 signatures, 17 fix, 56 no-fix, 19 fixtures); `node check.mjs` passed all 10 steps (40 Rust tests, release build, verify 28/28, 21 harness tests, typecheck, four validations 25/25); `git diff --check` clean.
- **Decision:** keep; review and simplification only, same behavior. No fixture, compiler behavior, report, or plan change; no dev run.
- **Next:** unchanged: no active plan; pick a non-fix direction or a repeat dev run, and add a plan in [patch-plan.md](patch-plan.md) first.

## 2026-12-23 — Spec-source module owns repair fixtures

- **Goal:** give the shared spec-source module ownership of the repair-fixture rules so `verify.mjs` only reports problems, and remove the last separate fixture scrape from the compiler tests.
- **Done:** [spec_sources.mjs](../../kriv/spec/spec_sources.mjs) now validates the repair fixtures inside `loadSpecSources` through a new `loadRepairs` step: it checks 01..N numbering, `broken/` and `fixed/` directories and file sets, required `error.json` keys, state `fix`, catalog code and state, message against the catalog template, non-empty `fix` edits, `found` at `line:column`, edits that give `fixed/`, `needed` present, untouched files equal, fix-class coverage both ways, and the `repairs/README.md` table rows both ways. It returns parsed fixture entries, output notes, counts, and problem groups. [verify.mjs](../../kriv/spec/verify.mjs) drops its duplicate fixture parsing, `listFilesRel`, template matcher, edit applier, README table parser, and direct `error.json` reads; its four repair checks report the shared problem groups, and the fixture 05 example check reads the shared parsed entry. [m4.rs](../../kriv/compiler/tests/m4.rs) removes `every_fix_class_has_a_repair_fixture` and `catalog_fix_codes` (the string scrape of `error.json` text) plus the unused `BTreeSet` import; [m2.rs](../../kriv/compiler/tests/m2.rs) stays as the end-to-end compiler and fixer test of every fixture. `gen_tables.mjs` still runs with a bad fixture (it uses the fixture count and ignores check problems). Updated the spec README, [repairs/README.md](../../kriv/spec/repairs/README.md), the development README, [checklists.md](../development/checklists.md#counts-and-generated-files), and the file map in [context.md](context.md#file-map). Mutation probes: a wrong README code failed the README check (`KRV-E999 != KRV-E006`), a `no-fix` fixture state failed the fixture check (`must have state fix`) while `gen_tables.mjs` still exited 0, and moving fixture 01 failed numbering, coverage (`KRV-E006`), README, and the counts ledger; all restored and verify passed again.
- **Checks:** `node kriv/spec/verify.mjs` passed 28/28; focused `cargo test --test m4` passed 13 tests; `node kriv/compiler/tools/gen_tables.mjs` left the generated files unchanged; `node check.mjs` passed all 10 steps (40 Rust tests, release build, verify 28/28, 21 harness tests, typecheck, four task validations 25/25); `git diff --check` clean.
- **Decision:** keep. The shared rule set now lives in one module; the rule itself did not change, no fixture, compiler behavior, report, or plan changed, and no dev run.
- **Next:** unchanged: no active plan; pick a non-fix direction or a repeat dev run, and add a plan in [patch-plan.md](patch-plan.md) first.

## 2026-12-23 — Simplify the change-route module

- **Goal:** review the route-module change with fresh eyes and remove code that is not needed while keeping the same behavior.
- **Done:** [routes.mjs](../development/routes.mjs) now derives the check-matrix command text from each step's `cmd`, `args`, and `cwd` instead of storing a duplicate `summary` string on all ten steps; the generated blocks are unchanged (`routes.mjs --write` reports unchanged). Dropped the `summary` assertion in [verify.mjs](../../kriv/spec/verify.mjs), the `node:url` import (main-module check uses `import.meta.filename`), and the always-`updated` generator log line (it now says `updated` or `unchanged`). [check.mjs](../../check.mjs) uses a Set for the selected step ids, checks missing tools in the old order with the same messages, and drops the extra route variable and one-use helper.
- **Checks:** `node kriv/spec/verify.mjs` passed 28/28; `node check.mjs docs` passed its 2 steps; `node check.mjs nope` and `node docs/development/routes.mjs` exited 2; `node check.mjs` passed all 10 steps (41 Rust tests, release build, verify 28/28, 21 harness tests, typecheck, four task validations 25/25); `git diff --check` clean.
- **Decision:** keep; simplification only, no behavior change. No error class, fixture, compiler behavior, report, or plan change; no dev run.
- **Next:** unchanged: no active plan; pick a non-fix direction or a repeat dev run, and add a plan in [patch-plan.md](patch-plan.md) first.

## 2026-12-23 — One change-route module for checks and docs

- **Goal:** make one change-route module own each change type's owner docs, guide links, checklist section, and required checks, so `check.mjs`, `verify.mjs`, `AGENTS.md`, and the checklist matrix stop keeping separate copies.
- **Done:** added [routes.mjs](../development/routes.mjs), a Node-only module (no npm dependencies) that defines ten ordered check steps (command, args, cwd; the matrix command text comes from them) and six routes (`safe-fix`, `no-fix`, `docs`, `benchmark`, `harness`, `archive`) with their owner docs, guide links, checklist section anchors, and check sets; it also renders the generated blocks and writes them with `node docs/development/routes.mjs --write`. [check.mjs](../../check.mjs) now accepts an optional route (`node check.mjs <route>`) and runs only that route's steps in module order, checking only the tools those steps need; `node check.mjs` still runs the full set (11 steps with the conditional `npm ci`); the `benchmark` and `harness` routes map to the full step set to match `ci.yml`, so report-only changes now run the full local set instead of the old lighter "Kept dev report" row, while `docs` and `archive` run whitespace plus spec checks and `safe-fix` and `no-fix` run whitespace, Rust tests, release build, and spec checks. [verify.mjs](../../kriv/spec/verify.mjs) imports the module and checks route and step data, that the AGENTS.md route table and checklist matrix equal the rendered blocks, and that checklist sections match routes both ways (28 checks, up from 27). Deleted the copied step list from [context.md](context.md#commands), the copied route table from [AGENTS.md](../../AGENTS.md), and the copied check matrix from [checklists.md](../development/checklists.md#when-to-run-which-check); updated [README.md](../../README.md), the development README, [GLOSSARY.md](../../GLOSSARY.md), [workflow.md](../development/workflow.md), [docs/progress/README.md](README.md), and the [ci.yml](../../.github/workflows/ci.yml) path list for `routes.mjs`. Mutation probe: changing one matrix row label made verify fail with the `routes.mjs --write` hint; reran the generator and verify passed.
- **Checks:** `node check.mjs docs` ran the 2-step docs route and passed; `node check.mjs bogus` exited 2 with the route list; `node kriv/spec/verify.mjs` passed 28/28; `node check.mjs` passed all 11 steps (41 Rust tests, release build, verify 28/28, 21 harness tests, typecheck, four task validations 25/25); `git diff --check` clean.
- **Decision:** keep; agent-workflow and doc-check change only. No error class, fixture, compiler behavior, report, or plan change; no dev run.
- **Next:** unchanged: no active plan; pick a non-fix direction or a repeat dev run, and add a plan in [patch-plan.md](patch-plan.md) first.

## 2026-12-23 — One spec-source module for generator, checks, and tests

- **Goal:** give the spec sources one parser and one counts-ledger calculation shared by `gen_tables.mjs`, `verify.mjs`, and the compiler tests, and remove spec-source parsing from the Rust tests.
- **Done:** added [spec_sources.mjs](../../kriv/spec/spec_sources.mjs), a dependency-free module that loads `errors.md`, `stdlib.md`, `reference.md`, the repair fixtures, and the task sets once, builds catalog rows with the rendered template, reports malformed catalog and stdlib rows, and computes the counts ledger (with `reference-tokens.json` validation and the CI token gate). [gen_tables.mjs](../../kriv/compiler/tools/gen_tables.mjs) now writes `catalog.rs`, `stdlib.rs`, `no-fix.md`, and `counts.md` from that module and stops on catalog or stdlib problems; the generated files stayed byte-identical. [verify.mjs](../../kriv/spec/verify.mjs) imports the module (including the shared `readText` and `splitTableRow` helpers), drops its duplicate parsers, `fixtureDirs()`, `taskCount()`, and `ledgerRows()`, and reports malformed catalog and stdlib rows, bad token measurements, and missing fixture or task directories as check failures. [m2.rs](../../kriv/compiler/tests/m2.rs) and [m4.rs](../../kriv/compiler/tests/m4.rs) read `kriv::catalog::CATALOG` and `kriv::stdlib::STDLIB` instead of parsing `errors.md` and `stdlib.md`; m4 builds the expected no-fix doc rows from `CATALOG` instead of parsing the `no-fix.md` table, and m2 still checks the stdlib and error-code totals against [counts.md](../../kriv/spec/counts.md). Updated the spec README, the file map in [context.md](context.md#file-map), [checklists.md](../development/checklists.md#counts-and-generated-files), and the development README. Mutation probe: one added `no-fix` row in `errors.md` plus `gen_tables.mjs` and a release build made `gen_tables`, `verify.mjs` (89 codes, 57 no-fix), and both Rust test files agree with no other edits; restored, generated files match the baseline bytes, and `verify.mjs` passes 27/27.
- **Checks:** focused `cargo test --test m2 --test m4` passed 28 tests; `node kriv/spec/verify.mjs` passed 27/27 (output identical to the pre-refactor run except 4 new doc links); `node check.mjs` passed all 10 steps (41 Rust tests, release build, verify 27/27, harness tests 21/21, typecheck, four task validations 25/25); `git diff --check` clean.
- **Decision:** keep; generator, check, test, and doc change only. No error class, fixture, compiler behavior, report, or plan change; no dev run.
- **Next:** unchanged: no active plan; pick a non-fix direction or a repeat dev run, and add a plan in [patch-plan.md](patch-plan.md) first.

## 2026-12-23 — Compiler tests read spec totals from the ledger

- **Goal:** remove the copied spec counts from the compiler tests so a spec or fixture change does not need a second edit in the Rust tests.
- **Done:** [m2.rs](../../kriv/compiler/tests/m2.rs) now reads the repair fixture, stdlib, and error-code totals from the generated [counts.md](../../kriv/spec/counts.md) through a small `ledger_count` helper instead of the literals 19, 54, and 88. [m4.rs](../../kriv/compiler/tests/m4.rs) removes the fix-class and fixture-count assertions (the set check between fixture codes and fix classes stays) and derives the no-fix row count and summary line from [errors.md](../../kriv/spec/errors.md) instead of 56 and "17 of 73". [checklists.md](../development/checklists.md#counts-and-generated-files) step 3 now says to run `cargo test` because the tests need no count edits. A temporary ledger change to 18 makes the m2 fixture test fail (left 19, right 18), and a temporary `no-fix` to `fix` catalog change makes the m4 no-fix test fail (left 56, right 55); both edits were restored.
- **Checks:** `node kriv/spec/verify.mjs` passed 27/27; focused `cargo test --test m2 --test m4` passed 28 tests; `node check.mjs` passed all 11 steps (41 Rust tests, release build, verify 27/27, harness tests 21/21, typecheck, four task validations 25/25); `git diff --check` clean.
- **Decision:** keep; test and checklist change only. No error class, fixture, compiler behavior, report, or plan change; no dev run.
- **Next:** unchanged: no active plan; pick a non-fix direction or a repeat dev run, and add a plan in [patch-plan.md](patch-plan.md) first.

## 2026-12-23 — One generated counts ledger

- **Goal:** end manual count sweeps by making one generated ledger own current spec and task-set counts, linking it from living docs, and rejecting copied spec counts, while frozen records keep their numbers.
- **Done:** extended `kriv/compiler/tools/gen_tables.mjs` to generate [kriv/spec/counts.md](../../kriv/spec/counts.md) (14 rows) from `errors.md`, `stdlib.md`, `reference.md`, the repair fixtures, `bench/tasks/`, and the new [reference-tokens.json](../../kriv/spec/reference-tokens.json) (the measured `cl100k_base` and `o200k_base` counts moved there from `verify.mjs`). [verify.mjs](../../kriv/spec/verify.mjs) now checks the ledger against the live sources; checks the repairs README table row by row against fixture directories and `error.json` codes; checks that 10 living docs link to the ledger; checks the spec README token budget; rejects copied spec counts in living docs with three patterns (a `88 codes, 19 repair fixtures, 54 signatures` probe in an isolated copy fails); drops the hard-coded fixture count; and reports a missing ledger or bad `reference-tokens.json` as a normal check failure. Living docs link counts instead of copying them: task counts are removed from the context, glossary, bench README, workflow, and checklists, and table templates use `<n>/<total>`. [plan-visual.md](../plan-visual.md) and [core-plan.md](../core-plan.md) mark stage outputs as records last updated at M5 close; the checklists section states the frozen-record rule and drops the 12-file count update list.
- **Checks:** `node kriv/spec/verify.mjs` passed 27/27 (14 ledger rows; 19 fixture README rows; 10 living docs linked; 20 living docs with no copied spec counts; all links, anchors, reachability, routes, and `kriv spec` checks); `node check.mjs` passed all 10 steps (41 Rust tests, release build, verify 27/27, 21 harness tests, typecheck, four task validations 25/25); `git diff --check` clean.
- **Decision:** keep; docs, generator, and check change only. No error class, fixture, compiler behavior, report, or plan change; no dev run.
- **Next:** unchanged: no active plan; pick a non-fix direction or a repeat dev run, and add a plan in [patch-plan.md](patch-plan.md) first.

## 2026-12-23 — Deepen the agent docs and doc checks

- **Goal:** help AI agents find the docs, terms, code, and checks they need, with less duplicated text that can drift.
- **Done:** rewrote [AGENTS.md](../../AGENTS.md) as a route-first entry point: one row per change type (safe fix, no-fix diagnostic, docs, benchmark run or report, harness/check/CI files, archive), plus a pointer to the code map and glossary, guardrails, and finish steps; removed the duplicated reading list from [development README](../development/README.md), [checklists.md](../development/checklists.md), and [workflow.md](../development/workflow.md); added [GLOSSARY.md](../../GLOSSARY.md) as the single owner for project and benchmark terms and replaced the copied definitions in [context.md](context.md#terms), [plan-visual.md](../plan-visual.md), and [bench/README.md](../../bench/README.md#rounds-and-metrics); expanded the file map in [context.md](context.md#file-map) into a module map for the compiler, checker, runtime, harness, and tasks with each path linked so the link check validates it, and added a focused single-test command; deepened [verify.mjs](../../kriv/spec/verify.mjs) so links and anchors cover every repo doc (except task inputs; links inside code fences are ignored), every doc must be reachable from README or AGENTS, and every checklist section A-E must be linked from the AGENTS route table; linked `bench/reference/typescript.md` from the bench README; updated the spec README, the check label in [check.mjs](../../check.mjs), and the agent-needs notes in the development README.
- **Checks:** `node kriv/spec/verify.mjs` passed 24/24 (630 links, 87 anchors in 43 files; all 43 docs reachable; checklist sections A-E routed); `node check.mjs` passed (11 steps with the first `npm ci`, then 10 on the warm re-run): 41 Rust tests, release build, verify 24/24 with the `kriv spec` check, harness tests 21/21, typecheck, and all four task validation suites 25/25; `git diff --check` clean.
- **Decision:** keep; docs and doc-check change only. No code behavior, count, report, or plan change; no dev run.
- **Next:** unchanged: no active plan; pick a non-fix direction or a repeat dev run, and add a plan in [patch-plan.md](patch-plan.md) first.

## 2026-12-23 — Compact the progress files and bench docs

- **Goal:** make experiment summaries live in one place and remove repeated stale copies.
- **Done:** rewrote [README.md](README.md) as a short state page with links; cut [patch-plan.md](patch-plan.md) to status, the archive link, and why no fix is active; named [dev-results.md](dev-results.md) as the one place for dev run numbers and analysis and normalized table status words; replaced the report list and report-specific example commands in [bench/README.md](../../bench/README.md) with a pointer to [bench/results/README.md](../../bench/results/README.md); rewrote that results README as the report catalogue with one shared conventions block; updated the owner notes in [workflow.md](../development/workflow.md) and [checklists.md](../development/checklists.md).
- **Checks:** `node kriv/spec/verify.mjs` passed 22/22; `git diff --check` clean.
- **Decision:** keep; docs only, no code, count, or report change.
- **Next:** unchanged: no active plan; pick a non-fix direction or a repeat dev run, and add a plan in [patch-plan.md](patch-plan.md) first.

## 2026-12-23 — Fix stale docs and move the target rule

- **Goal:** fix stale facts from the docs review and give the target rule one owner.
- **Done:** fixed the patch-plan line in [README.md](../../README.md); updated the `m4-decisions.md` counts to 88 codes / 73 compile / 17 `fix` / 56 `no-fix` (23.3%) with the M4-close snapshot labeled, and its verify and test counts; removed the M0 label from [bench/README.md](../../bench/README.md); updated the M5 next-step text in [plan-visual.md](../plan-visual.md) and [core-plan.md](../core-plan.md); set archive replacement links to None; aligned the fix-round definition in [core-plan.md](../core-plan.md) and [plan-visual.md](../plan-visual.md) with [context.md](context.md); moved the target rule into [context.md](context.md#rules-for-new-fixes) and updated links in [workflow.md](../development/workflow.md) and [patch-plan.md](patch-plan.md); added historical banners to the M1-M5 decision records and [m5-report.md](../m5-report.md).
- **Checks:** `node kriv/spec/verify.mjs` passed 22/22 (497 links, 52 anchors); `git diff --check` clean.
- **Decision:** keep; docs only, no code, count, or report change.
- **Next:** unchanged: no active plan; pick a non-fix direction or a repeat dev run, and add a plan in [patch-plan.md](patch-plan.md) first.

## 2026-12-23 — Test error detail on dev and reject it

- **Goal:** implement the planned error-detail change on a fresh branch from `main`, keep to the plan scope, run the checks and the 25-task dev run, then apply the keep or reject rule.
- **Done:** branched `feat/error-detail` from `main` (`0b55c8e`). Implemented stored `reason` on `no-fix` compile errors (JSON and text) and showed `found`, `needed`, and `reason` in Kriv compile feedback; added the `errors.md` field note, the `bench/reference/kriv.md` preamble sentence, exact JSON and harness tests, and a `has_code` helper in `m4.rs` so code-presence checks match the JSON `code` field and not text in reasons. Ran the full `node check.mjs` set and the dev run at the M5 setting. The dev run failed the keep rule, so the compiler, harness, spec, test, preamble, and benchmark-doc edits are reverted. The records remain: the non-fix table row and analysis in [dev-results.md](dev-results.md), the row template in [templates.md](../development/templates.md), the check-table row in [checklists.md](../development/checklists.md), the archived plan in [2026-12-23-error-detail.md](../archive/plans/2026-12-23-error-detail.md), the updated [README.md](README.md) and [patch-plan.md](patch-plan.md), and this entry. The report pair is kept in `bench/results/`. No `experiment/` branch was pushed.
- **Checks:** with the change, `node check.mjs` passed all 10 steps: 42 Rust tests passed, release build, `node kriv/spec/verify.mjs` 22/22, harness tests 22/22 (the built binary ran the no-fix check test), typecheck, and Kriv dev 25/25 and held-out 25/25 validation. `node kriv/compiler/tools/gen_tables.mjs` left generated files unchanged. After the revert, the release binary was rebuilt and `node check.mjs` passed all 10 steps; `git diff --check` was clean. Rust 1.100.1 (`cargo`, `rustc`) was installed in the sandbox home because this fresh VM had no Rust tools.
- **Dev run:** [error-detail-hy4-flash-nothinking.md](../../bench/results/error-detail-hy4-flash-nothinking.md): one-try 76.0% (19/25), final pass 88.0% (22/25), first draft 44.0% (11/25), mean fix rounds 1.16, fix success 44.8% (13/29). Top classes: `KRV-E007` 5.7, `KRV-E303` 4.8, `KRV-E344` 3.3, `KRV-E313` 2.1, `KRV-E101` 1.9, `KRV-E317` 1.5, `KRV-E324` 1.4, `KRV-E319` 1.3. Compared with `while-diagnostic-hy4-flash-nothinking`: one-try rose from 60.0% (15/25) and mean rounds fell from 1.36 to 1.16; `KRV-E324` fell 4.4 to 1.4 and `KRV-E319` 2.7 to 1.3. But 3 tasks newly failed (`http-create-order`, `json-patch-apply`, `mini-interpreter`), final pass fell from 96.0% (24/25) to 88.0% (22/25), and `KRV-E007` rose 4.7 to 5.7 and `KRV-E303` 3.1 to 4.8. `eval-expr` recovered.
- **Decision:** reject. The keep rule needs no new task failures; the run had three. Held-out was skipped. Revert the code and preamble edits; no `experiment/` branch was pushed. The report pair is the record in `bench/results/`; the plan is archived as rejected and [patch-plan.md](patch-plan.md) is back to no active plan.
- **Next:** pick the next direction: another non-fix option (for example a clearer reference or examples), or a repeat dev run to measure variance. Add a new plan in [patch-plan.md](patch-plan.md) before any fix or diagnostic.

## 2026-12-23 — Plan error detail for no-fix compile errors

- **Goal:** pick and scope the next non-fix direction and write it in [patch-plan.md](patch-plan.md) before any work.
- **Done:** compared the options from the M5 next step (clearer reference, examples, error detail, repeat dev run) against the kept dev report `while-diagnostic-hy4-flash-nothinking`; chose error detail and wrote the scoped plan in [patch-plan.md](patch-plan.md); updated [docs/progress/README.md](README.md) state, plan table row, and next steps.
- **Checks:** `node kriv/spec/verify.mjs` passed 22/22; `git diff --check` clean.
- **Decision:** plan error detail. Add the stored no-fix `reason` to `no-fix` compile error data (JSON and text) and show `found`, `needed`, and `reason` in Kriv compile feedback. This planning block changes no code, fixture, patch, state, or reference text. The plan's dev run compares class costs and rounds with `while-diagnostic-hy4-flash-nothinking` and keeps the change only if rounds and target class costs fall without new failures. Reference edits wait because `reference.md` is at 1,962 of the 2,000-token gate; a repeat dev run waits because it measures variance without changing outcomes.
- **Next:** start the plan on a fresh branch; run the spec checks, Rust tests, release build, harness tests and typecheck, and Kriv validations; then run the 25 dev tasks at the M5 setting.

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
