# Kriv while diagnostic experiment - dev

KRIV-E344 while no-fix diagnostic with loop recovery; keep check against the M5 baseline

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-while-diagnostic-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-22T20:59:55.302Z |
| Collected | 2026-12-22T21:01:56.880Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 60.0% (15/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 96.0% (24/25) | Final solution passes all tests |
| Mean fix rounds | 1.36 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.29 | Mean over tasks that passed |
| Share solved at 0 rounds | 32.0% | Passed on the first draft |
| Share at 2 or more rounds | 40.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 55.9% (19/34) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 15.2 s, median 9.6 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 1.17 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 28 | 82.4% |
| test-failure | 3 | 8.8% |
| runtime-error | 2 | 5.9% |
| compile-error-with-fix | 1 | 2.9% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 16 |
| pass | 8 |
| runtime-error | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E007` | compile-error-no-fix | 4.7 | 11 | 15 | 11 |
| `KRV-E324` | compile-error-no-fix | 4.4 | 4 | 8 | 5 |
| `KRV-E344` | compile-error-no-fix | 4.1 | 8 | 9 | 9 |
| `KRV-E303` | compile-error-no-fix | 3.1 | 1 | 10 | 8 |
| `KRV-T001` | test-failure | 3.0 | 3 | 3 | 3 |
| `KRV-E319` | compile-error-no-fix | 2.7 | 1 | 7 | 3 |
| `KRV-E101` | compile-error-no-fix | 1.6 | 0 | 8 | 6 |
| `KRV-E313` | compile-error-no-fix | 1.5 | 0 | 6 | 5 |
| `KRV-R003` | runtime-error | 1.5 | 2 | 2 | 2 |
| `KRV-E316` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E317` | compile-error-no-fix, compile-error-with-fix | 0.8 | 0 | 4 | 4 |
| `KRV-E305` | compile-error-no-fix, compile-error-with-fix | 0.8 | 1 | 7 | 2 |
| `KRV-E301` | compile-error-no-fix, compile-error-with-fix | 0.7 | 0 | 6 | 2 |
| `KRV-E323` | compile-error-no-fix, compile-error-with-fix | 0.6 | 0 | 5 | 1 |
| `KRV-E328` | compile-error-no-fix, compile-error-with-fix | 0.6 | 0 | 5 | 1 |
| `KRV-T003` | runtime-error | 0.5 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.4 | 0 | 3 | 2 |
| `KRV-E110` | compile-error-no-fix | 0.2 | 0 | 2 | 1 |
| `KRV-E302` | compile-error-no-fix | 0.2 | 0 | 2 | 1 |
| `KRV-E306` | compile-error-with-fix | 0.2 | 1 | 2 | 1 |
| `KRV-E320` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E321` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E322` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E007) | 4 | 29.5 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 16.3 |
| csv-line-parse | pure | PASS | 2 | 1:runtime-error; 2:test-failure | FAIL (KRV-R003) | 3 | 13.7 |
| diff-lines | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E344) | 3 | 9.2 |
| eval-expr | pure | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-with-fix; 3:compile-error-no-fix | FAIL (KRV-E344) | 5 | 33.0 |
| http-create-order | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.7 |
| http-get-user | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 7.6 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.4 |
| json-patch-apply | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E344) | 5 | 68.8 |
| ledger-engine | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E324) | 4 | 14.6 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.2 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 9.6 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 8.0 |
| mini-interpreter | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E344) | 4 | 45.0 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 10.9 |
| poker-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 23.1 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.5 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.6 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.1 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 9.6 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 3.9 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 5.8 |
| sql-select | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 28.7 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.8 |
| validate-user | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 4 | 13.2 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
