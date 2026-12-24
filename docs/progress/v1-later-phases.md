# v1 benchmark layout and later phases (locked 2026-12-24)

Moved from [v1-scope.md](v1-scope.md) on 2026-12-24; the locked text is unchanged apart from link targets.

## v1 benchmark layout (locked)

- **Decision: v1 reference only.** Use the same 25 dev tasks, the same `SPEC.md` files, the same starters, and the same tests under `bench/tasks/dev/`. Do not edit task files, add task-specific hints, or create task copies. v1 runs use the v1 reference (`bench/reference/kriv-v1.md`) through the harness v1 mode and the v1 compiler; the task notes stay as written. v0 runs and the v0 reference stay unchanged.
- **No task-note copy:** do not edit the task notes for v1 in Phases 1-2. The Phase 3 task adaptation check measures whether remaining translations or stale notes cause errors; only a later planned change can edit tasks.
- **Task-note audit:** the full audit of every `## Kriv translation notes` section in `bench/tasks/dev/*/kriv/spec.md` found the notes below that state v0-only limits or wording; all other dev notes are task mappings that remain true in v1. None causes a syntax error in the four v1 features and none is edited here.

| Task(s) | Note or wording | Decision |
| --- | --- | --- |
| `json-patch-apply`, `shortest-path` | `from` is called a reserved keyword, so the fields are named `from_path` and `source`/`target` | Stale in v1 after feature 3, but the tasks compile and tests stay valid. Keep them; Phase 3 measures any cost. |
| `ledger-engine` | "`type` is a reserved Kriv keyword and cannot be a field name, so the event kind field is named `kind`"; non-integers, `NaN`, and `Infinity` omitted | Still true in v1: only `from` changed, `type` stays reserved, and there is no Float. Keep. |
| `eval-expr`, `mini-interpreter`, `json-deep-equal` | No `Float`; decimal points are syntax errors; `1` and `1.0` both map to `Json.Int(1)` | Still true in v1; keep. |
| `validate-user` | No `unknown`, `Float`, `NaN`, `Infinity`, or character-class test | Still true in v1; keep. |
| `seeded-shuffle`, `retry-backoff` | Kriv v0 has no interfaces, first-class functions, closures, or async; no reference-identity operator | Still true in v1 Phases 1-2 (no closures or reference identity were added); keep; Phase 3 revisits closures from data. |
| `sql-select` | Kriv v0 has no type aliases; reference-identity checks become mutation checks | Still true in v1; keep. |
| `log-summary-write`, `read-config` | Fake file system has no write/read-call log; identity checks become mutation checks | Still true in v1; keep. |
| Other dev task notes | Interface/`Clock` parameters replaced by capabilities and fakes; tagged unions; field and function names | These mappings remain true in v1; no v0-only limit changes. Keep. |
| `bench/tasks/heldout-v2/unified-diff-apply` (locked) | Note says "Kriv has no `while` loops, so bounded `for` ranges ... drive the parser loops" | Stale after feature 1, but held-out v2 is locked and never edited. Record the caveat in Phase 4; do not tune to it. |

No dev task note says `while` is absent, and no dev task note states rules for `?`, safe access, or the new `match` arm form. Held-out v2 was not used to choose features and is not run until Phase 4.

## Phase 3 — Adaptation audit and closures decision (planned)

Goal: after Phases 1-2, use v1 dev results to decide what remains, instead of adding syntax from raw counts.

