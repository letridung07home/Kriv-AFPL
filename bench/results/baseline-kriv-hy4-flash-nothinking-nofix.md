# Kriv baseline on the dev set without fix patches (Kriv v0, Hy4 Flash, no thinking)

No-fix comparison for M5: the same Kriv v0 dev-set run with the offered safe-fix patches removed from every compile error. 25 dev tasks, fresh message history per task, 4 fix rounds (5 checks).

Model: `hy4-flash` via the project hosted endpoint, `reasoning_effort=none` (thinking off), concurrency 4. Same model, endpoint, reasoning effort, tools, prompt structure, reference-in-context, and metrics as `baseline-kriv-hy4-flash-nothinking` (`kriv-dev-hy4-flash-nothinking`). The only difference is `--no-fix`: compile errors show `state: no-fix` and no `fix` patch.

Protocol: same tools, prompt structure, reference-in-context, and metrics as the TypeScript baseline. Test feedback uses `KRV-Txxx` / `KRV-Rxxx` codes.

Compiler: this release build includes the `else if` temporary-scope codegen fix and its regression test.

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-hy4-flash-nothinking-nofix |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | removed (no-fix run) |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-22T15:20:46.321Z |
| Collected | 2026-12-22T15:24:19.076Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 56.0% (14/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 88.0% (22/25) | Final solution passes all tests |
| Mean fix rounds | 1.60 | Mean applied fix rounds over all tasks |
| Median fix rounds | 1.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 1.27 | Mean over tasks that passed |
| Share solved at 0 rounds | 32.0% | Passed on the first draft |
| Share at 2 or more rounds | 44.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 45.0% (18/40) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 20.8 s, median 9.8 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 0.93 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 31 | 77.5% |
| test-failure | 8 | 20.0% |
| runtime-error | 1 | 2.5% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| compile-error-no-fix | 15 |
| pass | 8 |
| test-failure | 2 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-T001` | test-failure | 8.0 | 8 | 10 | 5 |
| `KRV-E007` | compile-error-no-fix | 5.6 | 22 | 23 | 13 |
| `KRV-E303` | compile-error-no-fix | 5.4 | 1 | 20 | 14 |
| `KRV-E324` | compile-error-no-fix | 4.8 | 4 | 7 | 4 |
| `KRV-E101` | compile-error-no-fix | 4.5 | 0 | 18 | 11 |
| `KRV-E313` | compile-error-no-fix | 1.9 | 0 | 9 | 5 |
| `KRV-E317` | compile-error-no-fix | 1.6 | 2 | 7 | 3 |
| `KRV-E325` | compile-error-no-fix | 1.2 | 0 | 6 | 3 |
| `KRV-E332` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `KRV-R001` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-E319` | compile-error-no-fix | 0.7 | 1 | 4 | 2 |
| `KRV-E318` | compile-error-no-fix | 0.7 | 0 | 3 | 2 |
| `KRV-E305` | compile-error-no-fix | 0.5 | 0 | 3 | 1 |
| `KRV-E323` | compile-error-no-fix | 0.5 | 0 | 3 | 1 |
| `KRV-E333` | compile-error-no-fix | 0.5 | 0 | 3 | 3 |
| `KRV-E320` | compile-error-no-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E321` | compile-error-no-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E326` | compile-error-no-fix | 0.3 | 0 | 2 | 1 |
| `KRV-E314` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E315` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E316` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E301` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E310` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 22.3 |
| cron-next | time | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 28.2 |
| csv-line-parse | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 9.8 |
| diff-lines | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 9.5 |
| eval-expr | pure | PASS | 2 | 1:compile-error-no-fix; 2:compile-error-no-fix | FAIL (KRV-E007) | 3 | 17.5 |
| http-create-order | http | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (KRV-E007) | 5 | 17.3 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 6.0 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 2.2 |
| json-patch-apply | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:test-failure; 4:test-failure | FAIL (KRV-E007) | 5 | 83.7 |
| ledger-engine | pure | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E324) | 4 | 16.2 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 4.2 |
| lru-ttl-cache | time | PASS | 1 | 1:test-failure | FAIL (KRV-T001) | 2 | 11.3 |
| merge-intervals | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E332) | 2 | 5.5 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:test-failure | FAIL (KRV-E007) | 5 | 66.5 |
| next-birthday | time | PASS | 3 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix | FAIL (KRV-E007) | 4 | 23.9 |
| poker-eval | pure | FAIL | 4 | 1:compile-error-no-fix; 2:test-failure; 3:test-failure; 4:test-failure | FAIL (KRV-E007) | 5 | 47.7 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 3.4 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 5.9 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 2.8 |
| rle-codec | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 10.4 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 4.0 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 5.4 |
| sql-select | pure | PASS | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:runtime-error | FAIL (KRV-E007) | 5 | 107.5 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 2.2 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 6.9 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
