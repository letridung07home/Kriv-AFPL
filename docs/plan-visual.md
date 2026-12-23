# Kriv stage plan — visual guide

Kriv is a new language for AI agents. Its main goal is a high **one-try rate**: the agent writes code that passes the tests with 0 or 1 fix rounds.

This page shows the six stages from measuring the problem to the first real number. The full plan is in [core-plan.md](core-plan.md).

## The road: M0 to M5

```mermaid
flowchart TB
    classDef done fill:#dcfce7,stroke:#16a34a,stroke-width:2px,color:#14532d;

    M0["M0 · Measure first<br/>Build the test bed and the TypeScript baseline<br/>Run 25 tasks with an AI agent<br/>DONE · kept baseline: one-try 96.0%"]:::done
    M1["M1 · Freeze the v0 spec<br/>Write the short reference, the error list,<br/>and 10 broken programs with repairs<br/>DONE · reference 1,882 tokens · 10 repairs"]:::done
    M2["M2 · Walking skeleton<br/>First Rust compiler and runtime; pure code first<br/>Errors come out as data<br/>One sample program builds and passes tests<br/>A broken program is fixed by one patch<br/>DONE · 4 tests · 10 repairs"]:::done
    M3["M3 · World and fake tests<br/>Real providers for build and run; fake providers for test<br/>Test mode links the fake runtime only<br/>Same result twice and in reverse order<br/>DONE · 7 world tests · 13 M3 checks"]:::done
    M4["M4 · Fix coverage<br/>Take top error classes from M0 and real runs<br/>Add a fix test for each; keep the no-fix list short<br/>DONE · 17 fix classes · 19 repairs"]:::done
    M5["M5 · First real number<br/>Dev set: TypeScript and Kriv baselines done<br/>No-fix Kriv comparison done: final pass 88.0%<br/>Final revised held-out set, one run per language: TS one-try 100.0% · Kriv 88.0%<br/>DONE · dev one-try: TS 96.0% · Kriv 56.0%<br/>No active plan"]:::done

    M0 --> M1 --> M2 --> M3 --> M4 --> M5
```

Green = done.

## How one task is scored

```mermaid
flowchart LR
    D0["First draft<br/>round 0"] --> C0["Check:<br/>compile and tests"]
    C0 -->|PASS| OT["One-try pass<br/>0 fix rounds"]
    C0 -->|FAIL| R["Agent edits the code<br/>round + 1"]
    R --> C1["Check again"]
    C1 -->|PASS after 1 round| OT
    C1 -->|PASS after 2 or more rounds| FP["Final pass only<br/>not one-try"]
    C1 -->|FAIL, rounds left| R
    C1 -->|FAIL after 4 rounds| F["Task failed"]

    OT --> N["Main number:<br/>one-try rate"]
```

- A **fix round** is one edit to solution code after a failed check. The first draft is round 0. A `kriv fix` run that applies a patch counts as the edit it makes; a check with no new edit adds no round.
- One task allows at most **4 fix rounds** (5 checks in total).
- **One-try** means the task passes with 0 or 1 fix rounds.
- **Final pass** means the task passes at all, even after 2 to 4 fix rounds.

## Words used on this page

- **Baseline:** the same tasks in TypeScript, a language we already have. It is the number that Kriv will be compared with.
- **Dev set:** about 25 tasks used to find error classes and design fixes.
- **Held-out set:** about 25 other tasks, kept aside and run once for the final claim.
- **Reference:** the short manual of the language that the agent gets in its context.
- **Tokens:** small pieces of text that a language model reads. A 2,000-token budget is about 1,500 words.
- **No-fix comparison:** a Kriv run with the offered fix removed from every error. The gap to full Kriv shows what the fixes themselves give.

## The stages at a glance

