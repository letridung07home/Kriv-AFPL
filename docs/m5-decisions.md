# M5 decisions: Kriv and TypeScript dev-set baselines at one fixed setting

Status: **M5 in progress** (2026-12-22). The 25 dev tasks have Kriv v0 task files. Both dev-set baselines now use one model and one fixed reasoning setting: `hy4-flash` via the project hosted endpoint with `KRIV_BENCH_REASONING_EFFORT=none` (thinking off), concurrency 4. Still open for M5: the held-out set, the no-fix comparison, and the final short report.

## Outputs

| Output | Where | Result |
| --- | --- | --- |
| Kriv task files for the dev set | `bench/tasks/dev/<id>/kriv/` | 25 tasks, 100 files: `spec.md`, `starter/src/solution.kriv`, `tests/solution.test.kriv`, `solution/src/solution.kriv` |
| Kriv reference given to the agent | [bench/reference/kriv.md](../bench/reference/kriv.md) | Bench preamble plus `kriv/spec/reference.md` and `kriv/spec/stdlib.md` (15,720 characters) |
| Harness Kriv support | `bench/cli.ts`, `bench/harness/` | `--lang kriv` on `validate`, `prepare`, `run`; Kriv checker (`kriv check --json`, `kriv test --json`); `state`/`fix` feedback; run manifest and report header record `reasoningEffort` and `concurrency`; 18/18 harness unit tests |
| Validation | `node cli.ts validate --suite dev --lang kriv` | 25/25 Kriv tasks valid; TypeScript validation still 25/25 |
| Compiler fix found during the first baseline attempt | `kriv/compiler/src/codegen.rs`, `kriv/compiler/tests/m2.rs` | `else if` condition temporaries stay in scope; regression test added (m2 has 14 tests) |
| TypeScript baseline report | [baseline-typescript-hy4-flash-nothinking.md](../bench/results/baseline-typescript-hy4-flash-nothinking.md), `baseline-typescript-hy4-flash-nothinking.json` | One-try rate 96.0% (24/25), final pass 96.0% (24/25), mean fix rounds 0.32, first draft pass 80.0% (20/25) |
| Kriv baseline report | [baseline-kriv-hy4-flash-nothinking.md](../bench/results/baseline-kriv-hy4-flash-nothinking.md), `baseline-kriv-hy4-flash-nothinking.json` | One-try rate 56.0% (14/25), final pass 92.0% (23/25), mean fix rounds 1.36, fix success rate 41.2% (14/34) |

## Report set and reasoning setting

