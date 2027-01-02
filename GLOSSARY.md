# Glossary

Domain terms for Kriv-AFPL. This file owns the meaning of each term. Rules, commands, settings, and measured numbers stay in their owner docs.

## Project and language

- **Kriv-AFPL:** the project: an agent-first programming language. Core value and goal: [Project context: Goal](docs/progress/context.md#goal). Kriv v0 is the frozen baseline; the G1 core syntax set, G2 functions and closures set, G3 generics, interfaces, and type aliases set, and G4 numbers and text set are kept in the v1 files (plans archived at [2027-01-01-g1-core-syntax-set.md](docs/archive/plans/2027-01-01-g1-core-syntax-set.md), [2027-01-01-g2-functions-and-closures.md](docs/archive/plans/2027-01-01-g2-functions-and-closures.md), [2027-01-01-g3-generics-interfaces-and-aliases.md](docs/archive/plans/2027-01-01-g3-generics-interfaces-and-aliases.md), and [2027-01-01-g4-numbers-and-text.md](docs/archive/plans/2027-01-01-g4-numbers-and-text.md), and the G5 error values and early exit set is kept in the v1 files (archived plan [2027-01-02-g5-error-values-and-early-exit.md](docs/archive/plans/2027-01-02-g5-error-values-and-early-exit.md)); the active plan is the G6 concurrency and services growth plan in [patch-plan.md](docs/progress/patch-plan.md) (Phase 0 draft, 2027-01-02; set 6 `in plan`).
- **Kriv v0:** the frozen first language version: pure code plus the closed world capabilities `console`, `fs`, `http`, `net`, `random`, and `time`. Rules: [context.md](docs/progress/context.md#frozen-v0-language).
- **Fix:** a compile error state with one exact, safe patch that `kriv fix` can apply. The error carries the edit.
- **No-fix:** an error class state with no safe patch. Compile classes store a reason; test and runtime failures are `no-fix` too and carry no patch.
- **Safe fix:** a change that adds a `fix` class: one exact, deterministic patch, a repair fixture, and tests. It is kept only if the dev keep rule passes.
- **No-fix diagnostic:** a change that adds or improves a `no-fix` class: a clear error and recovery, no patch, and no repair fixture.
- **Repair fixture:** a broken program, its fixed copy, and `error.json` with one error and one patch in [kriv/spec/repairs/](kriv/spec/repairs/README.md). Every `fix` class has at least one.
- **Error class:** a code (`KRV-Exxx`, `KRV-Rxxx`, or `KRV-Txxx`) used to group rounds, failures, and costs. The catalog is [errors.md](kriv/spec/errors.md).
- **Target class:** a no-fix compile class selected by the target rule in [fix-rules.md](docs/progress/fix-rules.md#rules-for-new-fixes).
- **Experiment branch:** a pushed `experiment/<name>` branch that may keep a rejected change as the record. It is not merged.

## Benchmark

- **Benchmark setting:** the fixed model and run settings used for kept runs. Owner: [benchmark-protocol.md](docs/progress/benchmark-protocol.md#benchmark-setting).
- **Dev set:** the tasks in `bench/tasks/dev/`, used to find error classes and test changes.
- **Held-out set:** the tasks in `bench/tasks/heldout/`, kept as history after M6 Phase 0. It is not the confirmation set. Do not tune a fix to it.
- **Held-out v2 set:** the harder tasks in `bench/tasks/heldout-v2/`, built in M6 Phase 0 where TypeScript does not hit the ceiling; the confirmation set for the current stage. M6 did not run it; v1 did not pass its dev gates, so it was not run and stays locked. Run rules: [benchmark-protocol.md](docs/progress/benchmark-protocol.md#benchmark-setting). Do not tune a fix to it.
- **Baseline:** the comparison run on the same tasks. The TypeScript baseline shows the result in a language we already have; the Kriv baseline shows Kriv v0 at the same setting.
- **No-fix comparison:** a Kriv run with `--no-fix`, which removes the offered patch from compile feedback. The gap to full Kriv shows what the fixes themselves give.
- **Reference:** the short language manual in the agent context: `kriv/spec/reference.md` with `kriv/spec/stdlib.md` (the bench prompt adds a short preamble). `kriv spec` prints the reference plus the generated stdlib and error lists. In a task, the hidden **reference solution** (`solution/`) is the known-good answer used by validation only.
- **Tokens:** the pieces of text a language model reads. The reference has a fixed token budget; the budget rule is in [kriv/spec/README.md](kriv/spec/README.md#token-budget), and the current size and CI gate are in [kriv/spec/counts.md](kriv/spec/counts.md).
- **Fix round:** one edit to solution code after a failed check. The first draft is round 0. A `kriv fix` run that applies a patch counts as the edit it makes; a check with no new edit adds no round. A run allows 4 fix rounds (5 checks).
- **First draft:** the first check of the first solution, before any fix round.
- **One-try rate:** the share of tasks that pass all tests with 0 or 1 fix rounds. This is the main number.
- **Final pass rate:** the share of tasks that pass at the end, within the round limit.
- **Fix success rate:** the share of applied rounds where the primary error class goes away in the next check and no new class appears.
- **Round cause:** the cause of the failing check that triggered an edit: `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, or `runtime-error`.
- **Class round cost (shared round cost):** each failing round's cost is split evenly over the error classes in its triggering feedback. Primary cost counts only the first error class. Harness counting rules: [bench/README.md](bench/README.md#rounds-and-metrics).

## Development workflow

- **Change route:** one kind of repository change: safe fix, no-fix diagnostic, v1 language feature, docs or progress update, benchmark run or report, harness/check/CI files, or archive. The route table in [AGENTS.md](AGENTS.md) links owner docs, guide sections, and checklists; [docs/development/routes.mjs](docs/development/routes.mjs) owns each route's required check set.
- **Growth track:** language work that adds a feature or rule Kriv needs to express programs. Source and order: [language-target.md](docs/progress/language-target.md#target-features-in-order). Gate: the growth gate.
- **Performance track:** language work whose goal is fewer fix rounds or first-draft errors: safe fixes, no-fix diagnostics, and score-driven changes. Gate: the keep rule.
- **Growth set:** one group of related features from the language target, scoped, tested, measured, and kept or reverted as one unit.
- **Growth gate:** acceptance rule for a growth set: exact spec delta, tests, an example program, reference cost, design review, and no clear performance regression. Owner: [language-target.md](docs/progress/language-target.md#growth-gate).
- **Keep rule:** the performance-track acceptance rule for a change. Numeric bars and run plan: [archived stage gates](docs/archive/plans/2027-01-01-v1-syntax-familiarity.md#stage-goal-and-gates); gates: [workflow.md](docs/development/workflow.md#decision-gates).
