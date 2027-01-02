# G4 numbers and text dev repeat 3 (Kriv v1)

Pre-registered G4 numbers and text Phase 2 dev repeat 3: Kriv v1 mode with kept G1, G2, G3 sets plus full G4 set active (Float, math helpers, character and text helpers, Json.Float, [Float] sort), fix patches offered. Decision rule: growth gate; pass bar mean final pass at or above 76.0% (G3 baseline low end) and each stable-pass failure needs a found cause and a fix.

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g4-numbers-text-repeat3-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-01T23:36:21.033Z |
| Collected | 2027-01-01T23:38:20.962Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 68.0% (17/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 80.0% (20/25) | Final solution passes all tests |
| Mean fix rounds | 1.24 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.55 | Mean over tasks that passed |
| Share solved at 0 rounds | 48.0% | Passed on the first draft |
| Share at 2 or more rounds | 32.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 38.7% (12/31) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 16.2 s, median 7.3 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.29 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 29 | 93.5% |
| test-failure | 1 | 3.2% |
| compile-error-with-fix | 1 | 3.2% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 12 |
| pass | 12 |
| compile-error-with-fix | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix, compile-error-with-fix | 9.6 | 10 | 25 | 7 |
| `KRV-E007` | compile-error-no-fix | 4.9 | 13 | 14 | 9 |
| `KRV-E324` | compile-error-no-fix | 3.8 | 4 | 5 | 4 |
| `KRV-E101` | compile-error-no-fix | 2.8 | 0 | 9 | 6 |
| `KRV-E328` | compile-error-no-fix | 2.4 | 0 | 6 | 2 |
| `KRV-E319` | compile-error-no-fix | 1.8 | 1 | 5 | 4 |
| `KRV-E303` | compile-error-no-fix | 1.6 | 0 | 6 | 5 |
| `KRV-E315` | compile-error-no-fix | 1.0 | 2 | 3 | 2 |
| `KRV-T001` | test-failure | 1.0 | 1 | 2 | 1 |
| `KRV-E313` | compile-error-no-fix | 0.7 | 0 | 3 | 2 |
| `KRV-E205` | compile-error-with-fix | 0.5 | 0 | 1 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.3 | 0 | 2 | 2 |
| `KRV-E312` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E110` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E305` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E317` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 35.8 |
| cron-next | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 39.0 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 3.3 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.5 |
| eval-expr | pure | PASS | 0 | - | PASS | 1 | 7.3 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 4.3 |
| http-get-user | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E350) | 3 | 7.6 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 1.7 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E350) | 5 | 73.9 |
| ledger-engine | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E324) | 3 | 13.4 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.6 |
| lru-ttl-cache | time | PASS | 2 | 1:compile-error-with-fix; 2:compile-error-no-fix | FAIL (KRV-E350) | 3 | 9.1 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 3.3 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 70.5 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 28.4 |
| poker-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 27.1 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 1.9 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 10.4 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.3 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E324) | 2 | 6.6 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.0 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 2.6 |
| sql-select | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 31.5 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.7 |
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