All M5 reports use `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, and concurrency 4. "Default reasoning settings" is not a fixed setting, and the earlier `hy4-flash` runs showed large changes in fix rounds with thinking on or off. The run manifest and report header now store `reasoningEffort` and `concurrency`, so the setting is in the data and not only in prose. A resume must use the same reasoning effort and concurrency as the first run.

The mixed reports were removed on 2026-12-22: the default-thinking M5 pair, the exploratory `hy4-flash` TypeScript runs (thinking high and no thinking), and the two subagent history runs. They stay in git history. `baseline-typescript-fresh` is kept because the M1 and M4 docs and `kriv/spec/m0-errors.md` use its error classes; it uses `nvidia/nemotron-3.5-lightning:free` and is not a language comparison.

## TypeScript baseline run

Run `typescript-dev-hy4-flash-nothinking`: 25 dev tasks with the TypeScript task files, fresh message history per task, 4 fix rounds (5 checks), concurrency 4. Model: `hy4-flash` via the project hosted OpenAI-compatible endpoint, `reasoning_effort=none` (thinking off). Same tools, prompt structure, reference-in-context and metrics as the Kriv run; TypeScript checks use tsc 5.9 and `node --test`. Report: [baseline-typescript-hy4-flash-nothinking.md](../bench/results/baseline-typescript-hy4-flash-nothinking.md).

| Measure | Result |
| --- | ---: |
| One-try rate (0 or 1 fix rounds) | 96.0% (24/25) |
| Final pass rate | 96.0% (24/25) |
| Pass on the first draft (0 rounds) | 80.0% (20/25) |
| Mean fix rounds | 0.32 |
| Median fix rounds | 0.00 |
| Mean fix rounds (passed tasks) | 0.17 |
| Needed 2 or more rounds | 4.0% (1/25) |
| Fix rounds applied | 8 |
| Fix success rate | 50.0% (4/8) |
| Wall-clock per task | mean 9.4 s, median 4.5 s |
| Check time per task | mean 1.59 s |

Rounds by cause:

| Cause | Rounds | Share |
| --- | ---: | ---: |
| `test-failure` | 7 | 87.5% |
| `compile-error-no-fix` | 1 | 12.5% |

First draft results: pass 20, `test-failure` 4, `compile-error-no-fix` 1.

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Occurrences | Tasks |
| --- | --- | ---: | ---: | ---: | ---: |
| `test:assertion` | test-failure | 7.0 | 7 | 8 | 4 |
| `TS2554` | compile-error-no-fix | 1.0 | 1 | 1 | 1 |

One task failed at the limit: json-patch-apply (4 rounds, 5 checks, `test:assertion` in every round). Tasks with one round: chess-move-validator, ledger-engine, mini-interpreter (`test:assertion`) and sql-select (`TS2554`). The other 20 tasks passed their first check.

## Kriv baseline run

Run `kriv-dev-hy4-flash-nothinking`: 25 dev tasks, Kriv v0 files, fresh message history per task, 4 fix rounds (5 checks), concurrency 4. Model: `hy4-flash` via the project hosted OpenAI-compatible endpoint, `reasoning_effort=none` (thinking off). Protocol: same tools, prompt structure, reference-in-context and metrics as the TypeScript baseline; Kriv compile feedback shows each error's `state` and exact `fix` patch. Report: [baseline-kriv-hy4-flash-nothinking.md](../bench/results/baseline-kriv-hy4-flash-nothinking.md).

| Measure | Result |
| --- | ---: |
| One-try rate (0 or 1 fix rounds) | 56.0% (14/25) |
| Final pass rate | 92.0% (23/25) |
| Pass on the first draft (0 rounds) | 40.0% (10/25) |
| Mean fix rounds | 1.36 |
| Median fix rounds | 1.00 |
| Mean fix rounds (passed tasks) | 1.13 |
| Needed 2 or more rounds | 44.0% (11/25) |
| Fix rounds applied | 34 |
| Fix success rate | 41.2% (14/34) |
| Wall-clock per task | mean 19.8 s, median 9.8 s |
| Check time per task | mean 0.63 s |

Rounds by cause:

| Cause | Rounds | Share |
| --- | ---: | ---: |
| `compile-error-no-fix` | 24 | 70.6% |
| `test-failure` | 6 | 17.6% |
| `compile-error-with-fix` | 3 | 8.8% |
| `runtime-error` | 1 | 2.9% |

First draft results: `compile-error-no-fix` 11, pass 10, `compile-error-with-fix` 2, `test-failure` 2.

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Occurrences | Tasks |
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

Ten more classes appeared in failed checks, each with a shared round cost of 0.7 or less (`KRV-E310` 0.7, `KRV-E317` 0.7, `KRV-E318` 0.6, `KRV-E325` 0.6, `KRV-E301` 0.5, `KRV-E319` 0.5, `KRV-E001` 0.3, `KRV-E322` 0.3, `KRV-E328` 0.2, `KRV-E326` 0.2). The report lists all 21.

Tasks with 2 or more rounds (11): chess-move-validator (2), diff-lines (2), eval-expr (2), http-create-order (4), json-patch-apply (4), ledger-engine (2), merge-intervals (2), mini-interpreter (4), poker-eval (2), read-config (2), sql-select (4). Tasks with 1 round: cron-next, http-get-user, lru-ttl-cache, next-birthday. The other 10 tasks passed their first check: csv-line-parse, json-deep-equal, log-summary-write, rate-limiter, retry-backoff, rle-codec, seeded-shuffle, shortest-path, ttl-cache, validate-user. Two tasks failed at the limit: http-create-order and json-patch-apply (4 rounds each; both ended on a compile error with `KRV-E007`).

Findings:

- **Neither run hit the ceiling.** TypeScript failed json-patch-apply and Kriv failed http-create-order and json-patch-apply, so the dev set now shows real gaps and error classes.
- **Parse and type errors cost the most in Kriv.** `KRV-E007` (expected token or construct) is the top class: shared cost 5.5, primary in 20 of 34 rounds, 25 failed checks in 11 tasks. `KRV-E303` (function can finish without a return value) follows at 5.2, with 22 failed checks in 11 tasks, but it was never the primary class. Model output still uses TypeScript forms: arrow functions produced `expected newline, found =>` (`KRV-E007`) in 6 tasks, `while` is not a Kriv keyword (`while is not declared`, `KRV-E101`) in 7 tasks, and `break`/`continue` outside a loop (`KRV-E333`) appeared in 4 tasks. Kriv has only `for` loops.
- **`match` on `Json | Null` and nullable values still trap models.** `KRV-E313` (match is not exhaustive) cost 2.5 across 6 tasks; `KRV-E324` (nullable value where non-null is needed) cost 2.0; it was the primary class in 2 rounds, both in ledger-engine, and appeared in 2 tasks.
- **Fix patches appeared but did not pay off in this run.** Only 3 of 34 rounds came from compile feedback with a safe fix (eval-expr round 1, mini-interpreter rounds 1 and 2), and none of the 3 counted as a fix success. The other 31 rounds came from feedback with no safe fix (24 compile errors without a fix, plus test failures and one runtime error). The no-fix comparison now has fix-class rounds to work with, though few.
- **Reserved words are not a top cost in this run.** `from` still collided once (`KRV-E326`, 1 failed check in chess-move-validator), but it is a small class here.
- **Test failures are a smaller share.** `KRV-T001` cost 5.0 (5 primary rounds in 4 tasks); test failures were 6 of 34 rounds. TypeScript's only top class was also `test:assertion` (7 of 8 rounds, in 4 tasks).
- **Compiler bug fixed after the first attempt.** The first baseline run exposed a compiler codegen bug: temporaries declared while evaluating an `else if` condition were emitted inside the previous block, so valid Kriv programs failed at gcc with `_tNN undeclared` on 6 of 25 tasks (`runtime:TestRunner`, 9 rounds). `emit_else` now wraps the nested `if` in an `else` block, with the regression test `else_if_conditions_keep_temporaries_in_scope` in `kriv/compiler/tests/m2.rs`. All workspace tests pass, and the published runs use a fresh run on the fixed release build.

## Comparison: TypeScript and Kriv at the same setting

Both runs use `hy4-flash` via the project hosted endpoint, `reasoning_effort=none`, concurrency 4, fresh message history per task, 4 fix rounds, and the same tool and prompt protocol. Report: [baseline-typescript-hy4-flash-nothinking.md](../bench/results/baseline-typescript-hy4-flash-nothinking.md) and [baseline-kriv-hy4-flash-nothinking.md](../bench/results/baseline-kriv-hy4-flash-nothinking.md).

| Measure | TypeScript (hy4-flash, no thinking) | Kriv v0 (hy4-flash, no thinking) |
| --- | ---: | ---: |
| One-try rate (0 or 1 fix rounds) | 96.0% (24/25) | 56.0% (14/25) |
| Final pass rate | 96.0% (24/25) | 92.0% (23/25) |
| Pass on the first draft (0 rounds) | 80.0% (20/25) | 40.0% (10/25) |
| Mean fix rounds | 0.32 | 1.36 |
| Median fix rounds | 0.00 | 1.00 |
| Needed 2 or more rounds | 4.0% (1/25) | 44.0% (11/25) |
| Fix rounds applied | 8 | 34 |
| Fix success rate | 50.0% (4/8) | 41.2% (14/34) |
| Wall-clock per task | mean 9.4 s, median 4.5 s | mean 19.8 s, median 9.8 s |
| Check time per task | mean 1.59 s | mean 0.63 s |

- **TypeScript leads on every pass-rate and fix-round measure on the dev set.** The one-try gap is 40 points (96.0% vs 56.0%) and the first-draft gap is 40 points (80.0% vs 40.0%). Mean fix rounds are 0.32 vs 1.36, and final pass is 96.0% vs 92.0%.
- **The gap is in edit count.** Kriv needed 34 rounds, and 11 tasks needed 2 or more rounds; TypeScript needed 8 rounds, and 1 task needed 2 or more rounds. `json-patch-apply` failed in both languages at the 4-round limit.
- **Fix rounds succeed less often in Kriv.** 41.2% (14/34) vs 50.0% (4/8). The samples are small.
- **Check time is close.** Kriv checks took 0.63 s per task on average and TypeScript checks took 1.59 s. Wall-clock per task differs more (19.8 s vs 9.4 s), but it includes model time and varies between runs; do not read it as a language cost.
- **Use these two runs for M5, not `baseline-typescript-fresh`.** It uses `nvidia/nemotron-3.5-lightning:free` and is kept for the M1 and M4 error-class records.
- **Single runs.** One run per language is one sample. Treat the gap as a signal, not a precise effect size. Repeat runs are needed for a precise number. Both manifests store `reasoningEffort: "none"` and `concurrency: 4`, and both report headers show them.
- **The no-fix comparison is now possible.** 3 of 34 Kriv rounds came from fix-class compile errors (2 tasks). Run the no-fix variant and compare, but expect a small effect on this set.

## Task translation decisions

The mapping in [m1-decisions.md](m1-decisions.md) section 7 is applied to all 25 tasks. The TypeScript task files are unchanged.

- **Layout.** Each task keeps its TypeScript files and adds `kriv/spec.md`, `kriv/starter/src/solution.kriv`, `kriv/tests/solution.test.kriv`, `kriv/solution/src/solution.kriv`. Test names and test counts match the TypeScript tests in all 25 tasks.
- **Naming.** Functions are snake_case; type names stay PascalCase; union variants are PascalCase; test names match the TypeScript tests. Most struct fields are snake_case; a few keep the TypeScript name: `ledger-engine` keeps `amountCents`, `idempotencyKey`, `appliedSoFar` and `skippedDuplicates` (the JSON event shape), `retry-backoff` keeps the parameter `maxAttempts`, and test names keep `expiresAt` in ttl-cache and lru-ttl-cache. The compiler rejects keywords as field names, so three field sets were renamed: `PatchOp.from` → `from_path`, `LedgerEvent.type` → `kind`, and `Edge.from`/`Edge.to` → `source`/`target`. Other struct field renames: `CacheEntry.expiresAt` → `expires_at` (ttl-cache, lru-ttl-cache) and `CreateOrderResult.Ok.orderId` → `order_id` (http-create-order). JSON keys and SQL column names are unchanged. This corrects the field name in the pinned `PatchOp` of m1 section 7; each task's Kriv spec records it.
- **Errors.** TypeScript `throw new Error("message")` becomes `fail "message"`, and tests use `expect_fail call, "message"`. Where TypeScript only checked `Error` (csv-line-parse), the Kriv spec pins the two messages and the tests assert them.
- **Capabilities and fakes.** `Clock`, `Rng`, `Http`, `FileSystem` and `AttemptService` become capability calls with `needs { ... }` and fake providers, as in m1 section 7. `Clock` tasks drop the parameter and use `time.now_ms()` / `fake.clock`; `Http` tasks use `http.request` / `fake.http` / `fake.requests()`; `FileSystem` tasks use `fs.*` and relative paths with `fake.file`.
- **`seeded-shuffle` (pinned).** `fn seeded_shuffle(items: [Int]) -> [Int] needs { random }`; tests script `fake.random([...])`, check `fake.random_calls()`, use an empty script for small lists, and replace the two identity checks with mutation checks (`result[0] = 99`, `out.push(8)`).
- **`retry-backoff` (pinned rewrite).** `AttemptService` becomes an HTTP retry: `fn fetch_with_retry(url: String, max_attempts: Int) -> String needs { http, time }`. Each attempt is a `GET` with headers `{ "accept": "text/plain" }` and body `null`; status 200 with a non-empty body succeeds; any other status or an empty body fails; sleeps double from 100 ms; failure messages are `"attempts exhausted"` and `"invalid maxAttempts"`. Tests queue `fake.http` responses and check `fake.requests()` and `fake.sleeps()`.
- **`validate-user` (pinned).** `UserInput { name: Json, email: Json, age: Json }`; `fn validate_user(user: UserInput) -> [String]`. Email whitespace is defined as space, tab, CR and LF (Kriv v0 has no character classes). The age cases `36.5`, `NaN` and `Infinity` have no Kriv form and are replaced by `Json.Bool(true)`; `undefined` maps to `Json.Null`. The loss is recorded in the task's Kriv spec.
- **`json-patch-apply` (pinned).** `type PatchResult = Ok { value: Json } | Err(String)`; `type PatchOp = { op: String, path: String, from_path: String | Null, value: Json | Null }`; `fn apply_patch(doc: Json, ops: [PatchOp]) -> PatchResult`. Absent fields are `null`; a present JSON null is `Json.Null`. Deep copy, pointers and check order are implemented with exhaustive `match`.
- **Other disclosed changes.**
  - `log-summary-write`: paths are relative (`logs/access.log`, `logs/summary.json`); the fake fs has no write-call log, so the tests check the exact output text and that no file exists on failure instead of counting writes.
  - `read-config`: relative path (`etc/kriv/config.json`); the read-call and reference-identity checks are dropped; `{ "port": 80.5 }` still fails with `"invalid config"` because `json.parse` rejects non-integer numbers.
  - `ledger-engine`: non-integer, `NaN` and `Infinity` amount cases are omitted (Kriv has only `Int`); `type` is named `kind`.
  - `json-deep-equal`: `JsonValue` becomes the built-in `Json`; the `1` vs `1.0` case is omitted (both are `Json.Int(1)`). Kriv's structural `==` already implements this equality, so the reference uses `==`.
  - `sql-select`: `Row` becomes `Map<Json>` with cells `Json.Str`, `Json.Int` or `Json.Null`; the reference-identity check becomes a mutation check; strings compare by scalar order (test data is ASCII).
  - `eval-expr` and `mini-interpreter`: result objects become `Ok`/`Err` variants; `1.5` stays a syntax error in the mini-interpreter.
  - `merge-intervals`: intervals are `[[Int]]`. `diff-lines`: `DiffOp` is a tagged union (`Equal`, `Delete`, `Insert`). `chess-move-validator`: `Side` is a tagged union (`White`, `Black`).
  - Kriv allows `expect` and `expect_fail` only directly in a test block, so looped TypeScript assertions were unrolled one by one; all cases are kept.
- **Kriv reference.** The agent gets `bench/reference/kriv.md` in context: a short bench preamble, `kriv/spec/reference.md`, and `kriv/spec/stdlib.md`. The system prompt now tells the Kriv agent to write `src/solution.kriv` and not to define `fn main()`.

## Still open for M5

- Kriv task files for the held-out set (the held-out set itself is not built yet).
- The no-fix comparison: a Kriv run with the `fix` field removed from compile errors. This baseline had 3 fix-class rounds in 2 tasks, so compare full Kriv with no-fix Kriv.
- The final short report and the next-step choice from the data.
