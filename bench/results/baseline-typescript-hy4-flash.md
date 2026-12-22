# Kriv M0 TypeScript baseline (Hy4 Flash, thinking high)

Alternative exploratory baseline with Hy4 Flash thinking enabled (default effort high). Not the official baseline.

## Run

| Field | Value |
| --- | --- |
| Run ID | hy4-full |
| Suite | dev (25 tasks) |
| Language baseline | TypeScript (Node.js 24, tsc strict) |
| Agent | openai-compatible (hy4-flash) |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-21T19:15:27.825Z |
| Collected | 2026-12-21T19:18:41.351Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 100.0% (25/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 100.0% (25/25) | Final solution passes all tests |
| Mean fix rounds | 0.12 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.12 | Mean over tasks that passed |
| Share solved at 0 rounds | 88.0% | Passed on the first draft |
| Share at 2 or more rounds | 0.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 100.0% (3/3) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 17.5 s, median 5.9 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.80 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| test-failure | 2 | 66.7% |
| compile-error-no-fix | 1 | 33.3% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 22 |
| test-failure | 2 |
| compile-error-no-fix | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `test:assertion` | test-failure | 2.0 | 2 | 2 | 2 |
| `TS18047` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 0 | - | PASS | 1 | 31.7 |
| cron-next | time | PASS | 0 | - | PASS | 1 | 29.9 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 5.9 |
| diff-lines | pure | PASS | 0 | - | PASS | 1 | 5.0 |
| eval-expr | pure | PASS | 0 | - | PASS | 1 | 19.0 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 5.2 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 4.7 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 4.9 |
| json-patch-apply | pure | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 95.1 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 11.0 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 7.7 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 5.9 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 4.4 |
| mini-interpreter | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (TS18047) | 2 | 73.8 |
| next-birthday | time | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 10.9 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 14.8 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 4.8 |
| read-config | fs | PASS | 0 | - | PASS | 1 | 5.3 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 5.2 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 7.9 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.6 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 4.8 |
| sql-select | pure | PASS | 0 | - | PASS | 1 | 67.7 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 4.8 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 5.0 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **TypeScript baseline:** the compiler errors carry no structured fix, so compile errors are `compile-error-no-fix`; the `compile-error-with-fix` cause is reserved for Kriv runs.
