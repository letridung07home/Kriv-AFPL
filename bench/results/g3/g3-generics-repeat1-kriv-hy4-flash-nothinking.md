# G3 generics, interfaces, and type aliases dev repeat 1 (Kriv v1, hy4-flash, no thinking)

G3 generics, interfaces, and type aliases Phase 2 dev repeat: user generic types and functions, generic interfaces and bounds, and type aliases in Kriv v1; fixed setting hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; growth gate: mean final pass >= 76.0% (19/25) over three repeats and every stable-pass failure has a found cause and a fix; flat one-try does not block; task notes for json-patch-apply and shortest-path still say from is reserved, notes for seeded-shuffle and retry-backoff still say Kriv has no first-class functions or closures, and dev task interface parameters still translate to needs capabilities

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g3-generics-repeat1-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-01T19:13:47.742Z |
| Collected | 2027-01-01T19:22:02.031Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 72.0% (18/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 88.0% (22/25) | Final solution passes all tests |
| Mean fix rounds | 1.16 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.77 | Mean over tasks that passed |
| Share solved at 0 rounds | 48.0% | Passed on the first draft |
| Share at 2 or more rounds | 28.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 51.7% (15/29) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 17.3 s, median 6.0 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.45 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 23 | 79.3% |
| compile-error-with-fix | 3 | 10.3% |
| test-failure | 3 | 10.3% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 12 |
| compile-error-no-fix | 9 |
| compile-error-with-fix | 3 |
| test-failure | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix, compile-error-with-fix | 7.7 | 5 | 20 | 6 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 4.5 | 15 | 16 | 10 |
| `KRV-T001` | test-failure | 3.0 | 3 | 3 | 3 |
| `KRV-E303` | compile-error-no-fix | 2.7 | 0 | 11 | 7 |
| `KRV-E319` | compile-error-no-fix | 2.3 | 3 | 5 | 5 |
| `KRV-E328` | compile-error-no-fix, compile-error-with-fix | 1.7 | 0 | 5 | 2 |
| `KRV-E317` | compile-error-no-fix | 1.3 | 1 | 5 | 3 |
| `KRV-E101` | compile-error-no-fix | 1.3 | 0 | 7 | 4 |
| `KRV-E205` | compile-error-with-fix | 1.0 | 1 | 2 | 2 |
| `KRV-E313` | compile-error-no-fix | 0.7 | 0 | 5 | 4 |
| `KRV-E318` | compile-error-with-fix | 0.5 | 0 | 2 | 2 |
| `KRV-E325` | compile-error-with-fix | 0.5 | 0 | 2 | 2 |
| `KRV-E316` | compile-error-no-fix | 0.4 | 0 | 2 | 2 |
| `KRV-E110` | compile-error-no-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E322` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E314` | compile-error-no-fix | 0.2 | 1 | 1 | 1 |
| `KRV-E324` | compile-error-no-fix | 0.2 | 0 | 2 | 1 |
| `KRV-E320` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 37.7 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 19.2 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 3.4 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.3 |
| eval-expr | pure | PASS | 2 | 1:compile-error-with-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 18.9 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 4.3 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 3.8 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 1.8 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 66.1 |
| ledger-engine | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E319) | 2 | 9.5 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.0 |
| lru-ttl-cache | time | PASS | 2 | 1:compile-error-with-fix; 2:test-failure | FAIL (KRV-E205) | 3 | 10.1 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 3.5 |
| mini-interpreter | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 67.0 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 25.1 |
| poker-eval | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 19.7 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.3 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.5 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.9 |
| rle-codec | pure | PASS | 1 | 1:compile-error-with-fix | FAIL (KRV-E007) | 2 | 7.2 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.4 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 2.7 |
| sql-select | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 4 | 100.9 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 3.1 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 6.0 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
