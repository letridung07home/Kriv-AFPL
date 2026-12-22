# Kriv stage plan — visual guide

Kriv is a new language for AI agents. Its main goal is a high **one-try rate**: the agent writes code that passes the tests with 0 or 1 fix rounds.

This page shows the six stages from measuring the problem to the first real number. The full plan is in [core-plan.md](core-plan.md).

## The road: M0 to M5

```mermaid
flowchart TB
    classDef done fill:#dcfce7,stroke:#16a34a,stroke-width:2px,color:#14532d;
    classDef next fill:#dbeafe,stroke:#2563eb,stroke-width:2px,color:#1e3a8a;
    classDef later fill:#f3f4f6,stroke:#9ca3af,color:#374151;

    M0["M0 · Measure first<br/>Build the test bed and the TypeScript baseline<br/>Run 25 tasks with an AI agent<br/>DONE · one-try rate 76.0%"]:::done
    M1["M1 · Freeze the v0 spec<br/>Write the short reference, the error list,<br/>and 10 broken programs with repairs<br/>DONE · reference 1,882 tokens · 10 repairs"]:::done
    M2["M2 · Walking skeleton<br/>First Rust compiler and runtime; pure code first<br/>Errors come out as data<br/>One sample program builds and passes tests<br/>A broken program is fixed by one patch<br/>DONE · 4 tests · 10 repairs"]:::done
    M3["M3 · World and fake tests<br/>Add time, random, network, and files<br/>Test mode links fake providers only<br/>Same result twice and in reverse order<br/>NEXT"]:::next
    M4["M4 · Fix coverage<br/>Take top error classes from M0 and real runs<br/>Add a fix test for each; keep the no-fix list short"]:::later
    M5["M5 · First real number<br/>Run the held-out set, the TypeScript baseline,<br/>and the no-fix comparison<br/>Publish a short report"]:::later

    M0 --> M1 --> M2 --> M3 --> M4 --> M5
```

Green = done. Blue = next. Gray = later.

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

- A **fix round** is one corrective action after a failed check: an edit to solution code, or a run of `kriv fix`.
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
| **M1 — Freeze the v0 spec** | Decide exactly what Kriv v0 looks like. | A reference within the 2,000-token budget, the error list for the top error classes from M0, and 10 broken programs with their repairs. | Syntax, core types, memory model, error model, modules, and the first stdlib names are settled. | Done |
| **M2 — Walking skeleton** | Build the first Rust compiler and runtime, pure code first. | `kriv check`, `fix`, `fmt`, `test`, `build`, `run`, and `spec`; C output and the runtime library; errors come out as data. | One sample program becomes a native binary and passes its tests; a broken version is repaired by one patch. | Done |
| **M3 — World and fake tests** | Add the real world, and fake providers for tests. | Capabilities such as `time`, `random`, `http`, `net`, and `fs`; real runtime for run and build, fake runtime for test. | The same test gives the same result twice and in reverse order; a network call with no fake route fails with the method and URL. | Next |
| **M4 — Fix coverage** | Make the top error classes from M0 and from real runs easier for the agent to repair. | A fix test for each top error class, and a short, visible no-fix list. | Every error class has a tested fix or a visible no-fix label with a reason (plan decision 4). | Later |
| **M5 — First real number** | Measure Kriv itself for the first time. | A run of the held-out set, the TypeScript baseline, and the no-fix comparison, plus a short report. | The report is published, and the next step is picked from the data. | Later |

## M0 in numbers

The hosted baseline ran on 25 tasks with a fresh chat per task. Model: `nvidia/nemotron-3.5-lightning:free`. Limit: 4 fix rounds per task.

| Measure | Result |
| --- | ---: |
| One-try rate (0 or 1 fix rounds) | 76.0% (19/25) |
| Final pass rate | 80.0% (20/25) |
| Mean fix rounds | 1.00 |
| Median fix rounds | 0.00 |
| Pass on the first draft (0 rounds) | 52.0% (13/25) |
| Needed 2 or more rounds | 20.0% (5/25) |
| Fix success rate | 32.0% (8/25) |

Why the agent had to edit (25 fix rounds in total):

| Cause | Rounds | Share |
| --- | ---: | ---: |
| Compile error, no fix (`compile-error-no-fix`) | 13 | 52% |
| Failed test (`test-failure`) | 10 | 40% |
| Runtime error (`runtime-error`) | 2 | 8% |

- Top error class: `test:assertion` (round cost 10.5). Next: `TS2345` (1.7) and `runtime:Error` (1.5).
- Five tasks failed at the limit: chess-move-validator, cron-next, json-patch-apply, mini-interpreter, and sql-select.
- The dev set did not hit a ceiling, so it was not made harder. M1 is done; M2 is next.

## M1 in numbers

The v0 spec is frozen in [kriv/spec/](../kriv/spec/README.md). Full decisions: [m1-decisions.md](m1-decisions.md).

| Measure | Result |
| --- | ---: |
| Reference size | 1,882 `cl100k_base` tokens (1,886 `o200k_base`), 6,668 characters, 1,094 words |
| CI token gate (`ceil(chars / 3.4)`) | 1,962 ≤ 2,000 budget |
| Keywords in the reference | 24, each listed once |
| Error catalog | 81 codes: 66 compile (11 `fix`, 55 `no-fix` with reasons), 9 runtime, 6 test |
| M0 error classes mapped | 20 of 20; 3 classes removed by design, new fixes cover `.length`, missing import name, String+Int, nullable condition |
| Stdlib signatures | 53 one-line signatures with rules |
| Broken programs with repairs | 10 fixtures; 10 patches, 12 edits; verified by `node kriv/spec/verify.mjs` |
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
| Generated lists | `kriv spec` prints the reference plus 53 stdlib signatures and 81 error codes from compiler tables |
| Scope | pure language; world calls check and stop at build with the M3 message |

## Where to look

- Kriv v0 spec: [kriv/spec/README.md](../kriv/spec/README.md)
- M1 decisions: [m1-decisions.md](m1-decisions.md)
- M2 decisions: [m2-decisions.md](m2-decisions.md)
- M2 sample: [kriv/examples/sample/app.kriv](../kriv/examples/sample/app.kriv)
- Harness commands and task format: [bench/README.md](../bench/README.md)
- Hosted baseline report: [baseline-typescript-fresh.md](../bench/results/baseline-typescript-fresh.md)
- Why there are three report pairs, and which one to use: [bench/results/README.md](../bench/results/README.md)
- Provisional subagent baseline (history): [baseline-typescript.md](../bench/results/baseline-typescript.md)
