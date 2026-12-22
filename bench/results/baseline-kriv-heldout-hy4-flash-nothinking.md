# Kriv baseline on the held-out set (Kriv v0, Hy4 Flash, no thinking)

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-heldout-hy4-flash-nothinking |
| Suite | heldout (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-22T16:41:05.665Z |
| Collected | 2026-12-22T16:42:22.947Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 96.0% (24/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 96.0% (24/25) | Final solution passes all tests |
| Mean fix rounds | 0.24 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.17 | Mean over tasks that passed |
| Share solved at 0 rounds | 80.0% | Passed on the first draft |
| Share at 2 or more rounds | 4.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 66.7% (4/6) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 9.1 s, median 4.9 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.27 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 3 | 50.0% |
| test-failure | 3 | 50.0% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 20 |
| compile-error-no-fix | 3 |
| test-failure | 2 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-T001` | test-failure | 2.0 | 2 | 5 | 2 |
| `KRV-E324` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-T002` | test-failure | 1.0 | 1 | 1 | 1 |
| `KRV-E007` | compile-error-no-fix | 0.6 | 2 | 2 | 2 |
| `KRV-E101` | compile-error-no-fix | 0.6 | 0 | 2 | 2 |
| `KRV-E303` | compile-error-no-fix | 0.6 | 0 | 2 | 2 |
| `KRV-E319` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| alarm-clock | time | PASS | 0 | - | PASS | 1 | 4.2 |
| balanced-brackets | pure | PASS | 0 | - | PASS | 1 | 7.6 |
| base-convert | pure | PASS | 0 | - | PASS | 1 | 6.5 |
| business-days | pure | FAIL | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E007) | 5 | 50.2 |
| business-hours | time | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 8.5 |
| caesar-cipher | pure | PASS | 0 | - | PASS | 1 | 3.4 |
| countdown-timer | time | PASS | 0 | - | PASS | 1 | 4.8 |
| deadline-queue | time | PASS | 0 | - | PASS | 1 | 6.9 |
| duration-format | pure | PASS | 0 | - | PASS | 1 | 3.5 |
| edit-distance | pure | PASS | 0 | - | PASS | 1 | 3.5 |
| game-of-life | pure | PASS | 0 | - | PASS | 1 | 3.9 |
| http-health-check | http | PASS | 0 | - | PASS | 1 | 3.0 |
| http-list-items | http | PASS | 0 | - | PASS | 1 | 9.4 |
| idle-sessions | time | PASS | 0 | - | PASS | 1 | 4.1 |
| luhn-validate | pure | PASS | 0 | - | PASS | 1 | 4.9 |
| matrix-rotate | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T002) | 2 | 5.7 |
| notes-index | fs | PASS | 0 | - | PASS | 1 | 3.8 |
| query-parse | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 46.6 |
| random-password | random | PASS | 0 | - | PASS | 1 | 3.2 |
| template-render | pure | PASS | 0 | - | PASS | 1 | 13.6 |
| token-bucket | time | PASS | 0 | - | PASS | 1 | 2.9 |
| topological-sort | pure | PASS | 0 | - | PASS | 1 | 6.8 |
| version-compare | pure | PASS | 0 | - | PASS | 1 | 3.5 |
| word-count-file | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E324) | 2 | 11.3 |
| word-wrap | pure | PASS | 0 | - | PASS | 1 | 5.8 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
