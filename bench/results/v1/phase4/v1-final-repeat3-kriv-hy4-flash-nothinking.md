# v1 Phase 4 dev gate repeat 3 (Kriv v1, hy4-flash, no thinking)

v1 Phase 4 final dev gate repeat 3: Kriv v1 rules with no accepted feature delta (v1 files equal v0 rules); fixed setting hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; final gates: mean one-try >= 76.0%, mean final pass >= 96.0%; held-out v2 only if dev gates pass

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-v1-final-repeat3-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-25T16:05:31.674Z |
| Collected | 2026-12-25T16:08:01.117Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 64.0% (16/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 88.0% (22/25) | Final solution passes all tests |
| Mean fix rounds | 1.40 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.09 | Mean over tasks that passed |
| Share solved at 0 rounds | 32.0% | Passed on the first draft |
| Share at 2 or more rounds | 36.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 48.6% (17/35) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 18.3 s, median 9.1 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.66 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 29 | 82.9% |
| test-failure | 4 | 11.4% |
| runtime-error | 2 | 5.7% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 16 |
| pass | 8 |
| test-failure | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E344` | compile-error-no-fix | 6.5 | 9 | 10 | 10 |
| `KRV-E007` | compile-error-no-fix | 5.5 | 12 | 16 | 8 |
| `KRV-T001` | test-failure | 4.0 | 4 | 4 | 3 |
| `KRV-E324` | compile-error-no-fix | 2.8 | 3 | 8 | 2 |
| `KRV-E303` | compile-error-no-fix | 2.1 | 0 | 10 | 6 |
| `KRV-E101` | compile-error-no-fix | 1.8 | 0 | 10 | 3 |
| `KRV-E319` | compile-error-no-fix | 1.8 | 3 | 7 | 2 |
| `KRV-E313` | compile-error-no-fix | 1.7 | 0 | 8 | 4 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-R001` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-R003` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-E317` | compile-error-no-fix | 1.0 | 0 | 5 | 3 |
| `KRV-E305` | compile-error-no-fix | 0.8 | 0 | 6 | 2 |
| `KRV-E323` | compile-error-no-fix | 0.7 | 0 | 4 | 2 |
| `KRV-E315` | compile-error-no-fix | 0.6 | 0 | 4 | 1 |
| `KRV-E001` | compile-error-no-fix | 0.5 | 1 | 1 | 1 |
| `KRV-E302` | compile-error-no-fix | 0.5 | 0 | 3 | 1 |
| `KRV-E321` | compile-error-no-fix | 0.5 | 0 | 3 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.5 | 0 | 3 | 3 |
| `KRV-E325` | compile-error-no-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.3 | 0 | 2 | 2 |
| `KRV-E336` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E312` | compile-error-no-fix | 0.1 | 0 | 2 | 2 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 32.9 |
| cron-next | time | PASS | 2 | 1:compile-error-no-fix; 2:runtime-error | FAIL (KRV-E344) | 3 | 41.3 |
| csv-line-parse | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 9.1 |
| diff-lines | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E344) | 4 | 12.3 |
| eval-expr | pure | PASS | 3 | 1:compile-error-no-fix; 2:test-failure; 3:test-failure | FAIL (KRV-E344) | 4 | 41.7 |
| http-create-order | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.9 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.6 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.1 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 79.2 |
| ledger-engine | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E324) | 4 | 16.8 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 3.5 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 6.5 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 6.9 |
| mini-interpreter | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E344) | 4 | 55.0 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 26.7 |
| poker-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 16.0 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.4 |
| read-config | fs | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 5 | 14.1 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.5 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 10.1 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 3.9 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 6.3 |
| sql-select | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E001) | 2 | 45.9 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.4 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 5.9 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
