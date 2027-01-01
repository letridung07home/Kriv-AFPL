# G2 functions and closures dev repeat 1 (Kriv v1, hy4-flash, no thinking)

G2 functions and closures Phase 2 dev repeat 1: function types, lambdas, closures, needs with function values, comparison rules, and List.sort_by/map/filter/fold in Kriv v1; fixed setting hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; growth gate: mean final pass >= 80.0% (20/25) over three repeats and every stable-pass failure has a found cause and a fix; flat one-try does not block; task notes for seeded-shuffle and retry-backoff still say no first-class functions or closures, and notes for json-patch-apply and shortest-path still say from is reserved

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g2-functions-repeat1-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-01T14:30:15.554Z |
| Collected | 2027-01-01T14:33:30.806Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 68.0% (17/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 84.0% (21/25) | Final solution passes all tests |
| Mean fix rounds | 1.16 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.71 | Mean over tasks that passed |
| Share solved at 0 rounds | 56.0% | Passed on the first draft |
| Share at 2 or more rounds | 32.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 37.9% (11/29) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 25.1 s, median 8.8 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.85 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 26 | 89.7% |
| test-failure | 1 | 3.4% |
| compile-error-with-fix | 1 | 3.4% |
| runtime-error | 1 | 3.4% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 14 |
| compile-error-no-fix | 10 |
| compile-error-with-fix | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix | 8.0 | 6 | 20 | 7 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 4.4 | 15 | 20 | 9 |
| `KRV-E319` | compile-error-no-fix | 3.0 | 2 | 7 | 4 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 2.9 | 0 | 17 | 7 |
| `KRV-E101` | compile-error-no-fix | 2.6 | 0 | 13 | 5 |
| `KRV-E324` | compile-error-no-fix | 1.5 | 3 | 5 | 2 |
| `KRV-R001` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-T001` | test-failure | 1.0 | 1 | 1 | 1 |
| `KRV-E310` | compile-error-no-fix, compile-error-with-fix | 0.9 | 0 | 4 | 3 |
| `KRV-E313` | compile-error-no-fix | 0.8 | 0 | 5 | 2 |
| `KRV-E328` | compile-error-no-fix | 0.7 | 0 | 2 | 1 |
| `KRV-E317` | compile-error-no-fix | 0.4 | 0 | 2 | 2 |
| `KRV-E315` | compile-error-no-fix | 0.3 | 1 | 1 | 1 |
| `KRV-E110` | compile-error-no-fix | 0.3 | 0 | 3 | 1 |
| `KRV-E312` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E323` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E318` | compile-error-with-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E325` | compile-error-with-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E322` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 5 | 48.8 |
| cron-next | time | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 69.9 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 5.9 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 9.8 |
| eval-expr | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 17.0 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 6.0 |
| http-get-user | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E350) | 3 | 11.0 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 4.0 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 154.5 |
| ledger-engine | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E324) | 3 | 23.0 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 8.8 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 13.2 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 8.7 |
| mini-interpreter | pure | PASS | 4 | 1:compile-error-with-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 72.6 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 46.4 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 14.4 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 4.1 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.9 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.8 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 4.6 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.7 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 3.5 |
| sql-select | pure | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E007) | 5 | 75.0 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 3.3 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 8.1 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
