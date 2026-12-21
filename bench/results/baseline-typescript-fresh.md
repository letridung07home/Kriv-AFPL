# Kriv M0 TypeScript baseline (hosted model: nvidia/nemotron-3.5-lightning:free)

**Run protocol.** Hosted model through an OpenAI-compatible Chat Completions endpoint with a fresh message history per task. Tools: list_files, read_file, write_file (src/ only), run_check. First draft plus up to 4 fix rounds (5 checks max). Tasks ran with up to 3 concurrent workers and a 90 s HTTP timeout (up to 5 tries per request); chess-move-validator ran first with 1 worker and a 180 s timeout and had no retries; sql-select also ran with a 420 s timeout. Upstream provider timeouts stopped the run three times; each time the same command resumed in the same work dir and skipped finished tasks.

**Model.** nvidia/nemotron-3.5-lightning:free via OpenRouter. During the run, the project secret KRIV_BENCH_MODEL still held nvidia/nemotron-3.5-super-vl:free, which returned request timeouts and HTTP 503 upstream errors, so the run used the reachable sibling model. The project secret now holds nvidia/nemotron-3.5-lightning:free. Base URL root: https://openrouter.ai/api/v1; the saved base URL ends in /responses and the driver removes that suffix.

**TypeScript baseline.** Node.js 24 (native type stripping), tsc 5.9 strict, erasableSyntaxOnly and verbatimModuleSyntax. TypeScript compile errors carry no structured fix, so compile-error-with-fix is reserved for Kriv.

**Dev set.** 25 tasks; all starters compile and fail at least one test; each reference solution passes twice (`validate --suite dev`).

## Run

| Field | Value |
| --- | --- |
| Run ID | baseline-hosted-2026-12-21 |
| Suite | dev (25 tasks) |
| Language baseline | TypeScript (Node.js 24, tsc strict) |
| Agent | openai-compatible (nvidia/nemotron-3.5-lightning:free) |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-21T14:33:50.068Z |
| Collected | 2026-12-21T16:08:44.239Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 76.0% (19/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 80.0% (20/25) | Final solution passes all tests |
| Mean fix rounds | 1.00 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.45 | Mean over tasks that passed |
| Share solved at 0 rounds | 52.0% | Passed on the first draft |
| Share at 2 or more rounds | 20.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 32.0% (8/25) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 158.9 s, median 52.6 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 2.55 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| compile-error-no-fix | 13 | 52.0% |
| test-failure | 10 | 40.0% |
| runtime-error | 2 | 8.0% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 13 |
| compile-error-no-fix | 6 |
| test-failure | 5 |
| runtime-error | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `test:assertion` | runtime-error, test-failure | 10.5 | 10 | 14 | 7 |
| `TS2345` | compile-error-no-fix | 1.7 | 1 | 9 | 3 |
| `runtime:Error` | runtime-error | 1.5 | 2 | 6 | 3 |
| `TS2303` | compile-error-no-fix | 1.3 | 3 | 3 | 3 |
| `TS2459` | compile-error-no-fix | 1.3 | 0 | 3 | 3 |
| `TS2451` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `TS2538` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |
| `TS2322` | compile-error-no-fix | 1.0 | 3 | 4 | 3 |
| `TS18047` | compile-error-no-fix | 0.9 | 1 | 4 | 1 |
| `TS2588` | compile-error-no-fix | 0.9 | 1 | 3 | 1 |
| `TS18048` | compile-error-no-fix | 0.9 | 1 | 5 | 1 |
| `TS2365` | compile-error-no-fix | 0.9 | 0 | 5 | 1 |
| `TS2552` | compile-error-no-fix | 0.5 | 1 | 1 | 1 |
| `TS2305` | compile-error-no-fix | 0.5 | 0 | 1 | 1 |
| `TS2367` | compile-error-no-fix | 0.4 | 0 | 2 | 1 |
| `TS2339` | compile-error-no-fix | 0.3 | 0 | 1 | 1 |
| `TS2353` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `TS2532` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |
| `TS7053` | compile-error-no-fix | 0.2 | 0 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | FAIL | 3 | 1:test-failure; 2:test-failure; 3:compile-error-no-fix | FAIL (test:assertion) | 5 | 413.5 |
| cron-next | time | FAIL | 1 | 1:compile-error-no-fix | FAIL (TS2552) | 5 | 97.5 |
| csv-line-parse | pure | PASS | 3 | 1:test-failure; 2:test-failure; 3:runtime-error | FAIL (test:assertion) | 4 | 194.6 |
| diff-lines | pure | PASS | 0 | - | PASS | 1 | 26.5 |
| eval-expr | pure | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 80.3 |
| http-create-order | http | PASS | 1 | 1:compile-error-no-fix | FAIL (TS2303) | 2 | 47.4 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 51.3 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 13.9 |
| json-patch-apply | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (TS2303) | 5 | 1058.8 |
| ledger-engine | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (TS2538) | 2 | 185.6 |
| log-summary-write | fs | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 152.2 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 117.8 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 19.6 |
| mini-interpreter | pure | FAIL | 4 | 1:compile-error-no-fix; 2:test-failure; 3:test-failure; 4:test-failure | FAIL (TS2303) | 5 | 530.4 |
| next-birthday | time | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 80.8 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 52.6 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 163.6 |
| read-config | fs | PASS | 0 | - | PASS | 1 | 15.2 |
| retry-backoff | time | PASS | 1 | 1:runtime-error | FAIL (runtime:Error) | 2 | 32.5 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 24.0 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 22.7 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 15.0 |
| sql-select | pure | FAIL | 4 | 1:compile-error-no-fix; 2:compile-error-no-fix; 3:compile-error-no-fix; 4:compile-error-no-fix | FAIL (TS2322) | 5 | 537.8 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 19.8 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 19.9 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **TypeScript baseline:** the compiler errors carry no structured fix, so compile errors are `compile-error-no-fix`; the `compile-error-with-fix` cause is reserved for Kriv runs.
