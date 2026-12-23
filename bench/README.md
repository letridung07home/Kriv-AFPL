# Kriv benchmark harness (M0)

This folder holds the M0 measurement kit from `docs/core-plan.md`:

- `harness/`: task runner, checker, cause classifier, round counter, metrics, report writer, OpenAI-compatible agent driver.
- `reference/typescript.md`: the language reference given to the agent in context for the TypeScript baseline.
- `reference/kriv.md`: the Kriv v0 reference given to the agent in context for the Kriv baseline: a short bench preamble plus `kriv/spec/reference.md` and `kriv/spec/stdlib.md`. The prompt and protocol are the same as the TypeScript baseline.
- `tasks/dev/` and `tasks/heldout/`: the 25-task dev set and the 25-task held-out set. Each task has a TypeScript version and a Kriv v0 version with the same test names and test counts: spec, starter code, fixed tests, and a hidden reference solution. The held-out set was revised with three added tests (two in `http-list-items`, one in `notes-index`; the 101st-page test queues 101 responses so an uncapped solution fails its assertion). The kept reports are one run per language on the final set (2026-12-22); earlier held-out runs were replaced.
- `results/`: run data (`*.json`) and reports (`*.md`), including the M5 baselines, the while diagnostic experiment, and the rejected error-detail experiment.

`bench/` needs Node.js 24 or newer. Install dependencies once with `npm ci` in this folder. The Kriv checks also need the compiler binary at `../kriv/target/release/kriv` (or `../kriv/target/debug/kriv`); build it with `cargo build --release --offline` in `kriv/`. Set `KRIV_BIN` to use another path.

## Baseline status

See [results/README.md](results/README.md) for what each report pair is and which one to use.

All five kept M5 reports use `hy4-flash` via the project hosted endpoint, `KRIV_BENCH_REASONING_EFFORT=none` (thinking off), concurrency 4, a fresh message history per task, and 4 fix rounds. All five run manifests record `reasoningEffort` and `concurrency`, and the report headers show them. The no-fix manifest records `noFix: true` and its header shows `Fix patches | removed (no-fix run)`; the two held-out manifests record `noFix: false` and their headers show `Fix patches | offered`. The two earliest dev reports (TypeScript and Kriv) were collected before `noFix` and the fix-patch row existed. The revised held-out Kriv run uses the 54-signature benchmark reference (with `fake.missing_file`); the dev-set reports used the earlier 53-signature reference. New runs always record `noFix` and show the fix-patch mode. The Kriv `while` diagnostic report at `results/while-diagnostic-hy4-flash-nothinking.md` uses the 54-signature reference and the same setting.

