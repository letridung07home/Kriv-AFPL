# G5 error values and early exit dev repeat 3 (Kriv v1)

Pre-registered G5 Phase 2 repeat 3; full G5 set active; decision rule: mean final pass >= 80.0% or revert

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g5-results-repeat3-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-02T03:14:46.965Z |
| Collected | 2027-01-02T03:17:54.865Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 88.0% (22/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 92.0% (23/25) | Final solution passes all tests |
| Mean fix rounds | 0.80 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.52 | Mean over tasks that passed |
| Share solved at 0 rounds | 56.0% | Passed on the first draft |
| Share at 2 or more rounds | 12.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 50.0% (10/20) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 18.6 s, median 6.6 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.47 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 16 | 80.0% |
| test-failure | 3 | 15.0% |
| runtime-error | 1 | 5.0% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 14 |
| compile-error-no-fix | 10 |
| test-failure | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix | 5.4 | 5 | 11 | 5 |
| `KRV-E007` | compile-error-no-fix | 3.1 | 8 | 8 | 6 |
| `KRV-T001` | test-failure | 3.0 | 3 | 4 | 3 |
| `KRV-E324` | compile-error-no-fix | 3.0 | 3 | 3 | 3 |
| `KRV-E303` | compile-error-no-fix | 1.6 | 0 | 6 | 5 |
| `KRV-E101` | compile-error-no-fix | 1.3 | 0 | 5 | 4 |
| `KRV-R001` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-E313` | compile-error-no-fix | 0.5 | 0 | 3 | 2 |
| `KRV-E322` | compile-error-no-fix | 0.5 | 0 | 1 | 1 |
| `KRV-E110` | compile-error-no-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:test-failure; 4:runtime-error | FAIL (KRV-E007) | 5 | 82.3 |
| cron-next | time | PASS | 0 | - | PASS | 1 | 13.0 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 4.5 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 8.6 |
| eval-expr | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 14.9 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 6.8 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 6.8 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 3.5 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 159.8 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 5.0 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.4 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 6.8 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 3.2 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 63.3 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 12.1 |
| poker-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E324) | 2 | 17.9 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.6 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.5 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.4 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E324) | 2 | 6.5 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.1 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 2.7 |
| sql-select | pure | PASS | 0 | - | PASS | 1 | 20.0 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.2 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 6.6 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
