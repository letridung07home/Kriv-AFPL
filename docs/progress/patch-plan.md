# Active plan: v1 — syntax familiarity and adaptation

Status: active plan, Phase 0 locked (2026-12-24). Phase 1 is complete (2026-12-25): all three experiments (`while`, bare statement `match` arms, `from` names) were rejected under the keep rule and their deltas are reverted from the v1 files. The v1 scaffold and harness v1 mode stay, and the v0 Phase 0 baseline stays current. Phase 2 Experiment 4 (`?.`, `??`, `?:`) is next from its locked entry. M6 is complete with no kept change and v0 is unchanged. The [Stage goal and gates](#stage-goal-and-gates) section owns the current v1 gates and keep rule; [v1-scope.md](v1-scope.md) owns the first-feature (`while`) spec delta and file layout; [v1-evidence.md](v1-evidence.md), [v1-later-features.md](v1-later-features.md), [v1-reference-draft.md](v1-reference-draft.md), and [v1-later-phases.md](v1-later-phases.md) hold the rest of the locked scope; [v1-experiments.md](v1-experiments.md) owns the locked experiments.

M6 closed under its Phase 3 fallback. The M6 plan, including the Phase 3 decision and its evidence, is archived at [2026-12-24-m6-translation-errors.md](../archive/plans/2026-12-24-m6-translation-errors.md); earlier plans stay in the [archive index](../archive/plans/README.md). Do not retry the rejected M6 diagnostics, the TypeScript habits guide, the rejected v0 fixes, or error detail without a new plan. This plan is the new plan: it changes v1, not frozen v0.

## Why v1 — the M6 Phase 3 decision

The Phase 3 fallback applies: stop v0 micro-fixes and plan v1 around syntax familiarity and adaptation. The dev gates were not met, both micro-fix approaches (the Phase 1 diagnostics and the Phase 2 guide) were rejected, and most first-draft misses are compile errors on familiar TypeScript forms such as `while` and `?`. The full evidence is in [v1-evidence.md](v1-evidence.md#why-v1-the-m6-phase-3-decision).

**Decision:** v1 changes the language forms agents write first and the rules they must adapt to, then measures each change with the keep rule. It does not add v0 micro-fixes, docs, or diagnostics to compensate for unfamiliar syntax.

## Stage goal and gates

This section owns the current v1 gates and keep rule. The [archived M6 plan](../archive/plans/2026-12-24-m6-translation-errors.md#stage-goal-and-gates) keeps the historical M6 copy.

Goal: raise the first-draft and one-try rates by accepting the familiar TypeScript forms that cause top first-draft errors and by adapting Kriv rules where the data shows an avoidable cost. Keep the Kriv strengths: explicit Bool conditions and no truthiness, explicit `T | Null`, exhaustive `match`, `needs` effects, deterministic tests, structured errors, and one formatter. v1 accepts the forms below as language features; it does not weaken type or effect rules.

Final gates (the M6 gates, kept so v1 is measured against the same bar):

- **Dev:** three repeat runs at the fixed setting with mean one-try at least 76.0% (19/25) against the 61.3% v0 baseline (range 60.0–64.0%); mean final pass at least 96.0% (24/25) against the 90.7% v0 baseline (range 88.0–92.0%); no gate run below 92.0% (23/25); no stable-pass task failure. Stable-pass tasks are the 21 dev tasks that passed all three Phase 0 repeats (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`).
- **Held-out v2 (12 tasks):** v1 one-try at least 11/12 and final pass at least 11/12, matching the TypeScript ceiling check. Run once per language after the dev gates pass. Held-out v2 stays locked; its task notes include v0-only wording (for example `unified-diff-apply` says Kriv has no `while` loops), so record that caveat and do not edit the suite.
- **Keep rule for each v1 feature (carried from M6, 2026-12-24; see the [archived M6 bars](../archive/plans/2026-12-24-m6-translation-errors.md#stage-goal-and-gates)):** test one feature at a time and pre-register its target class, minimum one-try lift L in tasks per run (integer at least 1; do not change it after a run), and run plan: **sequential** (run 1 and run 2, with a third tie-breaker run if they split) or **three-run pooled** from the start. For a lift L, the single-run one-try bar is rounded up from the baseline single-run mean plus L (17/25 for L = 1 on the 15.33/25 v0 baseline). A single run passes only with its target-class cost below the baseline mean, one-try at least that bar, final pass at least 23/25 (92.0%), and no stable-pass task failure. Sequential plans keep if both runs pass, reject if neither passes, and use the third run only on a split. Pooled three-run bars (75 task-runs) are: mean target-class cost below the baseline mean; pooled one-try at least the baseline pooled count plus 3L (49/75 for L = 1 on the 46/75 v0 baseline); pooled final pass not below the baseline pooled count (68/75 = 90.7%); and no stable-pass task fails in two or more runs. Do not add, drop, or swap runs after seeing results. The first feature uses the v0 Phase 0 repeat baseline; after each kept feature, record a new three-repeat v1 baseline with new report names and use it for the next feature, recomputing the bars by the same rule before run 1. The stable-pass set stays these 21 v0 tasks for every v1 experiment; do not redefine it from a new baseline. Reject and revert any feature that fails the keep rule; do not retry it without a new plan. Phase 0 locks L = 1 and a sequential run plan for all four experiments in [Locked experiments](v1-experiments.md).
- **Run protocol:** fixed setting only: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, `fix` patches offered. Each run gets a new report name, work directory, and run ID. Use new folders under `bench/results/v1/` for v1 reports; raw runs stay in `bench/runs/`. Do not run held-out v2 to choose or tune a feature.

## Phase 1 — Familiar syntax with the largest first-draft cost (complete; locked in Phase 0)

Goal: accept the forms that most often stop first drafts, one experiment at a time. Start with `while` only; implement the v1 files and harness mode needed for it, then run its pre-registered experiment.

### 1. `while` loops (first experiment; rejected 2026-12-25)

- **Outcome (2026-12-25):** rejected under the keep rule and reverted from the v1 files. Run 1 and run 2 both removed `KRV-E344` (cost 0 against 4.10) but failed the keep rule: run 1 missed one-try (16/25) and final pass (21/25) and failed two stable-pass tasks, and run 2 failed stable-pass task `http-create-order`. The v0 Phase 0 baseline stays current. Details: [dev-results.md](dev-results.md#v1-phase-1-while-experiment-rejected-2026-12-25).
- **Problem:** `KRV-E344` is the top primary first-draft class: 18 of the 47 first drafts that missed in the Phase 0 repeats (in 7–8 tasks per repeat), and 47 of the 134 misses across the nine reports. The kept diagnostic gives clear recovery and clears after one edit, but it still forces an edit on every task that starts with `while`.
- **v1 change:** accept `while <condition> { ... }` beside `for`. The condition must be Bool; `break` and `continue` apply as in `for`; return paths and `needs` propagation follow the same rules as `for`. Remove `KRV-E344` from the v1 catalog; a non-Bool condition uses the normal v1 condition error. Grammar, types, evaluation, formatter, errors, and tests are locked in [spec delta 1](v1-scope.md#v1-spec-delta); formatter output is `while cond {`.
- **Scope limits:** no `do ... while`, no C-style `for`, no truthiness. v0 keeps `KRV-E344` and v0 behavior unchanged.
- **Tests:** [the locked list in spec delta 1](v1-scope.md#1-while-loops).
- **Experiment:** pre-registered as Experiment 1 in [Locked experiments](v1-experiments.md) (target `KRV-E344`, L = 1, sequential plan). Keep only on a keep-rule pass.

## Later features and phases

- **Features 2-4** are locked in [v1-later-features.md](v1-later-features.md#later-features-planned-locked-in-phase-0) and in [v1-experiments.md](v1-experiments.md): bare statement `match` arms, `from` as a field, parameter, or local name, and `?.`, `??`, `?:`. Run them in order, each as its own pre-registered experiment.
- **Phase 1 experiments 2-3 outcome (2026-12-25):** bare statement `match` arms and `from` names were both rejected under the keep rule and reverted from the v1 files. Both `match` arm runs met one-try and the target bars but missed final pass and each failed a stable-pass task. Both `from` runs missed one-try, final pass, and the `KRV-E007` cost bar and each failed stable-pass tasks. Details: [dev-results.md](dev-results.md#v1-phase-1-bare-statement-match-arms-experiment-rejected-2026-12-25) and [dev-results.md](dev-results.md#v1-phase-1-from-name-experiment-rejected-2026-12-25). The v0 Phase 0 baseline stays current; Phase 2 Experiment 4 is next.
- **Phase 3** (adaptation audit and closures decision) and **Phase 4** (confirm v1 and close) are in [v1-later-phases.md](v1-later-phases.md#phase-3-adaptation-audit-and-closures-decision-planned). Held-out v2 stays locked until the Phase 4 dev gates pass.

## Scope limits

- v0 stays frozen: do not edit v0 spec, reference, catalog, fixtures, v0 task files, tests, or kept reports to fit the benchmark. v1 changes live in v1 files (`kriv/spec/v1/`, the separate v1 binary, `bench/reference/kriv-v1.md`, `bench/results/v1/`).
- No new safe fixes, v0 diagnostics, or reference guidance in this plan. M6 rejected work stays rejected and reverted.
- Do not weaken explicit bool conditions, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, or structured errors.
- Do not tune to dev task names or held-out v2. The held-out v2 set stays locked and is used only in Phase 4 after the dev gates pass.
- Fixed setting only; no second model or thinking setting. Raw runs stay out of git; keep secrets out of files.
- Current counts live in [kriv/spec/counts.md](../../kriv/spec/counts.md); the v1 ledger is at [kriv/spec/v1/counts.md](../../kriv/spec/v1/counts.md). Link there instead of copying spec counts.

## Next work block

1. **M6 is closed.** Phase 3 decided under the fallback: dev missed the gates, the Phase 1 diagnostics and Phase 2 guide were rejected and reverted, and no change was kept. The M6 plan is archived in [2026-12-24-m6-translation-errors.md](../archive/plans/2026-12-24-m6-translation-errors.md). Held-out v2 was not run and stays locked.
2. **v1 Phase 0 is locked (2026-12-24), and the v1 scaffold exists.** The evidence is recomputed, the spec delta and separate v1 file layout are decided, the reference draft passed the token gate (estimated 1,998, 2 under the gate), the v1 benchmark layout is locked (v1 reference only; task notes recorded), and all four experiments are pre-registered in [Locked experiments](v1-experiments.md). The v1 spec tree, generator, verifier, `kriv-v1` binary, tests, and harness `--kriv-v1` mode are built. Phase 1 is complete: all three experiments are rejected and their deltas are reverted, so the v1 reference, catalog, and `kriv-v1` binary currently match v0 rules.
3. **Next: Experiment 4 (Phase 2: `?.`, `??`, `?:`).** Implement only that locked delta in the v1 files, add its tests, update the v1 reference and catalog for the new codes, validate v1 tasks, then run its two pre-registered runs and decide by the keep rule. The v0 Phase 0 baseline stays current after the Phase 1 rejects. On a keep, refresh the baseline; on a reject, revert the feature delta. Do not retry the rejected Phase 1 features without a new plan.
4. **Keep the boundary.** Do not reopen M6 micro-fixes or change frozen v0. Any new v1 feature needs its own pre-registered experiment and keep-rule decision. Held-out v2 stays locked until the Phase 4 dev gates pass.