- `results/baseline-typescript-hy4-flash-nothinking.md`: **TypeScript baseline (M5)**. TypeScript task files. Result: one-try rate 96.0% (24/25), final pass rate 96.0% (24/25), mean fix rounds 0.32, median 0.00, first draft pass 80.0% (20/25), 8 fix rounds, fix success rate 50.0% (4/8). Round causes: test-failure 7, compile-error-no-fix 1. Top error classes by round cost: `test:assertion` 7.0, `TS2554` 1.0. One task failed at the limit: json-patch-apply. Reproduce with `KRIV_BENCH_REASONING_EFFORT=none node cli.ts run --agent openai --suite dev --out results/baseline-typescript-hy4-flash-nothinking --work-dir runs/baseline-typescript-hy4-flash-nothinking --run-id typescript-dev-hy4-flash-nothinking --concurrency 4` with `KRIV_BENCH_MODEL=hy4-flash`.
- `results/baseline-kriv-hy4-flash-nothinking.md`: **Kriv dev-set baseline (M5)**. Kriv v0 task files, `fix` patches offered. Result: one-try rate 56.0% (14/25), final pass rate 92.0% (23/25), mean fix rounds 1.36, median 1.00, first draft pass 40.0% (10/25), 34 fix rounds, fix success rate 41.2% (14/34). Round causes: compile-error-no-fix 24, test-failure 6, compile-error-with-fix 3, runtime-error 1. Top error classes by round cost: `KRV-E007` 5.5, `KRV-E303` 5.2, `KRV-T001` 5.0, `KRV-E101` 4.1, `KRV-E313` 2.5, `KRV-E324` 2.0. Two tasks failed at the limit: http-create-order and json-patch-apply. Compare it with `baseline-typescript-hy4-flash-nothinking` (same model, reasoning effort, concurrency, and protocol): TypeScript leads on every pass-rate and fix-round measure on the dev set (one-try 96.0% vs 56.0%, first draft 80.0% vs 40.0%, mean fix rounds 0.32 vs 1.36, final pass 96.0% vs 92.0%). Reproduce with `KRIV_BENCH_REASONING_EFFORT=none node cli.ts run --agent openai --lang kriv --suite dev --out results/baseline-kriv-hy4-flash-nothinking --work-dir runs/baseline-kriv-hy4-flash-nothinking --run-id kriv-dev-hy4-flash-nothinking --concurrency 4` with `KRIV_BENCH_MODEL=hy4-flash` (build `kriv` first).
- `results/baseline-kriv-hy4-flash-nothinking-nofix.md`: **Kriv no-fix comparison (M5)**. Same run and settings as `baseline-kriv-hy4-flash-nothinking`, with `--no-fix`: compile errors show `state: no-fix` and no `fix` patch. Result: one-try rate 56.0% (14/25), final pass rate 88.0% (22/25), mean fix rounds 1.60, median 1.00, first draft pass 32.0% (8/25), 40 fix rounds, fix success rate 45.0% (18/40). Round causes: compile-error-no-fix 31, test-failure 8, runtime-error 1; compile-error-with-fix 0. Three tasks failed at the limit: http-create-order, mini-interpreter, poker-eval. Compare it with `baseline-kriv-hy4-flash-nothinking`: one-try rate is equal (56.0%), final pass is 92.0% vs 88.0%, and the patched run had 3 fix-class rounds (none a fix success). Reproduce with `KRIV_BENCH_REASONING_EFFORT=none node cli.ts run --agent openai --lang kriv --suite dev --no-fix --out results/baseline-kriv-hy4-flash-nothinking-nofix --work-dir runs/baseline-kriv-hy4-flash-nothinking-nofix --run-id kriv-dev-hy4-flash-nothinking-nofix --concurrency 4` with `KRIV_BENCH_MODEL=hy4-flash` (build `kriv` first).
- `results/baseline-typescript-heldout-hy4-flash-nothinking.md`: **Held-out TypeScript run (M5, final revised set, one run per language)**. TypeScript task files on the 25 held-out tasks (revised tests: http-list-items has 8 tests, notes-index has 7). Result: one-try rate 100.0% (25/25), final pass rate 100.0% (25/25), mean fix rounds 0.12, median 0.00, first draft pass 88.0% (22/25), 3 fix rounds, fix success rate 100.0% (3/3). Round cause: test-failure 3. Error class: `test:assertion` 3.0. Tasks with 1 round: business-days, business-hours, version-compare; no task failed. TypeScript reached both the final-pass and one-try ceilings (25/25). All three added tests passed on the first check. Reproduce with `KRIV_BENCH_REASONING_EFFORT=none node cli.ts run --agent openai --suite heldout --out results/baseline-typescript-heldout-hy4-flash-nothinking --work-dir runs/baseline-typescript-heldout-hy4-flash-nothinking --run-id typescript-heldout-hy4-flash-nothinking --concurrency 4` with `KRIV_BENCH_MODEL=hy4-flash`.
- `results/baseline-kriv-heldout-hy4-flash-nothinking.md`: **Held-out Kriv comparison run (M5, final revised set, one run per language)**. Kriv v0 task files on the 25 held-out tasks (revised tests; 54-signature reference with `fake.missing_file`), `fix` patches offered. Result: one-try rate 88.0% (22/25), final pass rate 96.0% (24/25), mean fix rounds 0.56, median 0.00, first draft pass 68.0% (17/25), 14 fix rounds, fix success rate 50.0% (7/14). Round causes: compile-error-no-fix 9, test-failure 5; compile-error-with-fix 0. Top error classes by round cost: `KRV-T001` 5.0, `KRV-E101` 1.9, `KRV-E315` 1.2, `KRV-E317` 1.0, `KRV-E319` 1.0, `KRV-E322` 1.0, `KRV-E324` 1.0, `KRV-E007` 0.9, `KRV-E303` 0.9, `KRV-E313` 0.2. One task failed at the limit: business-days (3 rounds, 5 checks, final test-failure). Compare it with `baseline-typescript-heldout-hy4-flash-nothinking`: TypeScript leads one-try (100.0% vs 88.0%), first draft (88.0% vs 68.0%), mean fix rounds (0.12 vs 0.56), fix success rate (100.0% vs 50.0%) and final pass (100.0% vs 96.0%). TypeScript passed all three added tests on the first check; Kriv passed `notes-index` on the first check and `http-list-items` (all 8 tests) on its final check after 4 compile-error rounds. The held-out Kriv run had no fix-class rounds. Reproduce with `KRIV_BENCH_REASONING_EFFORT=none node cli.ts run --agent openai --lang kriv --suite heldout --out results/baseline-kriv-heldout-hy4-flash-nothinking --work-dir runs/baseline-kriv-heldout-hy4-flash-nothinking --run-id kriv-heldout-hy4-flash-nothinking --concurrency 4` with `KRIV_BENCH_MODEL=hy4-flash` (build `kriv` first).
- `results/while-diagnostic-hy4-flash-nothinking.md`: **Kriv while diagnostic (dev, after M5)**. Kriv v0 task files, `fix` patches offered, 54-signature reference with `fake.missing_file`. Adds `KRV-E344` (no-fix error for `while`, recovers at the loop). Result: one-try rate 60.0% (15/25), final pass rate 96.0% (24/25), mean fix rounds 1.36, median 1.00, first draft pass 32.0% (8/25), 34 fix rounds, fix success rate 55.9% (19/34). Round causes: compile-error-no-fix 28, test-failure 3, runtime-error 2, compile-error-with-fix 1. Top error classes by round cost: `KRV-E007` 4.7, `KRV-E324` 4.4, `KRV-E344` 4.1, `KRV-E303` 3.1, `KRV-T001` 3.0, `KRV-E319` 2.7, `KRV-E101` 1.6. One task failed at the limit: eval-expr; http-create-order and json-patch-apply improved from fail to pass. Compared with the Kriv dev baseline, no check had `while is not declared` (33 baseline errors), E007 cost fell 5.5 to 4.7, E101 cost fell 4.1 to 1.6, and final pass rose by one task. Reproduce with `KRIV_BENCH_REASONING_EFFORT=none node cli.ts run --agent openai --lang kriv --suite dev --out results/while-diagnostic-hy4-flash-nothinking --work-dir runs/while-diagnostic-hy4-flash-nothinking --run-id kriv-dev-while-diagnostic-hy4-flash-nothinking --concurrency 4` with `KRIV_BENCH_MODEL=hy4-flash` (build `kriv` first).
- `results/error-detail-hy4-flash-nothinking.md`: **Kriv error detail (dev, rejected)**. Kriv v0 task files, `fix` patches offered, 54-signature reference with `fake.missing_file`. Adds stored `reason` plus `found` and `needed` to compile feedback; the compiler, harness, spec, test, and preamble changes are reverted, so this report is a record only. Result: one-try rate 76.0% (19/25), final pass rate 88.0% (22/25), mean fix rounds 1.16, median 1.00, first draft pass 44.0% (11/25), 29 fix rounds, fix success rate 44.8% (13/29). Round causes: compile-error-no-fix 27, runtime-error 1, compile-error-with-fix 1. Top error classes by round cost: `KRV-E007` 5.7, `KRV-E303` 4.8, `KRV-E344` 3.3, `KRV-E313` 2.1, `KRV-E101` 1.9, `KRV-E317` 1.5, `KRV-E324` 1.4. Three tasks failed at the limit: http-create-order, json-patch-apply, mini-interpreter; eval-expr recovered. Compared with `while-diagnostic-hy4-flash-nothinking`, one-try rose 60.0% to 76.0% and mean rounds fell 1.36 to 1.16, but final pass fell 96.0% to 88.0% and E007 and E303 costs rose; the keep rule failed. Full results: [dev-results.md](../docs/progress/dev-results.md#non-fix-experiments).
- Older reports were removed on 2026-12-22: the default-thinking M5 pair, exploratory `hy4-flash` TypeScript runs, the two subagent history runs, and the M1 TypeScript baseline (`baseline-typescript-fresh`, `nvidia/nemotron-3.5-lightning:free`). They stay in git history.

## Task layout

```
tasks/<suite>/<task-id>/
  task.json                      id, title, difficulty, needs, optional timeoutMs
  spec.md                        TypeScript task spec shown to the agent
  starter/src/solution.ts        TypeScript file the agent edits
  tests/solution.test.ts         fixed TypeScript tests, reset before every check
  solution/src/solution.ts       hidden TypeScript reference solution; used by validate only
  kriv/
    spec.md                      Kriv task spec shown to the agent
    starter/src/solution.kriv    Kriv file the agent edits
    tests/solution.test.kriv     fixed Kriv tests, reset before every check
    solution/src/solution.kriv   hidden Kriv reference solution; used by validate only
```

`<suite>` is `dev` or `heldout` (25 tasks each). Each task is self-contained in one file, `src/solution.ts` (TypeScript) or `src/solution.kriv` (Kriv). In TypeScript, side effects are explicit interfaces passed as arguments: `Clock`, `Rng`, `Http`, `FileSystem`. In Kriv, the same effects use capabilities and fake providers (`needs { time }`, `fake.http`, `fake.random`, `fake.file`, `fake.missing_file`, `fs.*`), as recorded in `docs/m1-decisions.md` section 7 and each task's Kriv `spec.md`. Starter code always compiles and always fails at least one test in both languages. Select the language with `--lang typescript` (default) or `--lang kriv`.

## Commands

Run all commands from the `bench/` folder (or prefix paths with `bench/`).

```bash
node cli.ts list
node cli.ts validate --suite dev               # TypeScript: reference passes twice, starter compiles and fails
node cli.ts validate --suite dev --lang kriv   # Kriv: reference passes twice, starter compiles and fails
node cli.ts validate --suite heldout           # TypeScript held-out: 25/25 valid
node cli.ts validate --suite heldout --lang kriv  # Kriv held-out: 25/25 valid
node cli.ts prepare --work-dir <dir> ...       # make isolated task workspaces for an external agent
node cli.ts collect --work-dir <dir> ...       # verify final state, compute metrics, write report
node cli.ts run --agent openai --suite dev     # run a hosted OpenAI-compatible model on the suite
node cli.ts run --agent openai --lang kriv --suite dev --out results/baseline-kriv-hy4-flash-nothinking --concurrency 4
node cli.ts run --agent openai --lang kriv --suite dev --no-fix --out results/baseline-kriv-hy4-flash-nothinking-nofix --concurrency 4
node cli.ts run --agent openai --suite dev --out results/baseline-typescript-hy4-flash-nothinking --concurrency 4
node cli.ts run --agent openai --suite heldout --out results/baseline-typescript-heldout-hy4-flash-nothinking --concurrency 4
node cli.ts run --agent openai --lang kriv --suite heldout --out results/baseline-kriv-heldout-hy4-flash-nothinking --concurrency 4
node cli.ts report --in results/baseline-typescript-hy4-flash-nothinking.json
npm test                                       # harness unit tests (rounds, classifier, metrics, base URL, Kriv parsing, manifest checks)
```

### External agent flow (`prepare` / `collect`)

1. `node cli.ts prepare --work-dir <run-dir> --run-id <id> --task <id>...` (add `--lang kriv` for Kriv) creates one isolated workspace per task at `<run-dir>/ws/<task-id>/` and writes `<run-dir>/manifest.json`. Each TypeScript workspace has `TASK.md`, `SPEC.md`, `REFERENCE.md`, `src/solution.ts`, `tests/`, `tsconfig.json`, and `./check.sh`. Each Kriv workspace has `TASK.md`, `SPEC.md`, `REFERENCE.md`, `src/solution.kriv`, `tests/`, and `./check.sh`. Add `--no-fix` (Kriv only) to remove the offered safe-fix patch from compile feedback; the workspace `./check.sh` passes `--no-fix` too. The manifest records the language and no-fix mode; a work dir cannot be resumed in a different language or no-fix mode.
2. Give each workspace to one separate agent context. The agent edits only `src/` and runs `./check.sh`. Each check appends a full result to `.bench/checks.jsonl`. Tests are restored from the canonical task before every check, so the agent cannot change them. (`run --agent openai` is the fully fresh-context path; `prepare`/`collect` works with any external agent harness.)
3. `node cli.ts collect --work-dir <run-dir> --out results/<name>` runs a final verification on each workspace, counts fix rounds, classifies each round, writes `<name>.json` and `<name>.md`, and prints the headline numbers.

`prepare` can be called again on the same work dir to add tasks in batches; existing manifest entries are kept.

### Hosted model flow (`run --agent openai`)

The driver uses the OpenAI chat completions API with tool calls and a fresh message history per task. Set:

- `KRIV_BENCH_API_KEY` (or `OPENAI_API_KEY`)
- `KRIV_BENCH_BASE_URL` (or `OPENAI_BASE_URL`, default `https://api.openai.com/v1`)
- `KRIV_BENCH_MODEL` (or `OPENAI_MODEL`)

Optional: `KRIV_BENCH_HTTP_TIMEOUT_MS` (default 180000), `KRIV_BENCH_REASONING_EFFORT` (for example `none` to turn thinking off on providers that support it; leave it unset for the provider default), and `--concurrency N` (default 1; each task still has its own fresh message history and workspace). All kept M5 runs (dev and held-out) set `KRIV_BENCH_REASONING_EFFORT=none` and `--concurrency 4`.

The base URL must point to the API root, for example `https://openrouter.ai/api/v1`. A trailing `/chat/completions` or `/responses` is removed automatically. HTTP 429 and 5xx responses get up to 5 total attempts (the first try plus 4 retries), with a wait that follows `Retry-After` (5 s steps otherwise, at most 60 s).

```bash
KRIV_BENCH_API_KEY=... KRIV_BENCH_BASE_URL=... KRIV_BENCH_MODEL=... \
  node cli.ts run --agent openai --suite dev --out results/<name>
KRIV_BENCH_API_KEY=... KRIV_BENCH_BASE_URL=... KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
  node cli.ts run --agent openai --lang kriv --suite dev --out results/baseline-kriv-hy4-flash-nothinking --concurrency 4
KRIV_BENCH_API_KEY=... KRIV_BENCH_BASE_URL=... KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
  node cli.ts run --agent openai --lang kriv --suite dev --no-fix --out results/baseline-kriv-hy4-flash-nothinking-nofix --concurrency 4
KRIV_BENCH_API_KEY=... KRIV_BENCH_BASE_URL=... KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
  node cli.ts run --agent openai --suite dev --out results/baseline-typescript-hy4-flash-nothinking --concurrency 4
```

Without `--out`, the report goes to `results/baseline-typescript-hosted.{json,md}` for TypeScript and `results/baseline-kriv-hosted.{json,md}` for Kriv. Use `--title` to set the report title. In the report, `Started` is the earliest workspace preparation time. The run manifest stores `model`, `reasoningEffort` (`null` when the variable is unset), `concurrency`, and `noFix`; the report header shows the reasoning effort, concurrency, and fix-patch mode. The two earliest dev baselines (TypeScript and Kriv) predate `noFix` and the fix-patch row; the no-fix report has `noFix: true` and `Fix patches | removed (no-fix run)`, and the two held-out reports have `noFix: false` and `Fix patches | offered`. `--no-fix` is valid for Kriv only. It removes the offered safe-fix patch from every compile error: feedback shows `state: no-fix` and no `fix:` line, and those errors count as `compile-error-no-fix`.

Tools given to the model: `list_files`, `read_file`, `write_file` (under `src/` only), and `run_check`. The model may call `run_check` at most `maxFixRounds + 1` times (default 4 fix rounds, 5 checks). The system prompt is the same for every task and contains the task instructions, the spec, and the language reference (`reference/typescript.md` for TypeScript, `reference/kriv.md` for Kriv). For Kriv the prompt asks for `src/solution.kriv` and says not to define `fn main()`.

If a run stops early (for example after a network error that uses all retries), run the same command again with the same `--work-dir`. Tasks that already finished (a passing check, or a failed check at the limit) keep their old log and are skipped; the other tasks start from a clean workspace. A resume must use the same run ID, suite, language, model, reasoning effort, concurrency, no-fix mode, and fix-round limit; a different setting stops with an error. When a resume has no `--note`, the old manifest notes are kept.

## Check and classification

`./check.sh` runs `harness/check-entry.ts`, which:

1. Restores `tests/` from the canonical task. A changed tests hash sets `testsRestored: true`.
2. Type-checks `src/**/*.ts` and `tests/**/*.ts` with `tsc` (`strict`, `erasableSyntaxOnly`, `verbatimModuleSyntax`, `module: NodeNext`, no emit). Compile errors become `compile-error-no-fix` in the TypeScript baseline (code `TSxxxx`). The `compile-error-with-fix` cause and the `fix` field are reserved for Kriv.
3. If compile passes, runs the tests with `node --test` and a custom reporter. Assertion failures (`ERR_ASSERTION`) are `test-failure`. Non-assertion throws, timeouts, and runner crashes are `runtime-error`.
4. Prints feedback with locations, expected and actual values, failing test names, and short stack frames. The full result is appended to `.bench/checks.jsonl`.

For Kriv, `./check.sh` passes `--lang kriv`:

1. Restores `tests/` from the task's `kriv/tests/` folder (`tasks/<suite>/<id>/kriv/tests/`).
2. Runs `kriv check --json tests/solution.test.kriv` in the workspace. Each error becomes a compile error with code (`KRV-Exxx`), file, line, column, message, `fixState` (`state` from the compiler), and when present the exact patch text formatted from the compiler's `fix` edits. If any error has state `fix`, the cause is `compile-error-with-fix`; otherwise `compile-error-no-fix`. Feedback prints each error's `state` and `fix` patch. With `--no-fix`, the checker strips the `fix` state and patch from every compile error before feedback and classification, so all compile errors count as `compile-error-no-fix`. A missing compiler binary is a `KRIV-BIN` compile error.
3. If check passes, runs `kriv test --json tests/solution.test.kriv` (timeout `task.json` `timeoutMs` or 30 s). The JSON test report is mapped to test failures: `KRV-T001` (assertion), `KRV-T002`/`KRV-T003` (`expect_fail` failures) are `test-failure`; `KRV-T004` is `runtime-error` and is labeled with its inner `KRV-Rxxx` code when present; `KRV-T005`/`KRV-T006` are `runtime-error`. Feedback shows the test name, line, class, expected, actual and first difference path.
4. Prints the same feedback shape and appends the full result to `.bench/checks.jsonl`.

Check limits: a run allows `maxFixRounds + 1` checks (default 5). Further checks after a pass or after the limit are refused without logging.

## Rounds and metrics

- A **fix round** is one edit to solution code after failing feedback. The first check of a new solution hash after a failed one adds one round. Round 0 is the first draft. Repeated checks on the same solution do not add rounds.
- Each round is labeled by the cause of the failing check that triggered the edit. Its error classes come from that feedback.
- The final verification check (marked `verify: true`) decides final pass. The report counts versions of the solution, not raw check calls.
- **One-try rate**: tasks that pass with 0 or 1 fix rounds.
- **Fix success rate**: share of applied rounds where the primary error class from the feedback is gone in the next check and no new error class appears.
- Error class cost: each round's cost is split evenly over the error classes in its triggering feedback; primary cost counts only the first error class. Failed-check occurrences count every logged failing check containing the class; the final verification check is not counted.

See `results/` for the current report and full definitions.
