# Kriv M0 baseline report - TypeScript (dev set v1)

First dev set run. All 25 tasks passed the first check. No fix rounds and no error classes. The dev set was too easy; 6 tasks were replaced before the final baseline.

## Run

| Field | Value |
| --- | --- |
| Run ID | baseline-ts-2026-12-21 |
| Suite | dev (25 tasks) |
| Language baseline | TypeScript (Node.js 24, tsc strict) |
| Agent | freebuff-subagent |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-21T04:12:06.446Z |
| Collected | 2026-12-21T04:28:46.637Z |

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
| Wall-clock per task | mean 42.3 s, median 36.2 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 1.20 s | Compile plus test time inside logged checks |

## Rounds by cause

No fix rounds were applied.

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 25 |

## Error classes that cost the most rounds

No error classes were seen.

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| canonical-json | pure | PASS | 0 | - | PASS | 1 | 32.2 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 34.0 |
| eval-expr | pure | PASS | 0 | - | PASS | 1 | 77.9 |
| even-square-sum | pure | PASS | 0 | - | PASS | 1 | 28.8 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 55.9 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 32.7 |
| inventory-lines | pure | PASS | 0 | - | PASS | 1 | 30.3 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 36.2 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 49.3 |
| luhn-valid | pure | PASS | 0 | - | PASS | 1 | 77.7 |
| matrix-transpose | pure | PASS | 0 | - | PASS | 1 | 26.3 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 32.8 |
| next-birthday | time | PASS | 0 | - | PASS | 1 | 43.0 |
| parse-duration | pure | PASS | 0 | - | PASS | 1 | 54.0 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 28.8 |
| read-config | fs | PASS | 0 | - | PASS | 1 | 34.8 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 26.1 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 57.2 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 36.6 |
| semver-compare | pure | PASS | 0 | - | PASS | 1 | 37.8 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 57.1 |
| team-report | pure | PASS | 0 | - | PASS | 1 | 33.8 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 37.9 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 64.3 |
| word-count | pure | PASS | 0 | - | PASS | 1 | 33.0 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **TypeScript baseline:** the compiler errors carry no structured fix, so compile errors are `compile-error-no-fix`; the `compile-error-with-fix` cause is reserved for Kriv runs.
