# Kriv baseline on the dev set (Kriv v0, Hy4 Flash)

First Kriv dev-set baseline for M5. 25 dev tasks, fresh message history per task, 4 fix rounds (5 checks). Kriv v0 task files: Kriv spec, starter, fixed tests, and hidden reference solution.

Model: `hy4-flash` via the project hosted endpoint, default reasoning settings, concurrency 4. The M1 TypeScript baseline used a different model (`nvidia/nemotron-3.5-lightning:free`); the exploratory TypeScript runs with `hy4-flash` (`baseline-typescript-hy4-flash`, `baseline-typescript-hy4-flash-nonthinking`) are context only.

Protocol: same tools, prompt structure, reference-in-context, and metrics as the TypeScript baseline. Kriv compile feedback includes each error's `state` and, when present, the exact `fix` patch; compile errors with a safe fix are labeled `compile-error-with-fix`. Test feedback uses `KRV-Txxx` / `KRV-Rxxx` codes.

Compiler: this release build includes the `else if` temporary-scope codegen fix and its regression test. An earlier baseline attempt hit that bug on 6 tasks and is discarded.

## Run

| Field | Value |
| --- | --- |
| Run ID | kriv-dev-hy4-flash |
| Suite | dev (25 tasks) |
| Language baseline | Kriv v0 (kriv check + kriv test, gcc backend) |
| Agent | openai-compatible (hy4-flash) |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-22T13:16:09.369Z |
| Collected | 2026-12-22T13:20:45.495Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 92.0% (23/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 100.0% (25/25) | Final solution passes all tests |
| Mean fix rounds | 0.48 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.48 | Mean over tasks that passed |
| Share solved at 0 rounds | 64.0% | Passed on the first draft |
| Share at 2 or more rounds | 8.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 75.0% (9/12) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 32.7 s, median 18.1 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 1.03 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 7 | 58.3% |
| test-failure | 3 | 25.0% |
| runtime-error | 2 | 16.7% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 16 |
| compile-error-no-fix | 7 |
| runtime-error | 1 |
| test-failure | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `KRV-E007` | compile-error-no-fix | 2.0 | 5 | 5 | 5 |
| `KRV-T001` | test-failure | 2.0 | 2 | 2 | 2 |
| `KRV-E101` | compile-error-no-fix | 1.5 | 0 | 4 | 4 |
| `KRV-E326` | compile-error-no-fix | 1.5 | 0 | 3 | 3 |
| `KRV-E315` | compile-error-no-fix | 1.2 | 2 | 3 | 3 |
| `KRV-R002` | runtime-error | 1.0 | 1 | 1 | 1 |
| `KRV-T002` | test-failure | 1.0 | 1 | 1 | 1 |
| `KRV-R003` | runtime-error | 0.5 | 1 | 1 | 1 |
| `KRV-T003` | runtime-error | 0.5 | 0 | 1 | 1 |
| `KRV-E333` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `KRV-E303` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `KRV-E313` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 30.4 |
| cron-next | time | PASS | 1 | 1:runtime-error | FAIL (KRV-R003) | 2 | 76.3 |
| csv-line-parse | pure | PASS | 1 | 1:test-failure | FAIL (KRV-T002) | 2 | 34.9 |
| diff-lines | pure | PASS | 0 | - | PASS | 1 | 13.9 |
| eval-expr | pure | PASS | 0 | - | PASS | 1 | 55.6 |
| http-create-order | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E315) | 2 | 22.1 |
| http-get-user | http | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E315) | 2 | 34.2 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 5.5 |
| json-patch-apply | pure | PASS | 2 | 1:compile-error-no-fix; 2:test-failure | FAIL (KRV-E007) | 3 | 124.2 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 18.1 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 16.1 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 18.0 |
| merge-intervals | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 15.9 |
| mini-interpreter | pure | PASS | 3 | 1:compile-error-no-fix; 2:test-failure; 3:runtime-error | FAIL (KRV-E007) | 4 | 109.8 |
| next-birthday | time | PASS | 0 | - | PASS | 1 | 25.9 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 25.6 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 4.2 |
| read-config | fs | PASS | 1 | 1:compile-error-no-fix | FAIL (KRV-E007) | 2 | 22.6 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 5.3 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 16.6 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 6.3 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 14.1 |
| sql-select | pure | PASS | 0 | - | PASS | 1 | 102.4 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 5.4 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 14.3 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.