- **Arrow functions and closures — decide from root causes.** Raw `=>` messages (116 in the seven reports before Phase 2) overstate closure need: the Phase 1 `KRV-E346` diagnostic hit two tasks in run 1, both leftover statement `match` arm cascades, found no genuine arrow function, and did not appear in run 2. After Phases 1-2, measure root `=>` uses in v1 first drafts. Add arrow functions/closures only if genuine closure need is a top first-draft or round cost. If it is, scope the whole change (function values and closures, effects in function types, memory and cycles, codegen/runtime, formatter, tests) and test it with the keep rule; if not, record "no closures in v1." Do not add partial closure syntax.
- **Unchecked `as` casts — keep out.** Raw `as` messages were frequent, but the Phase 1 `KRV-E347` diagnostic hit three task-runs total and cleared after one edit. An unchecked assertion weakens explicit types and structured errors. Keep `match` and narrowing; revisit only if v1 logs show a top cost that checked conversion cannot express.
- **Library adaptation — check `KRV-E332`.** `sort` is not available on `[[Int]]`; it was the primary first-draft error in 9 task-runs across the nine reports, all in one task, at cost 1.0 per repeat. After Phases 1-2, decide whether v1 needs a familiar list helper or a clearer adaptation rule. A comparator-based sort needs function values, so it depends on the closures decision; do not add a one-task special case.
- **Other TypeScript forms — measure first.** C-style `for`, destructuring, `switch`, `const`, operator aliases (`&&`, `||`, `!`, `===`, `!==`, `++`, `+=`), and template strings were named in the rejected Phase 2 guide, but M6 did not isolate their cost. Count root uses in v1 logs; add a form only with a named target class, a pre-registered experiment, and a keep-rule pass. Do not add an alias layer without data.
- **Remaining type-rule costs.** Check the remaining first-draft primary classes and class costs after Phases 1-2: `KRV-E303` missing return paths (Phase 0 mean 4.2; 60 task-runs across the nine reports), `KRV-E313` match coverage (2.4; 47), and any remaining `KRV-E324`, `KRV-E319`, or `KRV-T001` cost. For each, decide: a v1 language adaptation, a concise rule already in the v1 reference, or a deliberate Kriv rule to keep. Do not add implicit returns or defaults, truthiness, weak null checks, or more docs/diagnostics as a substitute. Do not retry M6 Phase 1 diagnostics, the Phase 2 guide, error detail, or rejected v0 fixes without a new plan. If `KRV-T001` dominates after syntax errors fall (it rose to 8.4 in Phase 2), record it as the next separate problem.
- **Task adaptation check.** Phase 0 locked the v1 task layout (v1 reference only; same tasks and notes; see [v1 benchmark layout](#v1-benchmark-layout-locked)). In Phase 3, check whether remaining Kriv task translations (for example interface tasks that use capabilities and fields renamed around `from`) cause measured first-draft errors. Record the finding; do not edit tests, add task-specific hints, or change locked held-out v2.

## Phase 4 — Confirm v1 and close (planned)

- After all accepted phases: update the v1 spec, reference, generated tables, and counts; run the full local checks and v1 task validation while keeping v0 checks intact. Confirm `kriv/spec/v1/reference.md` matches the locked reference text with only accepted features and that the v1 token gate passes.
- Run the v1 dev gate: three repeat runs at the fixed setting with new names `v1-final-repeat1-kriv-hy4-flash-nothinking` through `v1-final-repeat3-kriv-hy4-flash-nothinking` (work dirs `bench/runs/<report-name>`, run IDs `kriv-dev-v1-final-repeat<N>-hy4-flash-nothinking`, results folder `bench/results/v1/phase4/`). Record them in a new v1 section of [dev-results.md](dev-results.md). Apply the final gates above against the v0 baseline (61.3% one-try, 90.7% final pass) and TypeScript (90.7% one-try, 97.3% final pass).
- If the dev gates fail: do not run held-out v2. Stop and decide from the data: drop or revert the feature that lost final pass or broke stable-pass tasks, or start a new plan. Do not tune to held-out v2.
- If the dev gates pass: run held-out v2 once per language with the report names locked in [benchmark-protocol.md](benchmark-protocol.md#benchmark-setting), keeping the locked suite unchanged. Gate: v1 one-try at least 11/12 and final pass at least 11/12. If it fails, record it and stop; do not tune to held-out v2.
- If held-out v2 passes: freeze v1, update the owner docs and generated counts for v1, archive this plan, and keep frozen v0 records unchanged.
