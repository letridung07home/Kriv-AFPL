# M6 Phase 0 held-out v2 ceiling check (TypeScript, hy4-flash, no thinking)

M6 Phase 0 held-out v2: 12 harder tasks; fixed setting: hy4-flash, reasoning none, concurrency 4, fresh chat per task, 4 fix rounds, fix patches offered; must show TypeScript below its ceiling

## Run

| Field | Value |
| --- | --- |
| Run ID | typescript-heldout-v2-hy4-flash-nothinking |
| Suite | heldout-v2 (12 tasks) |
| Language baseline | TypeScript (Node.js 24, tsc strict) |
| Agent | openai-compatible (hy4-flash) |
| Reasoning effort | none |
| Concurrency | 4 |
| Fix patches | offered |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-23T18:57:07.501Z |
| Collected | 2026-12-23T18:58:39.647Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 91.7% (11/12) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 91.7% (11/12) | Final solution passes all tests |
| Mean fix rounds | 0.50 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.27 | Mean over tasks that passed |
| Share solved at 0 rounds | 66.7% | Passed on the first draft |
| Share at 2 or more rounds | 8.3% | Tasks that needed at least 2 fix rounds |
| Fix success rate | 50.0% (3/6) | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 14.6 s, median 7.1 s | Prepared workspace to last check (n=12) |
| Check time per task | mean 1.83 s | Compile plus test time inside logged checks |

## Rounds by cause

| Cause | Rounds | Share |
| --- | ---: | ---: |
| test-failure | 5 | 83.3% |
| compile-error-no-fix | 1 | 16.7% |

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 8 |
| test-failure | 3 |
| compile-error-no-fix | 1 |

## Error classes that cost the most rounds

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `test:assertion` | test-failure | 5.0 | 5 | 7 | 3 |
| `TS1294` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| cidr-aggregate | pure | PASS | 0 | - | PASS | 1 | 6.1 |
| dag-critical-path | pure | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 11.4 |
| http-revalidate | http | PASS | 0 | - | PASS | 1 | 4.7 |
| ini-config-merge | pure | PASS | 0 | - | PASS | 1 | 7.6 |
| json-schema-validate | pure | PASS | 0 | - | PASS | 1 | 12.4 |
| log-report | fs | PASS | 0 | - | PASS | 1 | 6.7 |
| rational-expression-eval | pure | PASS | 1 | 1:compile-error-no-fix | FAIL (TS1294) | 2 | 15.9 |
| roman-calc | pure | PASS | 0 | - | PASS | 1 | 6.2 |
| semver-range-match | pure | PASS | 1 | 1:test-failure | FAIL (test:assertion) | 2 | 29.6 |
| shuffle-bag | random | PASS | 0 | - | PASS | 1 | 3.9 |
| unified-diff-apply | pure | FAIL | 3 | 1:test-failure; 2:test-failure; 3:test-failure | FAIL (test:assertion) | 5 | 64.6 |
| weighted-interval-schedule | pure | PASS | 0 | - | PASS | 1 | 5.9 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **TypeScript baseline:** the compiler errors carry no structured fix, so compile errors are `compile-error-no-fix`; the `compile-error-with-fix` cause is reserved for Kriv runs.
