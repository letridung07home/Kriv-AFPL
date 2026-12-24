# M6 Phase 1 experiment 2 (statement match arm forms)

M6 Phase 1 experiment 2: KRV-E348 statement match arm blocks, no fix class; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; compare E007 and new class costs with Phase 0 repeat baseline

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-match-arms-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-23T22:16:42.868Z |
| Collected | 2026-12-23T22:20:02.735Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 68.0% (17/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 92.0% (23/25) | Final solution passes all tests |
| Mean fix rounds | 1.12 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.87 | Mean over tasks that passed |
| Share solved at 0 rounds | 48.0% | Passed on the first draft |
| Share at 2 or more rounds | 32.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 60.7% (17/28) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 18.9 s, median 7.0 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.45 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 23 | 82.1% |
| test-failure | 5 | 17.9% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 13 |
| pass | 12 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-T001` | test-failure | 5.0 | 5 | 6 | 5 |
| `KRV-E007` | compile-error-no-fix | 4.1 | 6 | 12 | 8 |
| `KRV-E324` | compile-error-no-fix | 3.9 | 3 | 9 | 3 |
| `KRV-E344` | compile-error-no-fix | 3.9 | 8 | 9 | 8 |
| `KRV-E348` | compile-error-no-fix | 2.5 | 2 | 5 | 5 |
| `KRV-E303` | compile-error-no-fix | 2.1 | 0 | 8 | 5 |
| `KRV-E317` | compile-error-no-fix | 1.6 | 1 | 3 | 2 |
| `KRV-E319` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E101` | compile-error-no-fix | 0.9 | 0 | 6 | 4 |
| `KRV-E313` | compile-error-no-fix | 0.8 | 0 | 5 | 3 |
| `KRV-E326` | compile-error-no-fix | 0.5 | 0 | 2 | 2 |
| `KRV-E110` | compile-error-no-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E001` | compile-error-no-fix | 0.1 | 1 | 1 | 1 |
| `KRV-E323` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.1 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E001) | 3 | 34.7 |
| cron-next | time | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E344) | 3 | 26.6 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 6.0 |
| diff-lines | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E344) | 3 | 10.0 |
| eval-expr | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:test-failure | FAIL (KRV-E344) | 4 | 43.3 |
| http-create-order | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E348) | 2 | 7.8 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E348) | 2 | 6.1 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.1 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E344) | 5 | 63.9 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 5.6 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 3.6 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 7.0 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 7.8 |
| mini-interpreter | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E344) | 5 | 60.2 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 23.9 |
| poker-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E344) | 2 | 16.8 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.4 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.1 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.6 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 8.3 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 3.6 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 4.8 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E344) | 5 | 113.0 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.8 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 3.9 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
