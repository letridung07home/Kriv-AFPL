# M6 Phase 0 dev repeat 2 (TypeScript, hy4-flash, no thinking)

M6 Phase 0 repeat baseline; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered

## Run

| Field | Value |
| --- | --- |
| Run ID | typescript-dev-repeat2-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | TypeScript (Node.js 24, tsc strict) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-23T18:54:36.995Z |
| Collected | 2026-12-23T18:55:56.751Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 88.0% (22/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 96.0% (24/25) | Final solution passes all tests |
| Mean fix rounds | 0.36 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.21 | Mean over tasks that passed |
| Share solved at 0 rounds | 84.0% | Passed on the first draft |
| Share at 2 or more rounds | 12.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 33.3% (3/9) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 8.2 s, median 3.9 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 1.34 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| test-failure | 9 | 100.0% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 21 |
| test-failure | 4 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `test:assertion` | test-failure | 9.0 | 9 | 10 | 4 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:test-failure; 2:test-failure; 3:test-failure; 4:test-failure | FAIL (test:assertion) | 5 | 37.0 |
| cron-next | time | PASS | 0 | - | PASS | 1 | 6.8 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 3.5 |
| diff-lines | pure | PASS | 0 | - | PASS | 1 | 3.9 |
| eval-expr | pure | PASS | 0 | - | PASS | 1 | 6.7 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 4.6 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 4.5 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 3.8 |
| json-patch-apply | pure | PASS | 2 | 1:test-failure; 2:test-failure | FAIL (test:assertion) | 3 | 34.8 |
| ledger-engine | pure | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 9.7 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 3.5 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 3.6 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 3.2 |
| mini-interpreter | pure | PASS | 2 | 1:test-failure; 2:test-failure | FAIL (test:assertion) | 3 | 28.8 |
| next-birthday | time | PASS | 0 | - | PASS | 1 | 3.9 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 8.4 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 3.0 |
| read-config | fs | PASS | 0 | - | PASS | 1 | 4.4 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.5 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 3.8 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.5 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 3.2 |
| sql-select | pure | PASS | 0 | - | PASS | 1 | 11.2 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.9 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 3.4 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **TypeScript baseline:** the compiler errors carry no structured fix, so compile errors are `compile-error-no-fix`; the `compile-error-with-fix` cause is reserved for Kriv runs.
