# G5 error values and early exit dev repeat 1 (Kriv v1)

Pre-registered G5 Phase 2 repeat 1; full G5 set active; decision rule: mean final pass >= 80.0% or revert

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g5-results-repeat1-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-02T03:06:25.432Z |
| Collected | 2027-01-02T03:10:23.980Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 80.0% (20/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 84.0% (21/25) | Final solution passes all tests |
| Mean fix rounds | 0.96 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.38 | Mean over tasks that passed |
| Share solved at 0 rounds | 60.0% | Passed on the first draft |
| Share at 2 or more rounds | 20.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 29.2% (7/24) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 21.9 s, median 6.1 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.50 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 19 | 79.2% |
| test-failure | 4 | 16.7% |
| compile-error-with-fix | 1 | 4.2% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 15 |
| compile-error-no-fix | 8 |
| compile-error-with-fix | 1 |
| test-failure | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix, compile-error-with-fix | 5.5 | 7 | 15 | 6 |
| `KRV-T001` | test-failure | 4.0 | 4 | 5 | 3 |
| `KRV-E007` | compile-error-no-fix | 3.4 | 9 | 9 | 5 |
| `KRV-E319` | compile-error-no-fix | 2.1 | 1 | 7 | 3 |
| `KRV-E303` | compile-error-no-fix | 1.7 | 0 | 6 | 4 |
| `KRV-E101` | compile-error-no-fix | 1.4 | 0 | 5 | 3 |
| `KRV-E314` | compile-error-no-fix | 1.3 | 1 | 2 | 2 |
| `KRV-E324` | compile-error-no-fix | 1.3 | 1 | 2 | 2 |
| `KRV-E307` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E328` | compile-error-no-fix | 0.7 | 0 | 3 | 2 |
| `KRV-E316` | compile-error-no-fix | 0.5 | 0 | 2 | 1 |
| `KRV-E205` | compile-error-with-fix | 0.5 | 0 | 1 | 1 |
| `KRV-E313` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E315` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 59.6 |
| cron-next | time | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:test-failure | FAIL (KRV-E007) | 4 | 43.9 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 4.7 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 8.2 |
| eval-expr | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E324) | 2 | 13.6 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 6.1 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 3.5 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 3.5 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E350) | 5 | 212.6 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 5.0 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.7 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-with-fix | FAIL (KRV-E350) | 2 | 10.3 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 3.7 |
| mini-interpreter | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 25.3 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 29.5 |
| poker-eval | pure | FAIL | 4 | 1:compile-error-no-fix; 2:test-failure; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E307) | 5 | 54.6 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.9 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.1 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 4.2 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 4.6 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.8 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 4.5 |
| sql-select | pure | PASS | 0 | - | PASS | 1 | 19.8 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 4.1 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 8.7 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
