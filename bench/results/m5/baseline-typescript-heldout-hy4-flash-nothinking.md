# Kriv M0 baseline report - heldout

## Run

| Field | Value |
| --- | --- |
| Run ID | typescript-heldout-hy4-flash-nothinking |
| Suite | heldout (25 tasks) |
| Language baseline | TypeScript (Node.js 24, tsc strict) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-22T17:23:36.411Z |
| Collected | 2026-12-22T17:24:37.360Z |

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
| Wall-clock per task | mean 5.4 s, median 4.8 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 1.83 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| test-failure | 3 | 100.0% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 22 |
| test-failure | 3 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `test:assertion` | test-failure | 3.0 | 3 | 3 | 3 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| alarm-clock | time | PASS | 0 | - | PASS | 1 | 5.3 |
| balanced-brackets | pure | PASS | 0 | - | PASS | 1 | 4.1 |
| base-convert | pure | PASS | 0 | - | PASS | 1 | 4.9 |
| business-days | pure | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 18.4 |
| business-hours | time | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 9.5 |
| caesar-cipher | pure | PASS | 0 | - | PASS | 1 | 3.4 |
| countdown-timer | time | PASS | 0 | - | PASS | 1 | 4.2 |
| deadline-queue | time | PASS | 0 | - | PASS | 1 | 3.5 |
| duration-format | pure | PASS | 0 | - | PASS | 1 | 3.3 |
| edit-distance | pure | PASS | 0 | - | PASS | 1 | 3.3 |
| game-of-life | pure | PASS | 0 | - | PASS | 1 | 4.8 |
| http-health-check | http | PASS | 0 | - | PASS | 1 | 3.9 |
| http-list-items | http | PASS | 0 | - | PASS | 1 | 4.2 |
| idle-sessions | time | PASS | 0 | - | PASS | 1 | 4.8 |
| luhn-validate | pure | PASS | 0 | - | PASS | 1 | 3.8 |
| matrix-rotate | pure | PASS | 0 | - | PASS | 1 | 3.8 |
| notes-index | fs | PASS | 0 | - | PASS | 1 | 3.8 |
| query-parse | pure | PASS | 0 | - | PASS | 1 | 5.3 |
| random-password | random | PASS | 0 | - | PASS | 1 | 5.2 |
| template-render | pure | PASS | 0 | - | PASS | 1 | 5.1 |
| token-bucket | time | PASS | 0 | - | PASS | 1 | 4.7 |
| topological-sort | pure | PASS | 0 | - | PASS | 1 | 6.1 |
| version-compare | pure | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 8.2 |
| word-count-file | fs | PASS | 0 | - | PASS | 1 | 5.4 |
| word-wrap | pure | PASS | 0 | - | PASS | 1 | 4.8 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **TypeScript baseline:** the compiler errors carry no structured fix, so compile errors are `compile-error-no-fix`; the `compile-error-with-fix` cause is reserved for Kriv runs.
