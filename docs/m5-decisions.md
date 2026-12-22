# M5 decisions: Kriv dev-set baseline and model-matched TypeScript baseline

Status: **M5 in progress** (2026-12-22). The 25 dev tasks now have Kriv v0 task files, and the first Kriv baseline and the model-matched TypeScript baseline are published. Still open for M5: the held-out set, the no-fix comparison, and the final short report.

## Outputs

| Output | Where | Result |
| --- | --- | --- |
| Kriv task files for the dev set | `bench/tasks/dev/<id>/kriv/` | 25 tasks, 100 files: `spec.md`, `starter/src/solution.kriv`, `tests/solution.test.kriv`, `solution/src/solution.kriv` |
| Kriv reference given to the agent | [bench/reference/kriv.md](../bench/reference/kriv.md) | Bench preamble plus `kriv/spec/reference.md` and `kriv/spec/stdlib.md` (15,720 characters) |
| Harness Kriv support | `bench/cli.ts`, `bench/harness/` | `--lang kriv` on `validate`, `prepare`, `run`; Kriv checker (`kriv check --json`, `kriv test --json`); `state`/`fix` feedback; 17/17 harness unit tests |
| Validation | `node cli.ts validate --suite dev --lang kriv` | 25/25 Kriv tasks valid; TypeScript validation still 25/25 |
| Compiler fix found during the run | `kriv/compiler/src/codegen.rs`, `kriv/compiler/tests/m2.rs` | `else if` condition temporaries stay in scope; regression test added (m2 has 14 tests) |
| Kriv baseline report | [baseline-kriv.md](../bench/results/baseline-kriv.md), `baseline-kriv.json` | One-try rate 92.0% (23/25), final pass 100.0% (25/25), mean fix rounds 0.48, fix success rate 75.0% (9/12) |
| Model-matched TypeScript baseline report | [baseline-typescript-hy4-flash-default.md](../bench/results/baseline-typescript-hy4-flash-default.md), `baseline-typescript-hy4-flash-default.json` | One-try rate 100.0% (25/25), final pass 100.0% (25/25), mean fix rounds 0.00, first draft pass 100.0% (25/25) |

## Kriv baseline run

Run `kriv-dev-hy4-flash`: 25 dev tasks, Kriv v0 files, fresh message history per task, 4 fix rounds (5 checks), concurrency 4. Model: `hy4-flash` via the project hosted OpenAI-compatible endpoint, default reasoning settings. Protocol: same tools, prompt structure, reference-in-context and metrics as the TypeScript baseline; Kriv compile feedback shows each error's `state` and exact `fix` patch.

| Measure | Result |
| --- | ---: |
| One-try rate (0 or 1 fix rounds) | 92.0% (23/25) |
| Final pass rate | 100.0% (25/25) |
| Pass on the first draft (0 rounds) | 64.0% (16/25) |
| Mean fix rounds | 0.48 |
| Median fix rounds | 0.00 |
| Needed 2 or more rounds | 8.0% (2/25) |
| Fix rounds applied | 12 |
| Fix success rate | 75.0% (9/12) |
| Wall-clock per task | mean 32.7 s, median 18.1 s |
| Check time per task | mean 1.03 s |

Rounds by cause:

| Cause | Rounds | Share |
| --- | ---: | ---: |
| `compile-error-no-fix` | 7 | 58.3% |
| `test-failure` | 3 | 25.0% |
| `runtime-error` | 2 | 16.7% |
| `compile-error-with-fix` | 0 | 0.0% |

First draft results: pass 16, `compile-error-no-fix` 7, `runtime-error` 1, `test-failure` 1.

| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Occurrences | Tasks |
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

Tasks with 2 or more rounds: json-patch-apply (2) and mini-interpreter (3). Tasks with 1 round: chess-move-validator, cron-next, csv-line-parse, http-create-order, http-get-user, merge-intervals, read-config. The other 16 tasks passed their first check.

Findings:

