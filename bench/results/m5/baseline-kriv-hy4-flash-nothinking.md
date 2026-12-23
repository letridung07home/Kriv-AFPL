# Kriv baseline on the dev set (Kriv v0, Hy4 Flash, no thinking)

Kriv dev-set baseline for M5, with one model and one fixed reasoning setting for all M5 reports. 25 dev tasks, fresh message history per task, 4 fix rounds (5 checks). Kriv v0 task files: Kriv spec, starter, fixed tests, and hidden reference solution.

Model: `hy4-flash` via the project hosted endpoint, `reasoning_effort=none` (thinking off), concurrency 4. Same model, endpoint, reasoning effort, tools, prompt structure, reference-in-context, and metrics as `baseline-typescript-hy4-flash-nothinking` (`typescript-dev-hy4-flash-nothinking`).

Protocol: same tools, prompt structure, reference-in-context, and metrics as the TypeScript baseline. Kriv compile feedback includes each error's `state` and, when present, the exact `fix` patch; compile errors with a safe fix are labeled `compile-error-with-fix`. Test feedback uses `KRV-Txxx` / `KRV-Rxxx` codes.

Compiler: this release build includes the `else if` temporary-scope codegen fix and its regression test. An earlier baseline attempt hit that bug on 6 tasks and is discarded.

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-hy4-flash-nothinking |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-22T15:01:21.699Z |
| Collected | 2026-12-22T15:04:29.752Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 56.0% (14/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 92.0% (23/25) | Final solution passes all tests |
| Mean fix rounds | 1.36 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.13 | Mean over tasks that passed |
| Share solved at 0 rounds | 40.0% | Passed on the first draft |
| Share at 2 or more rounds | 44.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 41.2% (14/34) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 19.8 s, median 9.8 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.63 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 24 | 70.6% |
| test-failure | 6 | 17.6% |
| compile-error-with-fix | 3 | 8.8% |
| runtime-error | 1 | 2.9% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 11 |
| pass | 10 |
| compile-error-with-fix | 2 |
| test-failure | 2 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E007` | compile-error-no-fix, compile-error-with-fix | 5.5 | 20 | 25 | 11 |
| `KRV-E303` | compile-error-no-fix, compile-error-with-fix | 5.2 | 0 | 22 | 11 |
| `KRV-T001` | test-failure | 5.0 | 5 | 5 | 4 |
| `KRV-E101` | compile-error-no-fix, compile-error-with-fix | 4.1 | 0 | 20 | 10 |
| `KRV-E313` | compile-error-no-fix | 2.5 | 0 | 10 | 6 |
| `KRV-E324` | compile-error-no-fix | 2.0 | 2 | 7 | 2 |
| `KRV-E314` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-R001` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-T003` | test-failure | 1.0 | 1 | 1 | 1 |
| `KRV-E333` | compile-error-no-fix, compile-error-with-fix | 1.0 | 0 | 5 | 4 |
| `KRV-E310` | compile-error-no-fix, compile-error-with-fix | 0.7 | 0 | 5 | 2 |
| `KRV-E317` | compile-error-no-fix | 0.7 | 0 | 3 | 2 |
| `KRV-E318` | compile-error-with-fix | 0.6 | 0 | 3 | 2 |
| `KRV-E325` | compile-error-with-fix | 0.6 | 0 | 3 | 2 |
| `KRV-E301` | compile-error-no-fix | 0.5 | 0 | 4 | 1 |
| `KRV-E319` | compile-error-no-fix | 0.5 | 0 | 1 | 1 |
| `KRV-E001` | compile-error-no-fix | 0.3 | 3 | 3 | 1 |
| `KRV-E322` | compile-error-no-fix | 0.3 | 0 | 3 | 1 |
| `KRV-E328` | compile-error-no-fix | 0.2 | 0 | 2 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 41.2 |
| cron-next | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 17.5 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 9.1 |
| diff-lines | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 9.8 |
| eval-expr | pure | PASS | 2 | 1:compile-error-with-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 25.7 |
| http-create-order | http | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 18.3 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.0 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.3 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E001) | 5 | 75.7 |
| ledger-engine | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E324) | 3 | 13.4 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.2 |
| lru-ttl-cache | time | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 11.8 |
| merge-intervals | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E332) | 3 | 8.0 |
| mini-interpreter | pure | PASS | 4 | 1:compile-error-with-fix; 2:compile-error-with-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 70.8 |
| next-birthday | time | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 17.8 |
| poker-eval | pure | PASS | 2 | 1:test-failure; 2:test-failure | FAIL (KRV-T001) | 3 | 30.1 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 2.8 |
| read-config | fs | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 11.6 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.9 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 8.5 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 4.2 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 6.7 |
| sql-select | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:runtime-error | FAIL (KRV-E007) | 5 | 87.9 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.6 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 6.8 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
