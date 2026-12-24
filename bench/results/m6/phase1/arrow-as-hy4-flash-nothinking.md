# M6 Phase 1 experiment 1 (arrow functions and as casts)

M6 Phase 1 experiment 1: KRV-E346 arrow functions and KRV-E347 as casts, no fix class; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; compare E007 and new class costs with Phase 0 repeat baseline

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-arrow-as-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-23T22:04:24.274Z |
| Collected | 2026-12-23T22:07:20.748Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 64.0% (16/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 88.0% (22/25) | Final solution passes all tests |
| Mean fix rounds | 1.28 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.91 | Mean over tasks that passed |
| Share solved at 0 rounds | 44.0% | Passed on the first draft |
| Share at 2 or more rounds | 36.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 40.6% (13/32) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 19.3 s, median 8.4 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.71 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 26 | 81.3% |
| test-failure | 5 | 15.6% |
| runtime-error | 1 | 3.1% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 14 |
| pass | 11 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-T001` | runtime-error, test-failure | 4.8 | 5 | 7 | 4 |
| `KRV-E344` | compile-error-no-fix | 4.2 | 7 | 7 | 7 |
| `KRV-E007` | compile-error-no-fix | 3.6 | 7 | 11 | 9 |
| `KRV-E324` | compile-error-no-fix | 2.9 | 3 | 6 | 3 |
| `KRV-E303` | compile-error-no-fix | 2.8 | 0 | 10 | 7 |
| `KRV-E313` | compile-error-no-fix | 1.8 | 0 | 8 | 6 |
| `KRV-E319` | compile-error-no-fix | 1.7 | 1 | 6 | 3 |
| `KRV-E315` | compile-error-no-fix | 1.6 | 1 | 3 | 2 |
| `KRV-E347` | compile-error-no-fix | 1.3 | 1 | 2 | 2 |
| `KRV-E101` | compile-error-no-fix | 1.3 | 0 | 5 | 4 |
| `KRV-E001` | compile-error-no-fix | 1.2 | 4 | 5 | 1 |
| `KRV-E317` | compile-error-no-fix | 1.2 | 0 | 4 | 2 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-T002` | runtime-error, test-failure | 0.8 | 0 | 3 | 1 |
| `KRV-E325` | compile-error-no-fix | 0.7 | 1 | 2 | 1 |
| `KRV-E346` | compile-error-no-fix | 0.5 | 0 | 2 | 2 |
| `KRV-R001` | runtime-error | 0.3 | 1 | 1 | 1 |
| `KRV-E330` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E001) | 5 | 38.5 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 21.1 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 8.4 |
| diff-lines | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E344) | 3 | 10.0 |
| eval-expr | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E344) | 3 | 17.6 |
| http-create-order | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 8.3 |
| http-get-user | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 8.4 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.1 |
| json-patch-apply | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:test-failure; 4:test-failure | FAIL (KRV-E344) | 5 | 97.0 |
| ledger-engine | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E324) | 5 | 21.5 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 3.8 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 6.3 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 7.5 |
| mini-interpreter | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:test-failure | FAIL (KRV-E344) | 4 | 75.5 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 13.6 |
| poker-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 17.3 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.6 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.1 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.9 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 10.0 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 3.6 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 6.1 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error; 4:test-failure | FAIL (KRV-E344) | 5 | 85.1 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 3.3 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 6.4 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
