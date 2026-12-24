# M6 Phase 2 TypeScript habits guide run 2

M6 Phase 2: TypeScript habits guide in reference.md; target KRV-E007; pre-registered L=1 (17/25), sequential plan; compare with Phase 0 baseline (E007 cost 5.8, one-try 61.3%)

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-ts-guide-repeat2-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-24T00:38:30.857Z |
| Collected | 2026-12-24T00:41:13.571Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 68.0% (17/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 84.0% (21/25) | Final solution passes all tests |
| Mean fix rounds | 1.32 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.86 | Mean over tasks that passed |
| Share solved at 0 rounds | 36.0% | Passed on the first draft |
| Share at 2 or more rounds | 32.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 42.4% (14/33) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 21.3 s, median 9.1 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.97 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 21 | 63.6% |
| test-failure | 7 | 21.2% |
| runtime-error | 3 | 9.1% |
| compile-error-with-fix | 2 | 6.1% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 14 |
| pass | 9 |
| runtime-error | 1 |
| compile-error-with-fix | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-T001` | runtime-error, test-failure | 7.3 | 7 | 12 | 4 |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 3.5 | 11 | 14 | 9 |
| `KRV-E317` | compile-error-no-fix | 3.0 | 3 | 5 | 3 |
| `KRV-E319` | compile-error-no-fix | 2.8 | 1 | 5 | 3 |
| `KRV-E313` | compile-error-no-fix | 2.4 | 0 | 11 | 7 |
| `KRV-E303` | compile-error-no-fix | 2.4 | 0 | 9 | 8 |
| `KRV-R003` | runtime-error | 2.3 | 2 | 3 | 3 |
| `KRV-E101` | compile-error-no-fix | 1.9 | 0 | 9 | 5 |
| `KRV-E324` | compile-error-no-fix | 1.5 | 3 | 3 | 1 |
| `KRV-E205` | compile-error-with-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E344` | compile-error-no-fix | 1.0 | 3 | 3 | 3 |
| `KRV-E110` | compile-error-no-fix | 0.9 | 0 | 4 | 1 |
| `KRV-E320` | compile-error-no-fix | 0.5 | 0 | 2 | 1 |
| `KRV-E321` | compile-error-no-fix | 0.5 | 0 | 2 | 1 |
| `KRV-R001` | runtime-error | 0.3 | 1 | 3 | 1 |
| `KRV-E318` | compile-error-with-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E323` | compile-error-with-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:runtime-error | FAIL (KRV-E344) | 5 | 40.1 |
| cron-next | time | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E344) | 3 | 29.9 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 6.4 |
| diff-lines | pure | PASS | 1 | 1:runtime-error | FAIL (KRV-R003) | 2 | 13.7 |
| eval-expr | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 52.2 |
| http-create-order | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 7.9 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.6 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.0 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:test-failure; 3:test-failure; 4:test-failure | FAIL (KRV-E319) | 5 | 120.5 |
| ledger-engine | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E324) | 4 | 15.4 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.1 |
| lru-ttl-cache | time | PASS | 2 | 1:compile-error-with-fix; 2:test-failure | FAIL (KRV-E205) | 3 | 13.7 |
| merge-intervals | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E332) | 2 | 9.1 |
| mini-interpreter | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-with-fix; 3:runtime-error | FAIL (KRV-E344) | 4 | 48.8 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 12.5 |
| poker-eval | pure | FAIL | 4 | 1:compile-error-no-fix; 2:test-failure; 3:test-failure; 4:test-failure | FAIL (KRV-E317) | 5 | 55.9 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.2 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.2 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.7 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 7.9 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 2.3 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 7.8 |
| sql-select | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 50.0 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.8 |
| validate-user | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 11.0 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
