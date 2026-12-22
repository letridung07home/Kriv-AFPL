# Kriv M0 TypeScript baseline (provisional: subagent run, shared chat context)

**Result.** All 25 tasks passed on their first check. No fix rounds were applied, so no error class cost any rounds; the one-try rate is 100% and the mean fix rounds is 0.00. This provisional baseline has a ceiling with this agent and dev set, so the target (one-try rate at least twice baseline) cannot be set from it yet.

**Agent caveat.** Each task ran in its own isolated workspace with a separate Freebuff coding subagent. The subagent inherits this chat's conversation, so this is not a fully fresh context. A clean rerun needs a hosted model: set KRIV_BENCH_API_KEY, KRIV_BENCH_BASE_URL, and KRIV_BENCH_MODEL, then run `node cli.ts run --agent openai --suite dev --out results/baseline-typescript-fresh`. No API key was available here; that driver was checked only against a mock endpoint.

**Dev-set history.** The first 25-task dev set also scored 25/25 first checks (saved as baseline-typescript-v1-ceiling). After that ceiling, 6 tasks were replaced with harder ones and 3 medium tasks were swapped for poker-eval, sql-select, and chess-move-validator. The final 25-task set still produced no fix rounds.

**TypeScript settings.** Node.js 24 (native type stripping), tsc 5.9 strict, erasableSyntaxOnly and verbatimModuleSyntax. TypeScript compile errors carry no structured fix, so compile-error-with-fix is reserved for Kriv.

**Protocol rules.** A fix round is an edit after failing feedback; edits after a passing check are protocol notes and not rounds. The harness reports no-checks when no check was logged, and tests edited by the agent are restored before every check. Harness unit tests (`npm test`, 11 tests) cover round counting, failure classification and metrics.

## Run

| Field | Value |
| --- | --- |
| Run ID | baseline-ts-2026-12-21 |
| Suite | dev (25 tasks) |
| Language baseline | TypeScript (Node.js 24, tsc strict) |
| Agent | freebuff-subagent |
| Fix-round limit | 4 (up to 5 checks per task) |
| Started | 2026-12-21T04:32:57.696Z |
| Collected | 2026-12-21T05:01:08.758Z |

## Headline numbers

| Metric | Value | Definition |
| --- | --- | --- |
| One-try rate | 100.0% (25/25) | Passed all tests with 0 or 1 fix rounds |
| Final pass rate | 100.0% (25/25) | Final solution passes all tests |
| Mean fix rounds | 0.00 | Mean applied fix rounds over all tasks |
| Median fix rounds | 0.00 | Median applied fix rounds over all tasks |
| Mean fix rounds (passed tasks) | 0.00 | Mean over tasks that passed |
| Share solved at 0 rounds | 100.0% | Passed on the first draft |
| Share at 2 or more rounds | 0.0% | Tasks that needed at least 2 fix rounds |
| Fix success rate | n/a | Applied fixes that removed the primary error class and added no new class |
| Wall-clock per task | mean 51.8 s, median 36.1 s | Prepared workspace to last check (n=25) |
| Check time per task | mean 1.26 s | Compile plus test time inside logged checks |

> Ceiling note: no fix rounds were applied because every task passed its first check. This run gives no error classes and cannot set the target yet. Add harder tasks or run a model that makes mistakes in a fresh context.

## Rounds by cause

No fix rounds were applied.

First draft results (before any fix round):

| First draft cause | Tasks |
| --- | ---: |
| pass | 25 |

## Error classes that cost the most rounds

No error classes were seen.

## Per-task results

| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: |
| chess-move-validator | pure | PASS | 0 | - | PASS | 1 | 63.1 |
| cron-next | time | PASS | 0 | - | PASS | 1 | 65.5 |
| csv-line-parse | pure | PASS | 0 | - | PASS | 1 | 36.2 |
| diff-lines | pure | PASS | 0 | - | PASS | 1 | 34.6 |
| eval-expr | pure | PASS | 0 | - | PASS | 1 | 67.6 |
| http-create-order | http | PASS | 0 | - | PASS | 1 | 33.4 |
| http-get-user | http | PASS | 0 | - | PASS | 1 | 26.2 |
| json-deep-equal | pure | PASS | 0 | - | PASS | 1 | 31.9 |
| json-patch-apply | pure | PASS | 0 | - | PASS | 1 | 112.8 |
| ledger-engine | pure | PASS | 0 | - | PASS | 1 | 46.2 |
| log-summary-write | fs | PASS | 0 | - | PASS | 1 | 36.1 |
| lru-ttl-cache | time | PASS | 0 | - | PASS | 1 | 39.0 |
| merge-intervals | pure | PASS | 0 | - | PASS | 1 | 33.4 |
| mini-interpreter | pure | PASS | 0 | - | PASS | 1 | 134.4 |
| next-birthday | time | PASS | 0 | - | PASS | 1 | 37.6 |
| poker-eval | pure | PASS | 0 | - | PASS | 1 | 93.6 |
| rate-limiter | time | PASS | 0 | - | PASS | 1 | 33.2 |
| read-config | fs | PASS | 0 | - | PASS | 1 | 36.1 |
| retry-backoff | time | PASS | 0 | - | PASS | 1 | 27.8 |
| rle-codec | pure | PASS | 0 | - | PASS | 1 | 42.1 |
| seeded-shuffle | random | PASS | 0 | - | PASS | 1 | 24.2 |
| shortest-path | pure | PASS | 0 | - | PASS | 1 | 31.5 |
| sql-select | pure | PASS | 0 | - | PASS | 1 | 143.1 |
| ttl-cache | time | PASS | 0 | - | PASS | 1 | 31.2 |
| validate-user | pure | PASS | 0 | - | PASS | 1 | 34.9 |

## Definitions

- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.
- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.
- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.
- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.
- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.
- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.
- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.
- **TypeScript baseline:** the compiler errors carry no structured fix, so compile errors are `compile-error-no-fix`; the `compile-error-with-fix` cause is reserved for Kriv runs.
