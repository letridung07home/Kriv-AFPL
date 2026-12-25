# v1 Phase 1 dev run 2 (Kriv v1 from name, hy4-flash, no thinking)

v1 Phase 1 experiment 3 repeat 2: from as field, parameter, local, binding, or struct-literal name, Kriv v1; target KRV-E007 from-name messages, L=1, sequential keep rule; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-v1-from-name-repeat2-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-25T02:29:11.935Z |
| Collected | 2026-12-25T02:31:31.233Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 60.0% (15/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 88.0% (22/25) | Final solution passes all tests |
| Mean fix rounds | 1.44 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.09 | Mean over tasks that passed |
| Share solved at 0 rounds | 28.0% | Passed on the first draft |
| Share at 2 or more rounds | 40.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 50.0% (18/36) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 17.8 s, median 9.0 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.78 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 27 | 75.0% |
| test-failure | 5 | 13.9% |
| runtime-error | 2 | 5.6% |
| compile-error-with-fix | 2 | 5.6% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 15 |
| pass | 7 |
| test-failure | 2 |
| compile-error-with-fix | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E344` | compile-error-no-fix, compile-error-with-fix | 7.0 | 9 | 10 | 10 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 6.8 | 12 | 17 | 9 |
| `KRV-T001` | test-failure | 5.0 | 5 | 6 | 4 |
| `KRV-E324` | compile-error-no-fix, compile-error-with-fix | 3.0 | 4 | 5 | 2 |
| `KRV-E303` | compile-error-no-fix | 2.5 | 0 | 8 | 5 |
| `KRV-E313` | compile-error-no-fix, compile-error-with-fix | 1.6 | 0 | 7 | 5 |
| `KRV-E319` | compile-error-no-fix | 1.3 | 0 | 3 | 2 |
| `KRV-E101` | compile-error-no-fix, compile-error-with-fix | 1.2 | 0 | 5 | 4 |
| `KRV-E314` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-R003` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-E315` | compile-error-no-fix, compile-error-with-fix | 0.7 | 0 | 3 | 2 |
| `KRV-E320` | compile-error-no-fix | 0.7 | 1 | 2 | 1 |
| `KRV-E321` | compile-error-no-fix | 0.7 | 0 | 2 | 1 |
| `KRV-R001` | runtime-error | 0.5 | 1 | 1 | 1 |
| `KRV-T002` | runtime-error | 0.5 | 0 | 1 | 1 |
| `KRV-E317` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E318` | compile-error-with-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E322` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E325` | compile-error-with-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E006` | compile-error-with-fix | 0.1 | 1 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E344) | 3 | 30.0 |
| cron-next | time | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E344) | 3 | 31.5 |
| csv-line-parse | pure | PASS | 2 | 1:test-failure; 2:test-failure | FAIL (KRV-T001) | 3 | 14.0 |
| diff-lines | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E344) | 4 | 13.2 |
| eval-expr | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-with-fix | FAIL (KRV-E344) | 3 | 19.1 |
| http-create-order | http | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 18.6 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.6 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.1 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-with-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E006) | 5 | 95.2 |
| ledger-engine | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E324) | 4 | 17.1 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.2 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 7.2 |
| merge-intervals | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E332) | 2 | 5.5 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 60.2 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 14.0 |
| poker-eval | pure | PASS | 2 | 1:compile-error-no-fix; 2:runtime-error | FAIL (KRV-E344) | 3 | 27.2 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 3.0 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.9 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.2 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 9.0 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 3.9 |
| shortest-path | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 8.0 |
| sql-select | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 37.6 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.6 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 6.3 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
