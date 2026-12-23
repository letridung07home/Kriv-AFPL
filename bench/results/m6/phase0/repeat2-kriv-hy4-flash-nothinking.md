# M6 Phase 0 dev repeat 2 (Kriv, hy4-flash, no thinking)

M6 Phase 0 repeat baseline; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-repeat2-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-23T18:46:09.255Z |
| Collected | 2026-12-23T18:49:29.290Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 64.0% (16/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 92.0% (23/25) | Final solution passes all tests |
| Mean fix rounds | 1.48 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.26 | Mean over tasks that passed |
| Share solved at 0 rounds | 36.0% | Passed on the first draft |
| Share at 2 or more rounds | 36.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 48.6% (18/37) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 19.7 s, median 9.7 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.44 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 30 | 81.1% |
| runtime-error | 3 | 8.1% |
| compile-error-with-fix | 3 | 8.1% |
| test-failure | 1 | 2.7% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 15 |
| pass | 9 |
| compile-error-with-fix | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 5.5 | 14 | 18 | 10 |
| `KRV-E324` | compile-error-no-fix | 4.7 | 3 | 9 | 4 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 3.8 | 1 | 15 | 8 |
| `KRV-E344` | compile-error-no-fix | 3.8 | 5 | 8 | 8 |
| `KRV-E319` | compile-error-no-fix | 3.5 | 4 | 6 | 4 |
| `KRV-E313` | compile-error-no-fix, compile-error-with-fix | 2.4 | 0 | 11 | 7 |
| `KRV-R003` | runtime-error | 2.0 | 2 | 2 | 2 |
| `KRV-E317` | compile-error-no-fix | 1.9 | 1 | 4 | 2 |
| `KRV-E101` | compile-error-no-fix, compile-error-with-fix | 1.7 | 0 | 9 | 6 |
| `KRV-E316` | compile-error-no-fix | 1.3 | 1 | 2 | 2 |
| `KRV-E314` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-T001` | test-failure | 1.0 | 1 | 1 | 1 |
| `KRV-E001` | compile-error-no-fix | 0.6 | 2 | 2 | 2 |
| `KRV-E315` | compile-error-no-fix, compile-error-with-fix | 0.5 | 0 | 3 | 1 |
| `KRV-R001` | runtime-error | 0.5 | 1 | 2 | 1 |
| `KRV-T002` | runtime-error | 0.5 | 0 | 2 | 1 |
| `KRV-E205` | compile-error-with-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E318` | compile-error-with-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E325` | compile-error-with-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.3 | 0 | 2 | 2 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E001) | 4 | 40.4 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 21.1 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 8.2 |
| diff-lines | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E344) | 4 | 12.1 |
| eval-expr | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E001) | 2 | 12.2 |
| http-create-order | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.4 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.8 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 1.9 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 81.2 |
| ledger-engine | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E324) | 4 | 17.4 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.1 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E319) | 2 | 9.7 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 8.4 |
| mini-interpreter | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-with-fix; 3:compile-error-no-fix; 4:runtime-error | FAIL (KRV-E344) | 5 | 53.5 |
| next-birthday | time | PASS | 4 | 1:compile-error-with-fix; 2:compile-error-with-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 34.7 |
| poker-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 17.0 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.2 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.2 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.4 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 9.9 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 4.0 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 4.9 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:runtime-error | FAIL (KRV-E344) | 5 | 108.0 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.5 |
| validate-user | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 4 | 16.5 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
