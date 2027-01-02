# G4 numbers and text dev repeat 1 (Kriv v1)

Pre-registered G4 numbers and text Phase 2 dev repeat 1: Kriv v1 mode with kept G1, G2, G3 sets plus full G4 set active (Float, math helpers, character and text helpers, Json.Float, [Float] sort), fix patches offered. Decision rule: growth gate; pass bar mean final pass at or above 76.0% (G3 baseline low end) and each stable-pass failure needs a found cause and a fix.

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g4-numbers-text-repeat1-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-01T23:30:12.101Z |
| Collected | 2027-01-01T23:32:50.138Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 64.0% (16/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 84.0% (21/25) | Final solution passes all tests |
| Mean fix rounds | 1.32 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.81 | Mean over tasks that passed |
| Share solved at 0 rounds | 44.0% | Passed on the first draft |
| Share at 2 or more rounds | 36.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 48.5% (16/33) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 20.6 s, median 12.0 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.40 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 26 | 78.8% |
| test-failure | 4 | 12.1% |
| runtime-error | 2 | 6.1% |
| compile-error-with-fix | 1 | 3.0% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 11 |
| pass | 11 |
| compile-error-with-fix | 1 |
| runtime-error | 1 |
| test-failure | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix | 8.7 | 6 | 23 | 6 |
| `KRV-E007` | compile-error-no-fix | 4.3 | 15 | 15 | 8 |
| `KRV-T001` | test-failure | 4.0 | 4 | 5 | 4 |
| `KRV-E303` | compile-error-no-fix | 2.4 | 0 | 10 | 6 |
| `KRV-E101` | compile-error-no-fix | 1.5 | 0 | 6 | 4 |
| `KRV-E319` | compile-error-no-fix | 1.5 | 2 | 3 | 3 |
| `KRV-E324` | compile-error-no-fix | 1.3 | 1 | 2 | 2 |
| `KRV-E328` | compile-error-no-fix | 1.3 | 0 | 5 | 1 |
| `KRV-E205` | compile-error-with-fix | 1.0 | 1 | 1 | 1 |
| `KRV-R001` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-E312` | compile-error-no-fix | 0.7 | 0 | 4 | 3 |
| `KRV-E307` | compile-error-no-fix | 0.7 | 0 | 3 | 2 |
| `KRV-E310` | compile-error-no-fix | 0.6 | 0 | 3 | 3 |
| `KRV-E313` | compile-error-no-fix | 0.5 | 0 | 3 | 2 |
| `KRV-R003` | runtime-error | 0.5 | 1 | 1 | 1 |
| `KRV-T003` | runtime-error | 0.5 | 0 | 1 | 1 |
| `KRV-E110` | compile-error-no-fix | 0.5 | 0 | 3 | 1 |
| `KRV-E315` | compile-error-no-fix | 0.3 | 1 | 1 | 1 |
| `KRV-E336` | compile-error-no-fix | 0.3 | 1 | 1 | 1 |
| `KRV-E305` | compile-error-no-fix | 0.3 | 0 | 2 | 2 |
| `KRV-E323` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E333` | compile-error-no-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E322` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 59.5 |
| cron-next | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 57.2 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 6.0 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 12.0 |
| eval-expr | pure | PASS | 0 | - | PASS | 1 | 16.3 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 15.1 |
| http-get-user | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E350) | 3 | 14.3 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 4.3 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 84.6 |
| ledger-engine | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E319) | 2 | 11.9 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.4 |
| lru-ttl-cache | time | PASS | 2 | 1:compile-error-with-fix; 2:test-failure | FAIL (KRV-E205) | 3 | 12.6 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 3.6 |
| mini-interpreter | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 68.7 |
| next-birthday | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 30.4 |
| poker-eval | pure | PASS | 1 | 1:runtime-error | FAIL (KRV-R003) | 2 | 21.8 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.5 |
| read-config | fs | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 8.4 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.9 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E324) | 2 | 6.9 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.4 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 3.3 |
| sql-select | pure | PASS | 2 | 1:compile-error-no-fix; 2:runtime-error | FAIL (KRV-E336) | 3 | 50.8 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.9 |
| validate-user | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 12.0 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
