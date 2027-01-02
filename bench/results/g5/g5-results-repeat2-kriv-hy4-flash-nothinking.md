# G5 error values and early exit dev repeat 2 (Kriv v1)

Pre-registered G5 Phase 2 repeat 2; full G5 set active; decision rule: mean final pass >= 80.0% or revert

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g5-results-repeat2-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-02T03:11:12.688Z |
| Collected | 2027-01-02T03:14:02.766Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 76.0% (19/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 84.0% (21/25) | Final solution passes all tests |
| Mean fix rounds | 1.12 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.57 | Mean over tasks that passed |
| Share solved at 0 rounds | 52.0% | Passed on the first draft |
| Share at 2 or more rounds | 24.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 46.4% (13/28) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 17.5 s, median 7.4 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.37 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 25 | 89.3% |
| test-failure | 2 | 7.1% |
| compile-error-with-fix | 1 | 3.6% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 13 |
| compile-error-no-fix | 10 |
| compile-error-with-fix | 1 |
| test-failure | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix, compile-error-with-fix | 9.4 | 9 | 21 | 7 |
| `KRV-E324` | compile-error-no-fix | 4.0 | 4 | 4 | 4 |
| `KRV-E007` | compile-error-no-fix | 3.8 | 11 | 11 | 7 |
| `KRV-T001` | test-failure | 2.0 | 2 | 3 | 3 |
| `KRV-E303` | compile-error-no-fix | 1.5 | 0 | 6 | 3 |
| `KRV-E101` | compile-error-no-fix | 1.4 | 0 | 5 | 4 |
| `KRV-E328` | compile-error-no-fix | 1.3 | 0 | 4 | 1 |
| `KRV-E314` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E307` | compile-error-no-fix | 0.7 | 1 | 2 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.6 | 0 | 3 | 3 |
| `KRV-E313` | compile-error-no-fix | 0.5 | 0 | 3 | 2 |
| `KRV-E205` | compile-error-with-fix | 0.5 | 0 | 1 | 1 |
| `KRV-E316` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E110` | compile-error-no-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E312` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E305` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 50.7 |
| cron-next | time | PASS | 0 | - | PASS | 1 | 9.9 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 3.6 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.7 |
| eval-expr | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E324) | 2 | 12.5 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 4.3 |
| http-get-user | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E350) | 3 | 14.4 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.4 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 64.2 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 4.5 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.1 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-with-fix | FAIL (KRV-E350) | 2 | 9.6 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 3.5 |
| mini-interpreter | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 60.8 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 30.3 |
| poker-eval | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 39.6 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.7 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.6 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.3 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E324) | 2 | 7.7 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.7 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 3.2 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E350) | 5 | 78.8 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 3.3 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 7.4 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
