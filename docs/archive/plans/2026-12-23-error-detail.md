# Error detail for no-fix compile errors (archived)

- **Status:** archived
- **Archived:** 2026-12-23
- **Outcome:** rejected
- **Replaced by:** None
- **Original location:** `docs/progress/patch-plan.md`

## Result (2026-12-23)

The plan was implemented on `feat/error-detail` and tested with the 25 dev tasks at the M5 setting. The dev run failed the keep rule, so the change is not kept.

- **Dev run:** [error-detail-hy4-flash-nothinking.md](../../../bench/results/post-m5/error-detail-hy4-flash-nothinking.md): one-try 76.0% (19/25), final pass 88.0% (22/25), first draft 44.0% (11/25), mean fix rounds 1.16, fix success 44.8% (13/29). Compared with `while-diagnostic-hy4-flash-nothinking` (one-try 60.0% 15/25, final pass 96.0% 24/25, first draft 32.0% 8/25, mean fix rounds 1.36): mean rounds fell, and `KRV-E324` (4.4 to 1.4), `KRV-E319` (2.7 to 1.3), and `KRV-E344` (4.1 to 3.3) fell. But three tasks newly failed (`http-create-order`, `json-patch-apply`, `mini-interpreter`), final pass fell by 2 tasks, and `KRV-E007` (4.7 to 5.7) and `KRV-E303` (3.1 to 4.8) rose. `eval-expr` recovered.
- **Decision:** reject. The keep rule needs no new task failures; the run had three. Held-out was skipped. The compiler, harness, spec, test, preamble, and benchmark-doc edits are reverted. No `experiment/` branch was pushed. The report pair is kept in `bench/results/` on this branch. Full analysis is in [dev-results.md](../dev-results-m5.md#non-fix-experiments).

## Original plan text

# Active plan: error detail for no-fix compile errors

Status: in progress (implemented on `feat/error-detail`; dev run pending). No fix class or diagnostic is open. Run the 25 dev tasks at the M5 setting before any keep decision.

## Why this direction

The options come from the next step in [docs/progress/README.md](../../progress/README.md) and the recommendation in [m5-report.md](../m5-report.md#recommendation-more-fixes). The kept dev report is `while-diagnostic-hy4-flash-nothinking`; its numbers are in [dev-results.md](../../progress/dev-results.md).

- **Picked: error detail.** In the kept dev run, 28 of 34 rounds (82.4%) are `compile-error-no-fix`. The top classes are `KRV-E007` 4.7, `KRV-E324` 4.4, `KRV-E344` 4.1, `KRV-E303` 3.1, `KRV-T001` 3.0, `KRV-E319` 2.7, `KRV-E101` 1.6, and `KRV-E313` 1.5. The catalog stores a reason for every no-fix class, and the compiler already emits `found` and `needed`, but the benchmark feedback shows only the message and `state: no-fix`. The harness drops `found` and `needed`, and `kriv check --json` has no `reason` field. The agent never sees the stored reason, because `bench/reference/kriv.md` is the reference plus the stdlib list, not the no-fix list.
- **Evidence from the kept run.** `ledger-engine` failed checks 1-3 with only `KRV-E324` (`event.to is nullable here; String is needed`, then `state: no-fix`), three rounds before it passed. Its stored reason is "Check the value against `null` first (narrowing)." `mini-interpreter` repeated `KRV-E319` ("cannot compare Int with Null") in checks 2 and 3; its stored reason says `==` and `!=` need matching types or `T | Null` against `Null`. `validate-user` spent checks 2 and 3 on `KRV-E303` and `KRV-E316`; the `KRV-E303` reason says every path of a function with a result type must end in `return` or `fail`. `KRV-E305` ("condition must be Bool") appeared in 8 failed checks, 6 of them after check 1; its reason is "No truthiness; write a comparison."
- **Not a clearer reference now.** `kriv/spec/reference.md` is at 1,962 of the 2,000-token gate (1,882 `cl100k_base` tokens). New text needs cuts and a re-measure. The top errors also break rules the reference already states: null narrowing, a return on every path, and an exhaustive match.
- **Not examples now.** Examples would add prompt context to a Kriv reference that is already about 16 KB (the TypeScript reference is about 1.5 KB) and need a new owner file. Defer examples until the feedback gap is closed.
- **Not a repeat dev run now.** A repeat run measures variance but changes nothing. First-draft passes moved between 8/25 and 10/25 across earlier runs, so the plan below judges class costs and rounds, not one task alone. Run a repeat only if the error-detail run shows a small change.

## 1. `no-fix` error detail: show the stored reason plus `found` and `needed` in compile feedback (in progress)

Status: in progress. Implementation and local checks are recorded in [progress-log.md](../../progress/progress-log.md); the dev run is pending a compiler build because `cargo`/`rustc` are missing here.

- **Problem:** every no-fix compile class stores a reason in [kriv/spec/errors.md](../../../kriv/spec/errors.md), and the compiler emits `found` and `needed` in its JSON and text forms. `kriv check --json` has no `reason` field, and the benchmark harness (`parseKrivCompileErrors` and `formatCompileFeedback`) keeps only code, place, message, `state`, and `fix`. So the feedback for a no-fix error says `state: no-fix` and stops there. The agent must guess the rule that the stored reason states.
- **Reader:** the coding agent that fixes compile errors, in benchmark runs and in `kriv check` use.
- **Change 1 — error data:** add `reason` to compile errors with state `no-fix`; its value is the stored reason from the last column of the `errors.md` row (already in generated `catalog.rs` as `rule`). In the generated table, `rule` is a patch rule for `fix` rows and a reason for `no-fix` rows; read it as `reason` only when `state == "no-fix"`. `Error` in `kriv/compiler/src/ast.rs` and `make_error` in `kriv/compiler/src/diagnostics.rs` carry it. `Error::to_json` adds `"reason"` after `"needed"` only when present. `Error::text` adds `  reason: <text>` only when present. `fix` errors keep `fix` and get no `reason`. Update the Data shape and Text form notes in [kriv/spec/errors.md](../../../kriv/spec/errors.md): one `reason` field bullet and one sentence that a no-fix error prints a `reason:` line in place of `fix:`.
- **Change 2 — benchmark feedback:** in `bench/harness/types.ts`, `classify.ts`, and `checker.ts`, parse and keep Kriv `found`, `needed`, and `reason`; print `found:` and `needed:` when they are non-empty and not already in the message (this keeps `KRV-E007` cascades short), and print `reason:` for no-fix errors. The cap of 40 shown errors stays. `stripKrivFixes` keeps `found`, `needed`, and `reason` from the compiler and drops only `fix` and the fix state. In `--no-fix` mode, real no-fix errors keep their reason; a stripped fix-class error has no reason, because the catalog stores a patch rule for it, not a no-fix reason. Export `formatCompileFeedback` (or a small formatter helper) so a unit test can call it.
- **Change 3 — prompt preamble:** add one sentence to [bench/reference/kriv.md](../../../bench/reference/kriv.md) that compile feedback shows `found`, `needed`, and, for `no-fix`, the stored reason. Only the preamble changes. That file is a hand-copied reference plus stdlib, so confirm that its copied text still matches [kriv/spec/reference.md](../../../kriv/spec/reference.md) and `kriv/spec/stdlib.md` before and after the edit.
- **Scope limits:**
  - In scope: all 56 no-fix compile classes, the JSON and text forms of compile errors, and Kriv compile feedback in default and `--no-fix` modes.
  - Out of scope: no new error code, fixture, patch, message template, or reason text; no `fix`/`no-fix` state change; no parser or recovery change; no TypeScript feedback change; no change to `kriv/spec/reference.md` or `kriv/spec/stdlib.md`; no change to metrics, report format, or task files.
  - `reason` is feedback detail, not a patch. The fix keep rule does not apply; judge this change by rounds and class costs.
  - `kriv/compiler/src/catalog.rs`, `kriv/compiler/src/stdlib.rs`, `kriv/spec/no-fix.md`, and `kriv/spec/repairs/` stay unchanged. The 19 repair fixtures are all `fix` classes, so their exact `error.json` data does not change.
- **Tests:**
  - `kriv/compiler/tests/m4.rs`: update the exact JSON expectations for `KRV-E344` and `KRV-E322` to include `reason`. Add a focused test with one no-fix error (for example `KRV-E324` or `KRV-E303`) and one fix error (for example `KRV-E306`): JSON has `reason` on the no-fix error only, its value matches the catalog, and the text form has `found:`, `needed:`, and `reason:` lines. State that no error count or patch changes.
  - `bench/harness/harness.test.ts`: `parseKrivCompileErrors` maps `found`, `needed`, and `reason`; `stripKrivFixes` keeps them on a no-fix error and removes only `fix`; the exported `formatCompileFeedback` (or formatter helper) prints `reason` for a no-fix error and does not repeat `found` or `needed` that the message already contains.
- **Checks:**
  - `node kriv/spec/verify.mjs` (22/22) and `git diff --check`.
  - `node kriv/compiler/tools/gen_tables.mjs`; it must leave `catalog.rs`, `stdlib.rs`, and `no-fix.md` unchanged.
  - `cargo test --workspace --manifest-path kriv/Cargo.toml --offline` and `cargo build --release --offline --manifest-path kriv/Cargo.toml`.
  - `cd bench && npm test` and `npm run typecheck` (run `npm ci` first when dependencies are missing).
  - `cd bench && node cli.ts validate --suite dev --lang kriv` and `node cli.ts validate --suite heldout --lang kriv` (25/25 each).
  - Full `node check.mjs` before the dev run or PR. If `cargo`, dependencies, or the hosted secrets are missing, record exactly what could not run and give the command from [workflow.md](../../development/workflow.md#4-run-and-judge-the-dev-set). Do not add a placeholder report.
- **Dev run:** 25 dev tasks at the M5 setting from [benchmark-protocol.md](../../progress/benchmark-protocol.md#benchmark-setting): `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, `fix` patches offered. Use report and work dir `error-detail-hy4-flash-nothinking` and run ID `kriv-dev-error-detail-hy4-flash-nothinking`. The reference keeps 54 signatures and only the preamble changes from the `while` diagnostic, so state that caveat. Compare with `while-diagnostic-hy4-flash-nothinking` (one-try 60.0% 15/25, final pass 96.0% 24/25, first draft 32.0% 8/25, mean fix rounds 1.36; class costs are in [dev-results.md](../../progress/dev-results.md)). The run needs `KRIV_BENCH_API_KEY` and `KRIV_BENCH_BASE_URL`; if they are missing, mark the run pending in the progress log and give this command:

  ```bash
  cd bench
  KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
    node cli.ts run --agent openai --lang kriv --suite dev \
    --out results/error-detail-hy4-flash-nothinking \
    --work-dir runs/error-detail-hy4-flash-nothinking \
    --run-id kriv-dev-error-detail-hy4-flash-nothinking \
    --concurrency 4 \
    --title "Kriv no-fix error detail - dev" \
    --note "Show stored no-fix reason plus found and needed in compile feedback; compare with while-diagnostic"
  ```

- **Decision:** pending. Rules:
  - **Keep** if mean fix rounds fall and the no-fix class costs fall (check `KRV-E324`, `KRV-E303`, `KRV-E319`, `KRV-E313`, `KRV-E305`, `KRV-E328`, and `KRV-E007`), with no new task failures. One-try should rise or hold. Treat a one-task change with care when first-draft passes differ; run variance can be as large as the gap.
  - **Reject** if rounds and class costs do not fall, or if new failures appear without a clear gain. Revert the code and preamble edits; if the branch was pushed, keep the code and report on the `experiment/` branch as the record and do not merge it. Log the result and decision, archive this plan as rejected, and reset [patch-plan.md](../../progress/patch-plan.md) to no active plan.
  - **Held-out:** run once only if dev one-try or final pass improves without new failures; otherwise skip it, as for the `while` diagnostic. Do not tune to held-out.
  - **Records:** the run needs a record home. Add a `## Non-fix experiments` table to [dev-results.md](../../progress/dev-results.md) with the date, change, one-try, final pass, first draft, mean fix rounds, top classes, decision, and notes, and add its row template to [templates.md](../../development/templates.md). Add an error-detail row to the "When to run which check" table in [checklists.md](../../development/workflow.md): `node kriv/spec/verify.mjs`; Rust workspace tests; release build; harness `npm test` and `npm run typecheck`; Kriv dev and held-out validation; `git diff --check`. Update [docs/progress/README.md](../../progress/README.md) and [progress-log.md](../../progress/progress-log.md). If kept, add the report pair to [bench/README.md](../../../bench/README.md) and [bench/results/README.md](../../../bench/results/README.md), archive this plan with the steps in [docs/archive/plans/README.md](README.md), and set [patch-plan.md](../../progress/patch-plan.md) to no active plan. If implemented, update the structured-error sentence in [context.md](../../progress/context.md#frozen-v0-language) to include `reason`.
  - **Implementation status (2026-12-23):** implemented on `feat/error-detail`; the non-fix table, template, checklist row, context fact, README, and progress log are updated. The hosted secrets are set, but `cargo`/`rustc` are missing here, so the compiler cannot be built and the dev run is pending.
