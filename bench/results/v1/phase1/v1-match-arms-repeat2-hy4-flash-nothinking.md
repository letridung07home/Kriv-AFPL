# v1 Phase 1 dev run 2 (Kriv v1 match arms, hy4-flash, no thinking)

v1 Phase 1 experiment 2 repeat 2: bare statement match arms, Kriv v1; target KRV-E007 statement-arm messages, L=1, sequential keep rule; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-v1-match-arms-repeat2-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-25T02:15:18.155Z |
| Collected | 2026-12-25T02:18:49.055Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 68.0% (17/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 88.0% (22/25) | Final solution passes all tests |
| Mean fix rounds | 1.32 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.05 | Mean over tasks that passed |
| Share solved at 0 rounds | 40.0% | Passed on the first draft |
| Share at 2 or more rounds | 32.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 48.5% (16/33) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 24.2 s, median 8.1 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.71 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 21 | 63.6% |
| test-failure | 6 | 18.2% |
| runtime-error | 4 | 12.1% |
| compile-error-with-fix | 2 | 6.1% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 13 |
| pass | 10 |
| test-failure | 2 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E344` | compile-error-no-fix, compile-error-with-fix | 7.3 | 8 | 11 | 10 |
| `KRV-T001` | test-failure | 4.0 | 4 | 4 | 3 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 3.3 | 9 | 15 | 6 |
| `KRV-R001` | runtime-error | 3.0 | 3 | 3 | 2 |
| `KRV-E319` | compile-error-no-fix | 2.2 | 2 | 10 | 4 |
| `KRV-T003` | test-failure | 2.0 | 2 | 2 | 1 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 1.9 | 0 | 10 | 4 |
| `KRV-E321` | compile-error-no-fix, compile-error-with-fix | 1.1 | 0 | 5 | 2 |
| `KRV-E324` | compile-error-no-fix | 1.0 | 2 | 2 | 2 |
| `KRV-R003` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-E325` | compile-error-no-fix, compile-error-with-fix | 1.0 | 0 | 5 | 3 |
| `KRV-E305` | compile-error-no-fix, compile-error-with-fix | 1.0 | 0 | 5 | 1 |
| `KRV-E101` | compile-error-no-fix | 0.9 | 0 | 7 | 4 |
| `KRV-E317` | compile-error-no-fix | 0.8 | 0 | 3 | 3 |
| `KRV-E313` | compile-error-no-fix | 0.7 | 0 | 6 | 3 |
| `KRV-E320` | compile-error-no-fix | 0.6 | 1 | 2 | 1 |
| `KRV-E110` | compile-error-no-fix | 0.3 | 0 | 3 | 1 |
| `KRV-E306` | compile-error-with-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E323` | compile-error-no-fix | 0.2 | 0 | 2 | 2 |
| `KRV-E318` | compile-error-with-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E302` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E001` | compile-error-no-fix | 0.1 | 1 | 1 | 1 |
| `KRV-E322` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error; 4:runtime-error | FAIL (KRV-E007) | 5 | 119.7 |
| cron-next | time | PASS | 3 | 1:compile-error-no-fix; 2:test-failure; 3:test-failure | FAIL (KRV-E344) | 4 | 65.6 |
| csv-line-parse | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 8.6 |
| diff-lines | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E344) | 4 | 14.0 |
| eval-expr | pure | PASS | 4 | 1:compile-error-no-fix; 2:test-failure; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E344) | 5 | 52.3 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 5.9 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 3.8 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.3 |
| json-patch-apply | pure | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E001) | 5 | 64.2 |
| ledger-engine | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E324) | 2 | 11.5 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.6 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 7.7 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 7.4 |
| mini-interpreter | pure | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-with-fix; 3:compile-error-no-fix | FAIL (KRV-E344) | 5 | 59.5 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-with-fix | FAIL (KRV-E007) | 5 | 30.0 |
| poker-eval | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 23.5 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.3 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.0 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.9 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 11.5 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 4.2 |
| shortest-path | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 8.1 |
| sql-select | pure | PASS | 2 | 1:compile-error-no-fix; 2:runtime-error | FAIL (KRV-E344) | 3 | 78.8 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.3 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 7.1 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
