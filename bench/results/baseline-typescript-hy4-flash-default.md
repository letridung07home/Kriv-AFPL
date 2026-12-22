# TypeScript baseline on the dev set (TypeScript, Hy4 Flash)

Model-matched TypeScript dev-set baseline for M5. 25 dev tasks, TypeScript task files, fresh message history per task, 4 fix rounds (5 checks).

Model: `hy4-flash` via the project hosted endpoint, default reasoning settings (`KRIV_BENCH_REASONING_EFFORT` unset), concurrency 4. Same model, endpoint, reasoning settings, tools, prompt structure, reference-in-context, and metrics as `baseline-kriv` (`kriv-dev-hy4-flash`).

Protocol: tools `list_files`, `read_file`, `write_file` (under `src/` only), and `run_check`. TypeScript compile errors carry no structured fix, so `compile-error-with-fix` is reserved for Kriv. TypeScript checks use tsc 5.9 (`strict`, `erasableSyntaxOnly`, `verbatimModuleSyntax`) and `node --test` on Node.js 24.

## Run

| Field | Value |
| --- | --- |
| Run ID | typescript-dev-hy4-flash |
| Suite | dev (25 tasks) |
| Language baseline | TypeScript (Node.js 24, tsc strict) |
| Agent | openai-compatible (hy4-flash) |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-22T14:15:57.678Z |
| Collected | 2026-12-22T14:18:56.003Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 100.0% (25/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 100.0% (25/25) | Final solution passes all tests |
| Mean fix rounds | 0.00 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.00 | Mean over tasks that passed |
| Share solved at 0 rounds | 100.0% | Passed on the first draft |
| Share at 2 or more rounds | 0.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | n/a | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 16.9 s, median 7.8 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 1.64 s | Compile plus test time inside logged checks |

> Ceiling note: no fix rounds were applied because every task passed its first check. This run gives no error classes and cannot set the target yet. Add harder tasks or run a model that makes mistakes in a fresh context.

## Rounds by cause

No fix rounds were applied.

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 25 |

## Error classes that cost the most rounds

No error classes cost any rounds.

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 0 | - | PASS | 1 | 30.6 |
| cron-next | time | PASS | 0 | - | PASS | 1 | 35.4 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 6.7 |
| diff-lines | pure | PASS | 0 | - | PASS | 1 | 7.1 |
| eval-expr | pure | PASS | 0 | - | PASS | 1 | 14.6 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 7.0 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 5.9 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 6.0 |
| json-patch-apply | pure | PASS | 0 | - | PASS | 1 | 55.8 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 13.3 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 11.9 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 9.7 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 5.4 |
| mini-interpreter | pure | PASS | 0 | - | PASS | 1 | 49.6 |
| next-birthday | time | PASS | 0 | - | PASS | 1 | 23.5 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 16.5 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 5.3 |
| read-config | fs | PASS | 0 | - | PASS | 1 | 7.8 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 6.8 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 8.6 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 3.5 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 6.1 |
| sql-select | pure | PASS | 0 | - | PASS | 1 | 72.7 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 5.8 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 6.0 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **TypeScript baseline:** the compiler errors carry no structured fix, so compile errors are `compile-error-no-fix`; the `compile-error-with-fix` cause is reserved for Kriv runs.
