# M6 Phase 0 dev repeat 3 (Kriv, hy4-flash, no thinking)

M6 Phase 0 repeat baseline; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-repeat3-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-23T18:49:29.371Z |
| Collected | 2026-12-23T18:52:45.152Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 60.0% (15/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 92.0% (23/25) | Final solution passes all tests |
| Mean fix rounds | 1.44 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.22 | Mean over tasks that passed |
| Share solved at 0 rounds | 40.0% | Passed on the first draft |
| Share at 2 or more rounds | 40.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 47.2% (17/36) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 20.0 s, median 9.0 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.35 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 34 | 94.4% |
| test-failure | 2 | 5.6% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 15 |
| pass | 10 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E007` | compile-error-no-fix | 7.3 | 16 | 19 | 10 |
| `KRV-E324` | compile-error-no-fix | 6.8 | 7 | 12 | 5 |
| `KRV-E303` | compile-error-no-fix | 4.5 | 1 | 14 | 7 |
| `KRV-E344` | compile-error-no-fix | 3.9 | 8 | 8 | 7 |
| `KRV-E313` | compile-error-no-fix | 2.9 | 0 | 11 | 6 |
| `KRV-E101` | compile-error-no-fix | 2.2 | 0 | 9 | 6 |
| `KRV-T001` | test-failure | 2.0 | 2 | 3 | 3 |
| `KRV-E319` | compile-error-no-fix | 1.6 | 0 | 4 | 3 |
| `KRV-E315` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E320` | compile-error-no-fix | 0.8 | 0 | 2 | 2 |
| `KRV-E317` | compile-error-no-fix | 0.6 | 0 | 2 | 2 |
| `KRV-E323` | compile-error-no-fix | 0.4 | 0 | 2 | 1 |
| `KRV-E336` | compile-error-no-fix | 0.4 | 0 | 2 | 1 |
| `KRV-E305` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E316` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 31.9 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 17.2 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 6.0 |
| diff-lines | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E344) | 3 | 9.3 |
| eval-expr | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 38.5 |
| http-create-order | http | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 17.5 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.5 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.1 |
| json-patch-apply | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:test-failure; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 85.4 |
| ledger-engine | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E324) | 4 | 17.1 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.4 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 6.2 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 8.2 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 58.1 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 11.7 |
| poker-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 20.6 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.6 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.3 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 3.9 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 9.0 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 4.3 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 6.5 |
| sql-select | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 109.2 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 3.4 |
| validate-user | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 13.9 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