| Stage | In plain words | Main output | Done when | Status |
| --- | --- | --- | --- | --- |
| **M0 — Measure first** | Measure how many edits an AI agent needs in TypeScript, a language we already have. | The harness, 25 dev tasks, and the TypeScript baseline report. | The baseline one-try rate and the top error classes by cause are known. | Done |
| **M1 — Freeze the v0 spec** | Decide exactly what Kriv v0 looks like. | A reference within the 2,000-token budget, the error list for the top error classes from M0, and 10 broken programs with their repairs (19 after M4). | Syntax, core types, memory model, error model, modules, and the first stdlib names are settled. | Done |
| **M2 — Walking skeleton** | Build the first Rust compiler and runtime, pure code first. | `kriv check`, `fix`, `fmt`, `test`, `build`, `run`, and `spec`; C output and the runtime library; errors come out as data. | One sample program becomes a native binary and passes its tests; a broken version is repaired by one patch. | Done |
| **M3 — World and fake tests** | Add the real world, and fake providers for tests. | Capabilities such as `time`, `random`, `http`, `net`, and `fs`; real runtime for run and build, fake runtime for test. | The same test gives the same result twice and in reverse order; a network call with no fake route fails with the method and URL. | Done |
| **M4 — Fix coverage** | Make the top error classes from M0 and from real runs easier for the agent to repair. | Six new safe fix classes, a repair fixture for every fix class, one patch across files, and a visible no-fix list. | Every error class has a tested fix or a visible no-fix label with a reason (plan decision 4). | Done |
| **M5 — First real number** | Measure Kriv itself for the first time. | Kriv v0 dev-set and held-out task files, the Kriv dev-set baseline (one-try rate 56.0%), the TypeScript baseline at the same model and setting (one-try rate 96.0%), the Kriv no-fix comparison (one-try 56.0%, final pass 88.0%), and the final revised held-out TypeScript and Kriv runs (one run per language; TypeScript one-try 100.0%, final pass 100.0%; Kriv one-try 88.0%, final pass 96.0%). The [final short report](m5-report.md) records the results. No active plan is open ([patch-plan.md](progress/patch-plan.md)). | A short report is published, and the next step is picked from the data. | Done |

## M0 in numbers

The original M0 run from another model was removed on 2026-12-22 when reporting moved to one model and setting (it stays in git history). M1 was frozen against its error table; the table and the M0 numbers below are re-based on the kept TypeScript baseline (`hy4-flash`, `reasoning_effort=none`, 25 dev tasks, fresh chat per task, 4 fix rounds): one-try rate 96.0% (24/25), final pass rate 96.0% (24/25), mean fix rounds 0.32, first draft pass 80.0% (20/25), 8 fix rounds (test-failure 7, compile-error-no-fix 1). Top error class: `test:assertion` (round cost 7.0), next `TS2554` (1.0). One task failed at the limit: json-patch-apply. The dev set did not hit a ceiling, so it was not made harder. Full table: [baseline-typescript-hy4-flash-nothinking.md](../bench/results/baseline-typescript-hy4-flash-nothinking.md).

## M1 in numbers

The v0 spec is frozen in [kriv/spec/](../kriv/spec/README.md). Full decisions: [m1-decisions.md](m1-decisions.md).

| Measure | Result |
| --- | ---: |
| Reference size | 1,882 `cl100k_base` tokens (1,886 `o200k_base`), 6,668 characters, 1,094 words |
| CI token gate (`ceil(chars / 3.4)`) | 1,962 ≤ 2,000 budget |
| Keywords in the reference | 24, each listed once |
| Error catalog at M1 | 81 codes: 66 compile (11 `fix`, 55 `no-fix` with reasons), 9 runtime, 6 test |
| TypeScript baseline error classes mapped | 2 of 2 in the kept baseline; M1 was frozen against the earlier 20-class table. Design removes 3 TypeScript classes and adds fixes for `.length`, missing import name, String+Int, nullable condition |
| Stdlib signatures | 54 one-line signatures with rules (53 at M1; M5 added `fake.missing_file`) |
| Broken programs with repairs at M1 | 10 fixtures; 10 patches, 12 edits; verified by `node kriv/spec/verify.mjs` (19 fixtures after M4) |
| Language questions settled | Syntax, core types, memory model, error model, modules, needs, stdlib, test fakes, no-async world calls |

## M2 in numbers

The walking skeleton is complete. Full decisions: [m2-decisions.md](m2-decisions.md).

