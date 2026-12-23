# Kriv no-fix error detail - dev

Show stored no-fix reason plus found and needed in compile feedback; compare with while-diagnostic

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-error-detail-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-23T02:54:54.049Z |
| Collected | 2026-12-23T02:56:53.615Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 76.0% (19/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 88.0% (22/25) | Final solution passes all tests |
| Mean fix rounds | 1.16 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.77 | Mean over tasks that passed |
| Share solved at 0 rounds | 44.0% | Passed on the first draft |
| Share at 2 or more rounds | 24.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 44.8% (13/29) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 16.5 s, median 7.7 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.29 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 27 | 93.1% |
| runtime-error | 1 | 3.4% |
| compile-error-with-fix | 1 | 3.4% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 13 |
| pass | 11 |
| compile-error-with-fix | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 5.7 | 16 | 20 | 11 |
| `KRV-E303` | compile-error-no-fix | 4.8 | 2 | 18 | 9 |
| `KRV-E344` | compile-error-no-fix, compile-error-with-fix | 3.3 | 4 | 7 | 7 |
| `KRV-E313` | compile-error-no-fix | 2.1 | 0 | 10 | 7 |
| `KRV-E101` | compile-error-no-fix | 1.9 | 0 | 11 | 7 |
| `KRV-E317` | compile-error-no-fix | 1.5 | 1 | 5 | 3 |
| `KRV-E324` | compile-error-no-fix | 1.4 | 1 | 5 | 2 |
| `KRV-E319` | compile-error-no-fix, compile-error-with-fix | 1.3 | 1 | 3 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-R003` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-E320` | compile-error-no-fix | 0.6 | 0 | 3 | 1 |
| `KRV-E321` | compile-error-no-fix | 0.6 | 0 | 3 | 1 |
| `KRV-E314` | compile-error-no-fix | 0.5 | 0 | 1 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.4 | 0 | 4 | 1 |
| `KRV-E305` | compile-error-no-fix | 0.4 | 0 | 4 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.4 | 0 | 4 | 1 |
| `KRV-E322` | compile-error-no-fix | 0.4 | 0 | 4 | 1 |
| `KRV-E325` | compile-error-no-fix | 0.4 | 0 | 4 | 1 |
| `KRV-E330` | compile-error-no-fix | 0.4 | 0 | 4 | 1 |
| `KRV-E110` | compile-error-no-fix | 0.3 | 0 | 3 | 1 |
| `KRV-E006` | compile-error-with-fix | 0.3 | 1 | 1 | 1 |
| `KRV-E001` | compile-error-no-fix | 0.2 | 1 | 1 | 1 |
| `KRV-E328` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 4 | 28.4 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 25.0 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 7.7 |
| diff-lines | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:runtime-error | FAIL (KRV-E344) | 5 | 15.7 |
| eval-expr | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E001) | 2 | 29.1 |
| http-create-order | http | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 29.6 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.0 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.4 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 64.0 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 6.0 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 7.1 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 6.9 |
| merge-intervals | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E332) | 2 | 5.0 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-with-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E006) | 5 | 68.9 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 12.4 |
| poker-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 19.0 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.3 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.9 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.0 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 10.1 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 4.4 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 4.9 |
| sql-select | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 32.1 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.9 |
| validate-user | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 12.9 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
