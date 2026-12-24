# M6 Phase 2 TypeScript habits guide run 1

M6 Phase 2: TypeScript habits guide in reference.md; target KRV-E007; pre-registered L=1 (17/25), sequential plan; compare with Phase 0 baseline (E007 cost 5.8, one-try 61.3%)

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-ts-guide-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-24T00:34:57.487Z |
| Collected | 2026-12-24T00:37:57.893Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 64.0% (16/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 88.0% (22/25) | Final solution passes all tests |
| Mean fix rounds | 1.40 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.09 | Mean over tasks that passed |
| Share solved at 0 rounds | 40.0% | Passed on the first draft |
| Share at 2 or more rounds | 36.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 42.9% (15/35) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 18.9 s, median 8.2 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.62 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 22 | 62.9% |
| test-failure | 9 | 25.7% |
| runtime-error | 2 | 5.7% |
| compile-error-with-fix | 2 | 5.7% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 10 |
| pass | 10 |
| compile-error-with-fix | 2 |
| test-failure | 2 |
| runtime-error | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-T001` | runtime-error, test-failure | 9.5 | 10 | 11 | 7 |
| `KRV-E319` | compile-error-no-fix | 4.1 | 3 | 6 | 2 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 3.6 | 1 | 13 | 7 |
| `KRV-E324` | compile-error-no-fix | 3.1 | 4 | 5 | 3 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 2.7 | 11 | 13 | 8 |
| `KRV-E317` | compile-error-no-fix | 1.8 | 1 | 4 | 3 |
| `KRV-E313` | compile-error-no-fix, compile-error-with-fix | 1.8 | 0 | 9 | 5 |
| `KRV-R001` | runtime-error | 1.5 | 1 | 3 | 3 |
| `KRV-E101` | compile-error-no-fix, compile-error-with-fix | 1.4 | 0 | 8 | 4 |
| `KRV-E205` | compile-error-with-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E344` | compile-error-no-fix, compile-error-with-fix | 0.7 | 1 | 3 | 3 |
| `KRV-E310` | compile-error-no-fix | 0.6 | 0 | 4 | 2 |
| `KRV-E322` | compile-error-no-fix | 0.4 | 0 | 2 | 2 |
| `KRV-E326` | compile-error-no-fix | 0.3 | 0 | 3 | 2 |
| `KRV-E305` | compile-error-no-fix | 0.3 | 0 | 2 | 2 |
| `KRV-E323` | compile-error-no-fix | 0.3 | 0 | 2 | 2 |
| `KRV-E006` | compile-error-with-fix | 0.2 | 1 | 1 | 1 |
| `KRV-E307` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E333` | compile-error-no-fix | 0.1 | 0 | 2 | 1 |
| `KRV-E110` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E320` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E330` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E007) | 4 | 35.0 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 20.8 |
| csv-line-parse | pure | PASS | 4 | 1:runtime-error; 2:test-failure; 3:test-failure; 4:test-failure | FAIL (KRV-T001) | 5 | 20.4 |
| diff-lines | pure | PASS | 0 | - | PASS | 1 | 6.2 |
| eval-expr | pure | PASS | 0 | - | PASS | 1 | 12.4 |
| http-create-order | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 8.2 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 3.8 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.2 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 81.1 |
| ledger-engine | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E324) | 5 | 21.0 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 3.8 |
| lru-ttl-cache | time | PASS | 2 | 1:compile-error-with-fix; 2:test-failure | FAIL (KRV-E205) | 3 | 14.3 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 7.7 |
| mini-interpreter | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 4 | 55.6 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 12.0 |
| poker-eval | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 33.5 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.7 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.2 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.9 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 7.8 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 3.2 |
| shortest-path | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 7.0 |
| sql-select | pure | FAIL | 3 | 1:compile-error-with-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E006) | 5 | 86.3 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.7 |
| validate-user | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 16.3 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