| Measure | Result |
| --- | ---: |
| Compiler and runtime | Rust workspace: `kriv` binary + `kriv-runtime` static library with C interface |
| Commands | `check`, `fix`, `fmt`, `test`, `build`, `run`, `spec` |
| Repair fixtures as compiler tests | 10 of 10: exact `error.json` on check, `kriv fix` gives `fixed/` and zero errors |
| Sample program | [kriv/examples/sample/](../kriv/examples/sample/app.kriv); 4 tests pass in both pass orders; native binary from `kriv build` |
| Broken sample | [kriv/examples/sample-broken/](../kriv/examples/sample-broken/app.kriv); one `kriv fix` patch (KRV-E318) restores the sample |
| Generated lists | `kriv spec` prints the reference plus 54 stdlib signatures and 81 error codes from compiler tables |
| Scope | pure language; world calls check and stop at build with the M3 message |

## M3 in numbers

The world and fake tests are complete. Full decisions: [m3-decisions.md](m3-decisions.md).

| Measure | Result |
| --- | ---: |
| World capabilities | `console`, `fs`, `http`, `net`, `random`, `time`; closed list in the spec order |
| Runtime builds | two static libraries from one C ABI: real (`libkriv_runtime.a`) and fake (`libkriv_runtime_fake.a`); `kriv test` links the fake one only |
| Fake providers | fake clock and sleeps, SplitMix64 random (seed 0 gives 535, 700, 1) with script support, in-memory files, queued HTTP routes with request log, captured console output |
| `net` in tests | compile error KRV-E401 `test needs net, which has no fake provider` |
| No fake route | KRV-R007 `no fake route: GET <url>`, reported as KRV-T004 inside a test result |
| Test isolation | each test runs in its own `fork` child with a fresh fake world |
| Test timeout | 5000 ms default, override with `KRIV_TEST_TIMEOUT_MS`; KRV-T005 `test timed out` with `limit: N ms` |
| World example | [kriv/examples/world/app.kriv](../kriv/examples/world/app.kriv); 7 tests pass in both pass orders; real build and run |
| M3 compiler tests | `kriv/compiler/tests/m3.rs`: 13 integration tests; `m2.rs`: 14 tests |
| Scope | real HTTP is plain `http://` HTTP/1.1 (no TLS, no redirects); `net` and `http` work in run and build |

## M4 in numbers

Fix coverage is complete. Full decisions: [m4-decisions.md](m4-decisions.md).

| Measure | Result |
| --- | ---: |
| Compile classes with a safe fix | 17 of 73 (23.3%), up from 11 of 66 (16.7%) at M1 |
| New fix classes | `KRV-E337` TypeScript members, `KRV-E338` `.len()`, `KRV-E339` Int for String at a call, `KRV-E340` missing nullable field, `KRV-E341` TypeScript type names, `KRV-E342` import path form |
| Error catalog | 88 codes: 73 compile (17 `fix`, 56 `no-fix` with reasons), 9 runtime, 6 test |
| New no-fix diagnostic | `KRV-E344`: `while` loops; says Kriv uses `for` and recovers at the loop |
| Repair fixtures | 19 in [kriv/spec/repairs/](../kriv/spec/repairs/README.md); every fix class covered; E204 spans files in fixture 19 |
| Visible no-fix list | [kriv/spec/no-fix.md](../kriv/spec/no-fix.md), generated from the catalog: 56 codes with reasons; `kriv spec` prints the same list |
| Compiler tests | `kriv/compiler/tests/m4.rs`: 14 integration tests; `m2.rs`: 14; `m3.rs`: 13 |
| Scope | six new safe fix classes, one patch across files, fixture for every fix class; test and runtime failures stay no-fix feedback |

## M5 in numbers (dev-set and held-out baselines at one setting)

The 25 dev tasks have Kriv v0 files (Kriv spec, starter, tests, reference solution), and the harness supports `--lang kriv`. Both runs use hosted `hy4-flash` via the project hosted endpoint, `KRIV_BENCH_REASONING_EFFORT=none` (thinking off), concurrency 4, fresh chat per task, and 4 fix rounds. TypeScript report: [baseline-typescript-hy4-flash-nothinking.md](../bench/results/baseline-typescript-hy4-flash-nothinking.md). Kriv report: [baseline-kriv-hy4-flash-nothinking.md](../bench/results/baseline-kriv-hy4-flash-nothinking.md). No-fix comparison report: [baseline-kriv-hy4-flash-nothinking-nofix.md](../bench/results/baseline-kriv-hy4-flash-nothinking-nofix.md). Full decisions and translation notes: [m5-decisions.md](m5-decisions.md). Held-out reports (final revised set, one run per language): [baseline-typescript-heldout-hy4-flash-nothinking.md](../bench/results/baseline-typescript-heldout-hy4-flash-nothinking.md) and [baseline-kriv-heldout-hy4-flash-nothinking.md](../bench/results/baseline-kriv-heldout-hy4-flash-nothinking.md). Final short report: [m5-report.md](m5-report.md). Current plan: [patch-plan.md](progress/patch-plan.md) (no active plan).

