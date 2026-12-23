# M6 Phase 0 dev repeat 1 (Kriv, hy4-flash, no thinking)

M6 Phase 0 repeat baseline; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-repeat1-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-23T18:43:22.454Z |
| Collected | 2026-12-23T18:46:09.158Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 60.0% (15/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 88.0% (22/25) | Final solution passes all tests |
| Mean fix rounds | 1.28 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.91 | Mean over tasks that passed |
| Share solved at 0 rounds | 36.0% | Passed on the first draft |
| Share at 2 or more rounds | 40.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 50.0% (16/32) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 19.0 s, median 8.6 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.39 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 25 | 78.1% |
| test-failure | 5 | 15.6% |
| runtime-error | 1 | 3.1% |
| compile-error-with-fix | 1 | 3.1% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 15 |
| pass | 9 |
| test-failure | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-T001` | test-failure | 5.0 | 5 | 6 | 4 |
| `KRV-E344` | compile-error-no-fix | 4.7 | 7 | 9 | 7 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 4.5 | 11 | 14 | 10 |
| `KRV-E303` | compile-error-no-fix | 4.3 | 2 | 13 | 7 |
| `KRV-E319` | compile-error-no-fix | 3.3 | 3 | 5 | 3 |
| `KRV-E313` | compile-error-no-fix | 2.0 | 0 | 9 | 6 |
| `KRV-E101` | compile-error-no-fix | 1.6 | 0 | 8 | 5 |
| `KRV-E324` | compile-error-no-fix | 1.3 | 1 | 2 | 2 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-R001` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-E317` | compile-error-no-fix | 0.8 | 0 | 2 | 2 |
| `KRV-E325` | compile-error-no-fix, compile-error-with-fix | 0.6 | 0 | 3 | 2 |
| `KRV-E326` | compile-error-no-fix | 0.5 | 0 | 1 | 1 |
| `KRV-E336` | compile-error-no-fix | 0.4 | 0 | 3 | 1 |
| `KRV-E001` | compile-error-no-fix | 0.3 | 1 | 1 | 1 |
| `KRV-E318` | compile-error-with-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E323` | compile-error-no-fix | 0.3 | 0 | 2 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 2 | 1:compile-error-no-fix; 2:runtime-error | FAIL (KRV-E007) | 3 | 40.2 |
| cron-next | time | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E344) | 3 | 24.6 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 7.9 |
| diff-lines | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E344) | 3 | 9.3 |
| eval-expr | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-with-fix | FAIL (KRV-E344) | 3 | 17.9 |
| http-create-order | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.9 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.0 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.5 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E344) | 5 | 82.1 |
| ledger-engine | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E324) | 2 | 9.5 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.4 |
| lru-ttl-cache | time | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E319) | 3 | 13.0 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 8.6 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E001) | 5 | 75.9 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 13.6 |
| poker-eval | pure | PASS | 2 | 1:test-failure; 2:test-failure | FAIL (KRV-T001) | 3 | 27.7 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.6 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.5 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.9 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 11.3 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 4.9 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 6.9 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 79.3 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 3.5 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 7.0 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
