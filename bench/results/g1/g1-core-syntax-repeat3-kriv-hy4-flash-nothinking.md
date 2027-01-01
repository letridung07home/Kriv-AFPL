# G1 core syntax set dev repeat 3 (Kriv v1, hy4-flash, no thinking)

G1 core syntax set Phase 2 dev repeat 3: while, bare statement match arms, from names, and ?./??/?: in Kriv v1; fixed setting hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; growth gate: mean final pass >= 88.0% (22/25) over three repeats and every stable-pass failure has a found cause and a fix; flat one-try does not block

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g1-core-syntax-repeat3-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-01T04:03:43.761Z |
| Collected | 2027-01-01T04:07:11.249Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 72.0% (18/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 80.0% (20/25) | Final solution passes all tests |
| Mean fix rounds | 1.24 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.60 | Mean over tasks that passed |
| Share solved at 0 rounds | 48.0% | Passed on the first draft |
| Share at 2 or more rounds | 28.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 45.2% (14/31) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 18.9 s, median 5.6 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.31 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 28 | 90.3% |
| test-failure | 2 | 6.5% |
| compile-error-with-fix | 1 | 3.2% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 12 |
| compile-error-no-fix | 11 |
| test-failure | 1 |
| compile-error-with-fix | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix, compile-error-with-fix | 11.7 | 12 | 25 | 8 |
| `KRV-E101` | compile-error-no-fix | 3.4 | 0 | 11 | 5 |
| `KRV-E319` | compile-error-no-fix | 3.0 | 3 | 6 | 5 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 3.0 | 9 | 10 | 6 |
| `KRV-E324` | compile-error-no-fix | 2.5 | 4 | 4 | 3 |
| `KRV-T001` | test-failure | 2.0 | 2 | 4 | 4 |
| `KRV-E328` | compile-error-no-fix | 1.3 | 0 | 5 | 1 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 1.1 | 0 | 6 | 5 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E315` | compile-error-no-fix | 0.5 | 0 | 2 | 1 |
| `KRV-E313` | compile-error-no-fix | 0.5 | 0 | 2 | 2 |
| `KRV-E301` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E317` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E318` | compile-error-with-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E325` | compile-error-with-fix | 0.2 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 35.9 |
| cron-next | time | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E350) | 5 | 39.4 |
| csv-line-parse | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 7.8 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.6 |
| eval-expr | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E324) | 5 | 40.1 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 4.1 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 5.8 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 1.4 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 81.6 |
| ledger-engine | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E324) | 3 | 10.3 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 3.3 |
| lru-ttl-cache | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 5.9 |
| merge-intervals | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E332) | 2 | 4.6 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-with-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 52.0 |
| next-birthday | time | PASS | 0 | - | PASS | 1 | 5.7 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 10.4 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.4 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.1 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.0 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 3.1 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 1.9 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 2.6 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 134.8 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.1 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 5.1 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