| Measure | TypeScript (hy4-flash, no thinking) | Kriv v0 (hy4-flash, no thinking) |
| --- | ---: | ---: |
| One-try rate (0 or 1 fix rounds) | 96.0% (24/25) | 56.0% (14/25) |
| Final pass rate | 96.0% (24/25) | 92.0% (23/25) |
| Pass on the first draft (0 rounds) | 80.0% (20/25) | 40.0% (10/25) |
| Mean fix rounds | 0.32 | 1.36 |
| Median fix rounds | 0.00 | 1.00 |
| Needed 2 or more rounds | 4.0% (1/25) | 44.0% (11/25) |
| Fix rounds applied | 8 | 34 |
| Fix success rate | 50.0% (4/8) | 41.2% (14/34) |
| Wall-clock per task | mean 9.4 s, median 4.5 s | mean 19.8 s, median 9.8 s |
| Check time per task | mean 1.59 s | mean 0.63 s |

TypeScript rounds by cause: `test-failure` 7 (87.5%), `compile-error-no-fix` 1 (12.5%); error classes: `test:assertion` 7.0 and `TS2554` 1.0. Kriv rounds by cause: `compile-error-no-fix` 24 (70.6%), `test-failure` 6 (17.6%), `compile-error-with-fix` 3 (8.8%), `runtime-error` 1 (2.9%). Top Kriv error classes by round cost: `KRV-E007` 5.5 (primary in 20 of 34 rounds), `KRV-E303` 5.2, `KRV-T001` 5.0, `KRV-E101` 4.1, `KRV-E313` 2.5, `KRV-E324` 2.0. Kriv tasks with 2 or more rounds (11): chess-move-validator (2), diff-lines (2), eval-expr (2), http-create-order (4), json-patch-apply (4), ledger-engine (2), merge-intervals (2), mini-interpreter (4), poker-eval (2), read-config (2), sql-select (4). `http-create-order` and `json-patch-apply` failed at the limit for Kriv; `json-patch-apply` also failed at the limit for TypeScript.

- Comparison at the same model and setting: TypeScript leads on every pass-rate and fix-round measure on the dev set: one-try 96.0% vs 56.0%, first draft 80.0% vs 40.0%, mean fix rounds 0.32 vs 1.36, final pass 96.0% vs 92.0%. Neither run hit the ceiling. Fix patches appeared in 3 of 34 Kriv rounds (2 tasks) and none counted as a fix success. With one run per language, treat the gap as a signal, not a precise effect size.
- Both run manifests and report headers record `reasoningEffort: none` and `concurrency: 4`.
- No-fix comparison at the same setting (`--no-fix` removes the offered fix patch from compile feedback): one-try 56.0% (14/25) in both Kriv runs, final pass 88.0% (22/25) without patches vs 92.0% (23/25) with patches, mean fix rounds 1.60 vs 1.36 (40 vs 34 rounds). The patched run had only 3 fix-class rounds, none a fix success. First-draft passes differ (8/25 vs 10/25), so run variance is as large as the gap. The offered patches show no clear benefit on the dev set.
- A first baseline attempt exposed a compiler bug: temporaries in `else if` conditions were scoped to the previous block, and valid programs failed in gcc on 6 tasks. The fix is in `kriv/compiler/src/codegen.rs` with a regression test; the published baselines use the fixed build.

### Held-out run (final revised set, once)

The held-out set has 25 new tasks in `bench/tasks/heldout/` (TypeScript and Kriv v0 files; test names and counts match in both languages). The http-list-items and notes-index tests were revised before this run, and the `http-list-items` 101st-page test queues 101 responses so an uncapped solution fails its assertion instead of timing out. The Kriv fake fs gained `fake.missing_file` (stdlib signatures 53 → 54). Reports: [TypeScript held-out](../bench/results/baseline-typescript-heldout-hy4-flash-nothinking.md) and [Kriv held-out](../bench/results/baseline-kriv-heldout-hy4-flash-nothinking.md).

