# G1 core syntax set dev repeat 2 (Kriv v1, hy4-flash, no thinking)

G1 core syntax set Phase 2 dev repeat 2: while, bare statement match arms, from names, and ?./??/?: in Kriv v1; fixed setting hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; growth gate: mean final pass >= 88.0% (22/25) over three repeats and every stable-pass failure has a found cause and a fix; flat one-try does not block

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-g1-core-syntax-repeat2-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend) |
| Kriv rules | v1 |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2027-01-01T04:01:30.086Z |
| Collected | 2027-01-01T04:03:42.542Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 80.0% (20/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 96.0% (24/25) | Final solution passes all tests |
| Mean fix rounds | 0.88 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.75 | Mean over tasks that passed |
| Share solved at 0 rounds | 52.0% | Passed on the first draft |
| Share at 2 or more rounds | 20.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 54.5% (12/22) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 15.3 s, median 5.9 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.41 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 18 | 81.8% |
| runtime-error | 2 | 9.1% |
| compile-error-with-fix | 2 | 9.1% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 13 |
| compile-error-no-fix | 10 |
| compile-error-with-fix | 2 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E350` | compile-error-no-fix, compile-error-with-fix | 5.3 | 7 | 10 | 5 |
| `KRV-E324` | compile-error-no-fix | 3.3 | 4 | 5 | 4 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 2.5 | 7 | 7 | 7 |
| `KRV-R001` | runtime-error | 2.0 | 2 | 3 | 1 |
| `KRV-E101` | compile-error-no-fix | 1.4 | 0 | 4 | 3 |
| `KRV-E319` | compile-error-no-fix | 1.3 | 0 | 3 | 2 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E317` | compile-error-no-fix | 0.7 | 1 | 3 | 3 |
| `KRV-E328` | compile-error-no-fix | 0.7 | 0 | 2 | 2 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 0.7 | 0 | 3 | 3 |
| `KRV-E318` | compile-error-with-fix | 0.5 | 0 | 2 | 2 |
| `KRV-E325` | compile-error-with-fix | 0.5 | 0 | 2 | 2 |
| `KRV-E310` | compile-error-no-fix | 0.5 | 0 | 2 | 2 |
| `KRV-E312` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E313` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E320` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E321` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E307` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E314` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 3 | 1:compile-error-no-fix; 2:runtime-error; 3:runtime-error | FAIL (KRV-E007) | 5 | 63.0 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E317) | 2 | 17.3 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 3.1 |
| diff-lines | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.9 |
| eval-expr | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 12.0 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 3.4 |
| http-get-user | http | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E350) | 3 | 7.9 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.1 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 107.3 |
| ledger-engine | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E324) | 3 | 11.5 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 3.5 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 4.0 |
| merge-intervals | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E332) | 2 | 3.7 |
| mini-interpreter | pure | PASS | 4 | 1:compile-error-with-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 58.3 |
| next-birthday | time | PASS | 0 | - | PASS | 1 | 6.0 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 9.7 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.3 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.8 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.5 |
| rle-codec | pure | PASS | 1 | 1:compile-error-with-fix | FAIL (KRV-E007) | 2 | 7.3 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.1 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 2.2 |
| sql-select | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E350) | 2 | 32.3 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.2 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 6.2 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
