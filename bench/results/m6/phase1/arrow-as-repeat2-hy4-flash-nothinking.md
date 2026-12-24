# M6 Phase 1 experiment 1 repeat 2 (arrow functions and as casts)

M6 Phase 1 experiment 1 repeat: KRV-E346 arrow functions and KRV-E347 as casts, no fix class; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; second independent run against Phase 0 repeat baseline

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-arrow-as-repeat2-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-23T22:08:37.591Z |
| Collected | 2026-12-23T22:11:34.968Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 64.0% (16/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 80.0% (20/25) | Final solution passes all tests |
| Mean fix rounds | 1.28 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.70 | Mean over tasks that passed |
| Share solved at 0 rounds | 44.0% | Passed on the first draft |
| Share at 2 or more rounds | 36.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 31.3% (10/32) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 17.7 s, median 7.0 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.75 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 24 | 75.0% |
| test-failure | 5 | 15.6% |
| runtime-error | 3 | 9.4% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 13 |
| pass | 11 |
| runtime-error | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-T001` | runtime-error, test-failure | 5.5 | 5 | 11 | 5 |
| `KRV-E007` | compile-error-no-fix | 5.2 | 10 | 16 | 9 |
| `KRV-E344` | compile-error-no-fix | 2.8 | 5 | 7 | 7 |
| `KRV-E303` | compile-error-no-fix | 2.5 | 0 | 11 | 6 |
| `KRV-E313` | compile-error-no-fix | 2.4 | 0 | 10 | 5 |
| `KRV-E001` | compile-error-no-fix | 2.3 | 5 | 5 | 2 |
| `KRV-R003` | runtime-error | 1.5 | 2 | 3 | 3 |
| `KRV-E101` | compile-error-no-fix | 1.4 | 0 | 8 | 4 |
| `KRV-E327` | compile-error-no-fix | 1.3 | 1 | 2 | 2 |
| `KRV-E317` | compile-error-no-fix | 1.3 | 0 | 4 | 2 |
| `KRV-E316` | compile-error-no-fix | 1.3 | 1 | 2 | 2 |
| `KRV-E319` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-R001` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-E324` | compile-error-no-fix | 0.4 | 0 | 2 | 2 |
| `KRV-E323` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E305` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E347` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E001) | 5 | 44.6 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 21.4 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 6.2 |
| diff-lines | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E344) | 3 | 8.9 |
| eval-expr | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E001) | 2 | 11.4 |
| http-create-order | http | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 16.1 |
| http-get-user | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 8.3 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.1 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:test-failure; 4:test-failure | FAIL (KRV-E344) | 5 | 59.4 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 5.0 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 3.8 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E319) | 2 | 9.2 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 7.0 |
| mini-interpreter | pure | PASS | 3 | 1:compile-error-no-fix; 2:runtime-error; 3:test-failure | FAIL (KRV-E344) | 4 | 60.9 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 12.1 |
| poker-eval | pure | FAIL | 2 | 1:runtime-error; 2:test-failure | FAIL (KRV-R003) | 5 | 40.5 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.0 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.0 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.7 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 6.4 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 3.4 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 7.0 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:runtime-error | FAIL (KRV-E344) | 5 | 87.8 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.5 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 6.5 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