- **No fix-class compile error occurred.** The 7 compile rounds are all no-fix classes (E007, E101, E315, E326, E333, E303, E313), so the offered `fix` patches saved no round on the dev set with this model. The no-fix comparison will need a task or model distribution that produces fix-class errors, or it will show no gap.
- **Reserved words collide with natural names.** `from` is a Kriv keyword, and models use it as a variable or field name. It produced 14 of the 67 `KRV-E007` error occurrences, in 3 of the 5 tasks whose primary class was `KRV-E007` (chess-move-validator, json-patch-apply, merge-intervals), and all 3 `KRV-E326` occurrences (`cannot assign to from`). The two biggest round costs are `KRV-E007` (2.0) and `KRV-T001` (2.0).
- **Pattern matching on `Json | Null` is a real trap.** `KRV-E315` (pattern does not match type `Json | Null`) was the primary cause in two tasks; `json.parse` returns `Json | Null`, so a match must cover `Null` as well as the `Json` variants.
- **One dev task is near-free in Kriv.** `json-deep-equal` is `a == b` in Kriv, because structural equality is built in, while TypeScript needs a recursive function. It follows the pinned m1 mapping (recorded in the task spec), but it makes this task a free pass in Kriv; consider replacing it in the held-out set or in a later dev-set revision.
- **Model-matched comparison is now available.** The M1 TypeScript baseline (`baseline-typescript-fresh`) used `nvidia/nemotron-3.5-lightning:free` (one-try rate 76.0%) and is not a language comparison. The model-matched TypeScript run (`baseline-typescript-hy4-flash-default`, same `hy4-flash`, endpoint, default reasoning settings and protocol) passed 25/25 tasks on the first draft (one-try 100.0%, mean fix rounds 0.00). On the dev set with this model, Kriv trails TypeScript on first-draft and one-try passes; both reach the same 100.0% final pass within 4 fix rounds. The TypeScript run hit the ceiling of the dev set with this model. See the comparison table below.
- **First attempt discarded.** The first baseline run exposed a compiler codegen bug: temporaries declared while evaluating an `else if` condition were emitted inside the previous block, so valid Kriv programs failed at gcc with `_tNN undeclared` on 6 of 25 tasks (`runtime:TestRunner`, 9 rounds). `emit_else` now wraps the nested `if` in an `else` block, with the regression test `else_if_conditions_keep_temporaries_in_scope` in `kriv/compiler/tests/m2.rs`. All workspace tests pass, and the published run is a fresh run on the fixed release build.

## Model-matched TypeScript baseline

Run `typescript-dev-hy4-flash`: the same 25 dev tasks with the TypeScript task files, fresh message history per task, 4 fix rounds (5 checks), concurrency 4. Model: `hy4-flash` via the project hosted OpenAI-compatible endpoint, default reasoning settings (`KRIV_BENCH_REASONING_EFFORT` unset). Same tools, prompt structure, reference-in-context and metrics as the Kriv run; TypeScript checks use tsc 5.9 and `node --test`. Report: [baseline-typescript-hy4-flash-default.md](../bench/results/baseline-typescript-hy4-flash-default.md).

| Measure | TypeScript (hy4-flash) | Kriv v0 (hy4-flash) |
| --- | ---: | ---: |
| One-try rate (0 or 1 fix rounds) | 100.0% (25/25) | 92.0% (23/25) |
| Final pass rate | 100.0% (25/25) | 100.0% (25/25) |
| Pass on the first draft (0 rounds) | 100.0% (25/25) | 64.0% (16/25) |
| Mean fix rounds | 0.00 | 0.48 |
| Median fix rounds | 0.00 | 0.00 |
| Needed 2 or more rounds | 0.0% (0/25) | 8.0% (2/25) |
| Fix rounds applied | 0 | 12 |
| Fix success rate | n/a (0 rounds) | 75.0% (9/12) |
| Wall-clock per task | mean 16.9 s, median 7.8 s | mean 32.7 s, median 18.1 s |
| Check time per task | mean 1.64 s | mean 1.03 s |

All 25 TypeScript tasks passed their first check, so this run applied 0 fix rounds and produced no error classes.

Comparison (same model, endpoint, reasoning settings, concurrency, and protocol):

- **TypeScript was ahead on the dev set.** TypeScript passed 25/25 tasks on the first draft (one-try 100.0%, mean fix rounds 0.00). Kriv passed 16/25 on the first draft (one-try 92.0%, mean fix rounds 0.48). Kriv's 9 failing first drafts all reached a pass, after 12 fix rounds in total (9 of 12 rounds counted as successful). Both end at 100.0% final pass.
- **The gap is mostly in first drafts.** Kriv needed 12 rounds and 2 tasks needed 2 or more rounds; TypeScript needed none.
- **Check time is close.** TypeScript checks took 1.64 s per task on average and Kriv checks took 1.03 s. Wall-clock per task differs more (16.9 s vs 32.7 s), but it includes model time and varies between runs; do not read it as a language cost.
- **Use this TypeScript run for M5, not `baseline-typescript-fresh`.** It uses the same model, endpoint, reasoning settings, and protocol as the Kriv run.
- **Single runs and reasoning settings.** The earlier exploratory `hy4-flash` TypeScript runs used other reasoning settings: thinking high took 3 fix rounds (first draft pass 88.0%, mean fix rounds 0.12), and nonthinking took 12 fix rounds (first draft pass 76.0%, mean fix rounds 0.48). They are not repeats of the default-settings run, but they show that `hy4-flash` results vary with reasoning settings. With one run per language, treat the 100.0% vs 92.0% one-try gap as a signal, not a precise effect size. The TypeScript run hit the ceiling of the dev set with this model, so the held-out set must show whether the gap holds.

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
- The no-fix comparison: a Kriv run with the `fix` field removed from compile errors. Since this baseline had no fix-class compile errors, check the error mix first.
- The final short report and the next-step choice from the data.