| Measure | TypeScript | Kriv v0 |
| --- | ---: | ---: |
| One-try rate | 100.0% (25/25) | 88.0% (22/25) |
| Final pass rate | 100.0% (25/25) | 96.0% (24/25) |
| First draft pass | 88.0% (22/25) | 68.0% (17/25) |
| Mean fix rounds | 0.12 | 0.56 |
| Fix success rate | 100.0% (3/3) | 50.0% (7/14) |

- TypeScript leads on one-try (100.0% vs 88.0%), first draft (88.0% vs 68.0%), mean fix rounds (0.12 vs 0.56), fix success rate (100.0% vs 50.0%) and final pass (100.0% vs 96.0%). The gap is smaller than on dev (dev one-try 96.0% vs 56.0%; 12 points vs 40).
- TypeScript reached both the final-pass and one-try ceilings (25/25; 22 on the first draft and 3 after 1 round). Kriv failed one task at the limit: business-days (3 rounds, 5 checks, final `test-failure`). One run per language on the final revised set; earlier held-out runs were replaced.
- Kriv had 14 rounds in 8 tasks (compile-error-no-fix 9, test-failure 5; 0 fix-class rounds). TypeScript passed all three added tests (two http-list-items 100-page cap tests, one notes-index missing-read test) on the first check. Kriv passed the notes-index test on the first check and http-list-items, including both cap tests, on its final check after 4 compile-error rounds. No-fix mode was not run on the held-out set.
- M5 is complete: the final short report is [m5-report.md](m5-report.md). After M5, the feasibility review found no other safe narrow fix among the top classes; the next work is a non-fix direction or a repeat dev run ([patch-plan.md](progress/patch-plan.md)). TypeScript reached both held-out ceilings, so a harder held-out set or a second model is needed to measure further gains; the no-fix comparison stays dev-only.

## Where to look

- Development workflow, checklists, and templates: [docs/development/README.md](development/README.md)
- Archived plans: [docs/archive/plans/README.md](archive/plans/README.md)
- Kriv v0 spec: [kriv/spec/README.md](../kriv/spec/README.md)
- M1 decisions: [m1-decisions.md](m1-decisions.md)
- M2 decisions: [m2-decisions.md](m2-decisions.md)
- M2 sample: [kriv/examples/sample/app.kriv](../kriv/examples/sample/app.kriv)
- M3 decisions: [m3-decisions.md](m3-decisions.md)
- M3 world example: [kriv/examples/world/app.kriv](../kriv/examples/world/app.kriv)
- M4 decisions: [m4-decisions.md](m4-decisions.md)
- M5 decisions (Kriv dev and held-out task files, baselines, translation notes): [m5-decisions.md](m5-decisions.md)
- M5 final short report: [m5-report.md](m5-report.md)
- Visible no-fix list: [kriv/spec/no-fix.md](../kriv/spec/no-fix.md)
- Harness commands and task format: [bench/README.md](../bench/README.md)
- TypeScript baseline report (same model and setting as Kriv): [baseline-typescript-hy4-flash-nothinking.md](../bench/results/baseline-typescript-hy4-flash-nothinking.md)
- Kriv dev-set baseline report (M5): [baseline-kriv-hy4-flash-nothinking.md](../bench/results/baseline-kriv-hy4-flash-nothinking.md)
- Kriv no-fix comparison report (M5): [baseline-kriv-hy4-flash-nothinking-nofix.md](../bench/results/baseline-kriv-hy4-flash-nothinking-nofix.md)
- Held-out TypeScript report (M5, final revised set, one run per language): [baseline-typescript-heldout-hy4-flash-nothinking.md](../bench/results/baseline-typescript-heldout-hy4-flash-nothinking.md)
- Held-out Kriv report (M5, final revised set, one run per language): [baseline-kriv-heldout-hy4-flash-nothinking.md](../bench/results/baseline-kriv-heldout-hy4-flash-nothinking.md)
- What each report pair is, and which one to use: [bench/results/README.md](../bench/results/README.md)
