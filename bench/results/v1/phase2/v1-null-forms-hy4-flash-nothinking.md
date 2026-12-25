# v1 Phase 2 dev run 1 (Kriv v1 null-forms, hy4-flash, no thinking)

v1 Phase 2 experiment 4 run 1: null forms (?. ?? ?:), Kriv v1; target KRV-E324, L=1, sequential keep rule; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-v1-null-forms-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-25T03:33:36.721Z |
| Collected | 2026-12-25T03:37:31.085Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 56.0% (14/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 72.0% (18/25) | Final solution passes all tests |
| Mean fix rounds | 1.88 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.06 | Mean over tasks that passed |
| Share solved at 0 rounds | 32.0% | Passed on the first draft |
| Share at 2 or more rounds | 44.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 36.2% (17/47) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 24.4 s, median 9.3 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.65 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 38 | 80.9% |
| test-failure | 7 | 14.9% |
| runtime-error | 1 | 2.1% |
| compile-error-with-fix | 1 | 2.1% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 15 |
| pass | 8 |
| test-failure | 2 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix, compile-error-with-fix | 11.1 | 10 | 25 | 7 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 6.4 | 18 | 24 | 9 |
| `KRV-T001` | test-failure | 6.0 | 6 | 6 | 3 |
| `KRV-E344` | compile-error-no-fix | 5.2 | 8 | 9 | 9 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 5.2 | 1 | 19 | 8 |
| `KRV-E101` | compile-error-no-fix | 3.9 | 0 | 18 | 7 |
| `KRV-E316` | compile-error-no-fix, compile-error-with-fix | 1.7 | 1 | 4 | 2 |
| `KRV-E313` | compile-error-no-fix | 1.3 | 0 | 7 | 3 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-R003` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-T002` | test-failure | 1.0 | 1 | 1 | 1 |
| `KRV-E319` | compile-error-no-fix | 1.0 | 0 | 4 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.4 | 0 | 2 | 2 |
| `KRV-E314` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E312` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E317` | compile-error-no-fix | 0.2 | 0 | 2 | 2 |
| `KRV-E110` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E305` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E307` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E318` | compile-error-with-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E325` | compile-error-with-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 36.4 |
| cron-next | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E344) | 5 | 69.4 |
| csv-line-parse | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 8.8 |
| diff-lines | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E344) | 4 | 12.7 |
| eval-expr | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 12.2 |
| http-create-order | http | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 17.9 |
| http-get-user | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 9.3 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.6 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 66.5 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 5.5 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.2 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 9.8 |
| merge-intervals | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E332) | 2 | 6.0 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-with-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 85.2 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 36.8 |
| poker-eval | pure | PASS | 4 | 1:test-failure; 2:test-failure; 3:test-failure; 4:test-failure | FAIL (KRV-T001) | 5 | 54.9 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.7 |
| read-config | fs | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 19.8 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.1 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 8.5 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 4.5 |
| shortest-path | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 7.9 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 113.9 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 3.3 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 6.8 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
