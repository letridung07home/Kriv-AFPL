# TypeScript baseline on the dev set (TypeScript, Hy4 Flash, no thinking)

TypeScript dev-set baseline for M5, with one model and one fixed reasoning setting for all M5 reports. 25 dev tasks, TypeScript task files, fresh message history per task, 4 fix rounds (5 checks).

Model: `hy4-flash` via the project hosted endpoint, `reasoning_effort=none` (thinking off), concurrency 4. Same model, endpoint, reasoning effort, tools, prompt structure, reference-in-context, and metrics as `baseline-kriv-hy4-flash-nothinking` (`kriv-dev-hy4-flash-nothinking`).

Protocol: tools `list_files`, `read_file`, `write_file` (under `src/` only), and `run_check`. TypeScript compile errors carry no structured fix, so `compile-error-with-fix` is reserved for Kriv. TypeScript checks use tsc 5.9 (`strict`, `erasableSyntaxOnly`, `verbatimModuleSyntax`) and `node --test` on Node.js 24.

## Run

| Field | Value |
| --- | --- |
| Run ID | typescript-dev-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | TypeScript (Node.js 24, tsc strict) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-22T14:59:23.618Z |
| Collected | 2026-12-22T15:01:09.716Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 96.0% (24/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 96.0% (24/25) | Final solution passes all tests |
| Mean fix rounds | 0.32 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.17 | Mean over tasks that passed |
| Share solved at 0 rounds | 80.0% | Passed on the first draft |
| Share at 2 or more rounds | 4.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 50.0% (4/8) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 9.4 s, median 4.5 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 1.59 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| test-failure | 7 | 87.5% |
| compile-error-no-fix | 1 | 12.5% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 20 |
| test-failure | 4 |
| compile-error-no-fix | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `test:assertion` | test-failure | 7.0 | 7 | 8 | 4 |
| `TS2554` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 18.2 |
| cron-next | time | PASS | 0 | - | PASS | 1 | 8.0 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 6.6 |
| diff-lines | pure | PASS | 0 | - | PASS | 1 | 6.9 |
| eval-expr | pure | PASS | 0 | - | PASS | 1 | 7.0 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 4.7 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 4.5 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 4.1 |
| json-patch-apply | pure | FAIL | 4 | 1:test-failure; 2:test-failure; 3:test-failure; 4:test-failure | FAIL (test:assertion) | 5 | 65.1 |
| ledger-engine | pure | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 10.7 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.0 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 4.5 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 3.5 |
| mini-interpreter | pure | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 22.6 |
| next-birthday | time | PASS | 0 | - | PASS | 1 | 4.6 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 8.3 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 3.6 |
| read-config | fs | PASS | 0 | - | PASS | 1 | 4.3 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.3 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 4.3 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 3.8 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 3.9 |
| sql-select | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (TS2554) | 2 | 20.7 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 3.1 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 3.9 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **TypeScript baseline:** the compiler errors carry no structured fix, so compile errors are `compile-error-no-fix`; the `compile-error-with-fix` cause is reserved for Kriv runs.
