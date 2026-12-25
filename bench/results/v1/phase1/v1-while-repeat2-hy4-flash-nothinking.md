# v1 Phase 1 dev run 2 (Kriv v1 while, hy4-flash, no thinking)

v1 Phase 1 experiment 1 repeat 2: while loops, Kriv v1; target KRV-E344, L=1, sequential keep rule; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-v1-while-repeat2-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-25T01:41:01.438Z |
| Collected | 2026-12-25T01:43:08.151Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 68.0% (17/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 92.0% (23/25) | Final solution passes all tests |
| Mean fix rounds | 1.20 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.00 | Mean over tasks that passed |
| Share solved at 0 rounds | 32.0% | Passed on the first draft |
| Share at 2 or more rounds | 32.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 56.7% (17/30) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 15.6 s, median 7.1 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.53 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 23 | 76.7% |
| runtime-error | 4 | 13.3% |
| compile-error-with-fix | 3 | 10.0% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 12 |
| pass | 8 |
| compile-error-with-fix | 3 |
| runtime-error | 2 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 5.4 | 17 | 21 | 10 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 4.7 | 2 | 16 | 8 |
| `KRV-E313` | compile-error-no-fix | 3.1 | 0 | 16 | 6 |
| `KRV-E319` | compile-error-no-fix, compile-error-with-fix | 2.6 | 1 | 5 | 4 |
| `KRV-E324` | compile-error-no-fix | 2.2 | 2 | 8 | 3 |
| `KRV-R001` | runtime-error | 2.0 | 2 | 2 | 2 |
| `KRV-E101` | compile-error-no-fix, compile-error-with-fix | 1.9 | 0 | 12 | 6 |
| `KRV-R003` | runtime-error | 1.5 | 2 | 2 | 2 |
| `KRV-E316` | compile-error-no-fix | 1.3 | 1 | 2 | 2 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E317` | compile-error-no-fix | 0.8 | 1 | 3 | 2 |
| `KRV-E318` | compile-error-with-fix | 0.6 | 0 | 2 | 2 |
| `KRV-E325` | compile-error-with-fix | 0.6 | 0 | 2 | 2 |
| `KRV-T001` | runtime-error | 0.5 | 0 | 1 | 1 |
| `KRV-E110` | compile-error-no-fix | 0.4 | 0 | 3 | 1 |
| `KRV-E320` | compile-error-no-fix | 0.3 | 0 | 4 | 1 |
| `KRV-E315` | compile-error-no-fix | 0.3 | 0 | 3 | 2 |
| `KRV-E205` | compile-error-with-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E001` | compile-error-no-fix | 0.2 | 1 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E001) | 4 | 45.0 |
| cron-next | time | PASS | 2 | 1:compile-error-no-fix; 2:runtime-error | FAIL (KRV-E317) | 3 | 30.5 |
| csv-line-parse | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E303) | 2 | 5.8 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.1 |
| eval-expr | pure | PASS | 2 | 1:compile-error-with-fix; 2:runtime-error | FAIL (KRV-E007) | 3 | 28.0 |
| http-create-order | http | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 17.9 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.5 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.1 |
| json-patch-apply | pure | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 5 | 46.4 |
| ledger-engine | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E324) | 3 | 14.9 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.2 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E319) | 2 | 7.0 |
| merge-intervals | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E332) | 2 | 4.5 |
| mini-interpreter | pure | PASS | 2 | 1:compile-error-with-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 34.6 |
| next-birthday | time | PASS | 1 | 1:compile-error-with-fix | FAIL (KRV-E007) | 2 | 24.9 |
| poker-eval | pure | PASS | 1 | 1:runtime-error | FAIL (KRV-R003) | 2 | 27.5 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.2 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.5 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.8 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 7.9 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 3.5 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 3.7 |
| sql-select | pure | PASS | 1 | 1:runtime-error | FAIL (KRV-R001) | 2 | 37.0 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.9 |
| validate-user | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 4 | 17.9 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
