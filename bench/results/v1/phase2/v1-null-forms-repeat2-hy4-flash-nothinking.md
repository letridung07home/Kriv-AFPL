# v1 Phase 2 dev run 2 (Kriv v1 null-forms, hy4-flash, no thinking)

v1 Phase 2 experiment 4 run 2: null forms (?. ?? ?:), Kriv v1; target KRV-E324, L=1, sequential keep rule; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-v1-null-forms-repeat2-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-25T03:46:38.511Z |
| Collected | 2026-12-25T03:51:25.699Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 48.0% (12/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 76.0% (19/25) | Final solution passes all tests |
| Mean fix rounds | 1.68 | Mean applied fix rounds over all tasks |
| Median fix rounds | 2.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.05 | Mean over tasks that passed |
| Share solved at 0 rounds | 32.0% | Passed on the first draft |
| Share at 2 or more rounds | 52.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 42.9% (18/42) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 22.4 s, median 9.7 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.72 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 36 | 85.7% |
| runtime-error | 4 | 9.5% |
| test-failure | 2 | 4.8% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 16 |
| pass | 8 |
| test-failure | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix | 9.3 | 6 | 20 | 7 |
| `KRV-E007` | compile-error-no-fix | 6.1 | 17 | 22 | 11 |
| `KRV-E303` | compile-error-no-fix | 4.7 | 1 | 19 | 9 |
| `KRV-E344` | compile-error-no-fix | 3.1 | 6 | 6 | 6 |
| `KRV-T001` | runtime-error, test-failure | 2.5 | 3 | 5 | 3 |
| `KRV-R001` | runtime-error | 2.5 | 2 | 6 | 2 |
| `KRV-E317` | compile-error-no-fix | 2.1 | 1 | 5 | 3 |
| `KRV-E313` | compile-error-no-fix | 2.0 | 0 | 10 | 4 |
| `KRV-E101` | compile-error-no-fix | 1.9 | 0 | 11 | 5 |
| `KRV-E319` | compile-error-no-fix | 1.5 | 2 | 3 | 2 |
| `KRV-E324` | compile-error-no-fix | 1.3 | 1 | 3 | 2 |
| `KRV-E316` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-R003` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-E110` | compile-error-no-fix | 0.6 | 0 | 4 | 2 |
| `KRV-E310` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E312` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E320` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E321` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E330` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E333` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E007) | 5 | 34.9 |
| cron-next | time | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 4 | 30.2 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 8.3 |
| diff-lines | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E344) | 4 | 12.9 |
| eval-expr | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E344) | 3 | 19.2 |
| http-create-order | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 11.0 |
| http-get-user | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 8.5 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.2 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 100.2 |
| ledger-engine | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E319) | 2 | 8.7 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.0 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 9.7 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 8.2 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 72.5 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 26.4 |
| poker-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 16.9 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.5 |
| read-config | fs | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 5 | 12.7 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.1 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 7.2 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 4.7 |
| shortest-path | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 7.1 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error; 4:runtime-error | FAIL (KRV-E344) | 5 | 132.7 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.6 |
| validate-user | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E316) | 3 | 13.7 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
