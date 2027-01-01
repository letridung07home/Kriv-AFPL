# G1 core syntax set dev repeat 1 (Kriv v1, hy4-flash, no thinking)

G1 core syntax set Phase 2 dev repeat 1: while, bare statement match arms, from names, and ?./??/?: in Kriv v1; fixed setting hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; growth gate: mean final pass >= 88.0% (22/25) over three repeats and every stable-pass failure has a found cause and a fix; flat one-try does not block

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g1-core-syntax-repeat1-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-01T03:57:56.152Z |
| Collected | 2027-01-01T04:01:28.774Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 76.0% (19/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 92.0% (23/25) | Final solution passes all tests |
| Mean fix rounds | 1.00 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.74 | Mean over tasks that passed |
| Share solved at 0 rounds | 52.0% | Passed on the first draft |
| Share at 2 or more rounds | 24.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 44.0% (11/25) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 23.9 s, median 7.2 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.40 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 20 | 80.0% |
| test-failure | 2 | 8.0% |
| compile-error-with-fix | 2 | 8.0% |
| runtime-error | 1 | 4.0% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 13 |
| compile-error-no-fix | 10 |
| compile-error-with-fix | 2 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix | 9.1 | 10 | 12 | 5 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 2.7 | 7 | 7 | 6 |
| `KRV-T001` | runtime-error, test-failure | 2.5 | 2 | 3 | 3 |
| `KRV-E319` | compile-error-no-fix | 2.0 | 1 | 3 | 2 |
| `KRV-E328` | compile-error-no-fix | 1.5 | 0 | 3 | 1 |
| `KRV-E101` | compile-error-no-fix | 1.1 | 0 | 4 | 3 |
| `KRV-E324` | compile-error-no-fix | 1.0 | 2 | 2 | 1 |
| `KRV-E316` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 0.8 | 0 | 3 | 3 |
| `KRV-E318` | compile-error-with-fix | 0.6 | 0 | 2 | 2 |
| `KRV-E325` | compile-error-with-fix | 0.6 | 0 | 2 | 2 |
| `KRV-R001` | runtime-error | 0.5 | 1 | 2 | 2 |
| `KRV-E313` | compile-error-no-fix | 0.5 | 0 | 2 | 2 |
| `KRV-E317` | compile-error-no-fix | 0.3 | 0 | 2 | 2 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 48.0 |
| cron-next | time | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E350) | 5 | 107.5 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 3.9 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.2 |
| eval-expr | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 16.1 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 6.8 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 5.4 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.9 |
| json-patch-apply | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:test-failure; 4:compile-error-no-fix | FAIL (KRV-E350) | 5 | 185.6 |
| ledger-engine | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E324) | 3 | 16.9 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.6 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 9.6 |
| merge-intervals | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E332) | 2 | 7.8 |
| mini-interpreter | pure | PASS | 2 | 1:compile-error-with-fix; 2:test-failure | FAIL (KRV-E007) | 3 | 45.5 |
| next-birthday | time | PASS | 0 | - | PASS | 1 | 7.7 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 21.7 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.4 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.4 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.9 |
| rle-codec | pure | PASS | 1 | 1:compile-error-with-fix | FAIL (KRV-E007) | 2 | 7.8 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.5 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 3.2 |
| sql-select | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E316) | 4 | 65.2 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 3.2 |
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
