# G3 generics, interfaces, and type aliases dev repeat 3 (Kriv v1, hy4-flash, no thinking)

G3 generics, interfaces, and type aliases Phase 2 dev repeat: user generic types and functions, generic interfaces and bounds, and type aliases in Kriv v1; fixed setting hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; growth gate: mean final pass >= 76.0% (19/25) over three repeats and every stable-pass failure has a found cause and a fix; flat one-try does not block; task notes for json-patch-apply and shortest-path still say from is reserved, notes for seeded-shuffle and retry-backoff still say Kriv has no first-class functions or closures, and dev task interface parameters still translate to needs capabilities

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g3-generics-repeat3-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-01T19:13:47.734Z |
| Collected | 2027-01-01T19:22:18.741Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 68.0% (17/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 76.0% (19/25) | Final solution passes all tests |
| Mean fix rounds | 1.28 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.42 | Mean over tasks that passed |
| Share solved at 0 rounds | 56.0% | Passed on the first draft |
| Share at 2 or more rounds | 32.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 28.1% (9/32) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 17.7 s, median 6.3 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.39 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 27 | 84.4% |
| compile-error-with-fix | 3 | 9.4% |
| test-failure | 2 | 6.3% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 14 |
| compile-error-no-fix | 9 |
| compile-error-with-fix | 2 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix | 6.2 | 8 | 20 | 6 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 6.0 | 17 | 17 | 9 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 3.4 | 0 | 14 | 7 |
| `KRV-E328` | compile-error-no-fix | 2.2 | 0 | 6 | 2 |
| `KRV-T001` | test-failure | 2.0 | 2 | 3 | 2 |
| `KRV-E315` | compile-error-no-fix, compile-error-with-fix | 1.8 | 1 | 6 | 4 |
| `KRV-E324` | compile-error-no-fix | 1.7 | 1 | 4 | 3 |
| `KRV-E316` | compile-error-no-fix | 1.6 | 1 | 4 | 4 |
| `KRV-E101` | compile-error-no-fix, compile-error-with-fix | 1.4 | 0 | 7 | 4 |
| `KRV-E319` | compile-error-no-fix | 1.1 | 0 | 5 | 2 |
| `KRV-E205` | compile-error-with-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E314` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E317` | compile-error-no-fix | 0.6 | 0 | 2 | 2 |
| `KRV-E305` | compile-error-no-fix, compile-error-with-fix | 0.5 | 0 | 3 | 2 |
| `KRV-E313` | compile-error-no-fix | 0.4 | 0 | 2 | 1 |
| `KRV-E318` | compile-error-with-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E325` | compile-error-with-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E310` | compile-error-no-fix, compile-error-with-fix | 0.3 | 0 | 2 | 2 |
| `KRV-E301` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E307` | compile-error-with-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E323` | compile-error-with-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 40.1 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 18.5 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 3.7 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.7 |
| eval-expr | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 36.0 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 4.1 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 3.2 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.1 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 56.1 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 5.0 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 3.9 |
| lru-ttl-cache | time | PASS | 2 | 1:compile-error-with-fix; 2:test-failure | FAIL (KRV-E205) | 3 | 11.1 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 3.6 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-with-fix; 2:compile-error-with-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 74.8 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 31.6 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 17.5 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.2 |
| read-config | fs | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 4 | 11.8 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.6 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 9.1 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.2 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 2.7 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 85.5 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.3 |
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
