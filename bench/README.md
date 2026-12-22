# Kriv benchmark harness (M0)

This folder holds the M0 measurement kit from `docs/core-plan.md`:

- `harness/`: task runner, checker, cause classifier, round counter, metrics, report writer, OpenAI-compatible agent driver.
- `reference/typescript.md`: the language reference given to the agent in context for the TypeScript baseline.
- `reference/kriv.md`: the Kriv v0 reference given to the agent in context for the Kriv baseline: a short bench preamble plus `kriv/spec/reference.md` and `kriv/spec/stdlib.md`. The prompt and protocol are the same as the TypeScript baseline.
- `tasks/dev/`: the 25-task dev set. Each task has a TypeScript version and a Kriv v0 version with the same test names and test counts: spec, starter code, fixed tests, and a hidden reference solution.
- `results/`: baseline run data (`*.json`) and the report (`*.md`).

`bench/` needs Node.js 24 or newer. Install dependencies once with `npm ci` in this folder. The Kriv checks also need the compiler binary at `../kriv/target/release/kriv` (or `../kriv/target/debug/kriv`); build it with `cargo build --release --offline` in `kriv/`. Set `KRIV_BIN` to use another path.

## Baseline status

See [results/README.md](results/README.md) for what each report pair is and which one to use.

- `results/baseline-kriv.md`: **first Kriv dev-set baseline (M5)**. Kriv v0 task files, hosted model `hy4-flash` via the project endpoint (default reasoning settings, concurrency 4), fresh message history per task, 4 fix rounds, `fix` patches offered. Result: one-try rate 92.0% (23/25), final pass rate 100.0% (25/25), mean fix rounds 0.48, median 0.00, first draft pass 64.0% (16/25), 12 fix rounds, fix success rate 75.0% (9/12). Round causes: compile-error-no-fix 7, test-failure 3, runtime-error 2; compile-error-with-fix 0. Top error classes by round cost: `KRV-E007` 2.0 and `KRV-T001` 2.0, then `KRV-E101` 1.5, `KRV-E326` 1.5, `KRV-E315` 1.2. Compare it with the model-matched `baseline-typescript-hy4-flash-default` run (same model, endpoint, reasoning settings, and protocol; TypeScript one-try 100.0%, mean fix rounds 0.00, first draft 100.0%): on the dev set with this model, Kriv trails TypeScript, and both reach 100.0% final pass. The held-out set, no-fix comparison, and final report are still open. Reproduce with `node cli.ts run --agent openai --lang kriv --suite dev --out results/baseline-kriv --work-dir runs/baseline-kriv --run-id kriv-dev-hy4-flash --concurrency 4` with `KRIV_BENCH_MODEL=hy4-flash` and `KRIV_BENCH_REASONING_EFFORT` unset (build `kriv` first).
- `results/baseline-typescript-hy4-flash-default.md`: **model-matched TypeScript baseline (M5)**. TypeScript task files, hosted model `hy4-flash` via the project endpoint (default reasoning settings, `KRIV_BENCH_REASONING_EFFORT` unset, concurrency 4), fresh message history per task, 4 fix rounds. Result: one-try rate 100.0% (25/25), final pass rate 100.0% (25/25), mean fix rounds 0.00, median 0.00, first draft pass 100.0% (25/25), 0 fix rounds. All 25 tasks passed their first check, so there are no error classes. Same model and settings as `baseline-kriv`. The TypeScript run hit the ceiling of the dev set with this model. Reproduce with `node cli.ts run --agent openai --suite dev --out results/baseline-typescript-hy4-flash-default --work-dir runs/baseline-typescript-hy4-flash-default --run-id typescript-dev-hy4-flash --concurrency 4` with `KRIV_BENCH_MODEL=hy4-flash` and `KRIV_BENCH_REASONING_EFFORT` unset.
- `results/baseline-typescript-fresh.md`: **hosted-model TypeScript baseline** with a fresh message history per task. Model: `nvidia/nemotron-3.5-lightning:free` via OpenRouter. Result: one-try rate 76.0% (19/25), mean fix rounds 1.00, final pass rate 80.0% (20/25), 25 fix rounds, fix success rate 32.0% (8/25). Round causes: compile-error-no-fix 13, test-failure 10, runtime-error 2. Top error classes by round cost: `test:assertion` 10.5, `TS2345` 1.7, `runtime:Error` 1.5. Five tasks failed at the check limit: chess-move-validator, cron-next, json-patch-apply, mini-interpreter, sql-select. The dev set did not hit a ceiling.
- Reproducing this run: the model was `nvidia/nemotron-3.5-lightning:free`; the project secret `KRIV_BENCH_MODEL` now holds `hy4-flash` (used by the Kriv run), so set the model explicitly to rerun this baseline. During the run, the secret still held `nvidia/nemotron-3.5-super-vl:free`, which failed with upstream timeouts and HTTP 503 errors, so the run used the reachable sibling slug. The saved `KRIV_BENCH_BASE_URL` still ends in `/responses`; the driver trims that suffix. With the current secrets, run `node cli.ts run --agent openai --suite dev --out results/<name>`. Upstream timeouts stopped the run three times; each resume kept finished task logs.
- `results/baseline-typescript.md`: **provisional subagent baseline** (kept for history). All 25 tasks passed the first check with Freebuff coding subagents, so it shows 0 fix rounds and no error classes. The subagents inherit this chat's conversation, so this is not a fully fresh context.
- `results/baseline-typescript-v1-ceiling.{json,md}`: first dev-set ceiling run (25/25 first-check pass with subagents).
- Exploratory model runs (not official baselines): `results/baseline-typescript-hy4-flash.md` (Hy4 Flash, thinking high: one-try 100.0%, mean fix rounds 0.12) and `results/baseline-typescript-hy4-flash-nonthinking.md` (Hy4 Flash, nonthinking: one-try 84.0%, mean fix rounds 0.48). Use them only as context; the official model-matched TypeScript baseline is `baseline-typescript-hy4-flash-default`.

## Task layout

```
tasks/dev/<task-id>/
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

Each task is self-contained in one file, `src/solution.ts` (TypeScript) or `src/solution.kriv` (Kriv). In TypeScript, side effects are explicit interfaces passed as arguments: `Clock`, `Rng`, `Http`, `FileSystem`. In Kriv, the same effects use capabilities and fake providers (`needs { time }`, `fake.http`, `fake.random`, `fake.file`, `fs.*`), as recorded in `docs/m1-decisions.md` section 7 and each task's Kriv `spec.md`. Starter code always compiles and always fails at least one test in both languages. Select the language with `--lang typescript` (default) or `--lang kriv`.

## Commands

Run all commands from the `bench/` folder (or prefix paths with `bench/`).

```bash
node cli.ts list
node cli.ts validate --suite dev               # TypeScript: reference passes twice, starter compiles and fails
node cli.ts validate --suite dev --lang kriv   # Kriv: reference passes twice, starter compiles and fails
node cli.ts prepare --work-dir <dir> ...       # make isolated task workspaces for an external agent
node cli.ts collect --work-dir <dir> ...       # verify final state, compute metrics, write report
node cli.ts run --agent openai --suite dev     # run a hosted OpenAI-compatible model on the suite
node cli.ts run --agent openai --lang kriv --suite dev --out results/baseline-kriv
node cli.ts run --agent openai --suite dev --out results/baseline-typescript-hy4-flash-default --concurrency 4
node cli.ts report --in results/baseline-typescript.json
npm test                                       # harness unit tests (rounds, classifier, metrics, base URL, Kriv parsing)
```

### External agent flow (`prepare` / `collect`)

1. `node cli.ts prepare --work-dir <run-dir> --run-id <id> --task <id>...` (add `--lang kriv` for Kriv) creates one isolated workspace per task at `<run-dir>/ws/<task-id>/` and writes `<run-dir>/manifest.json`. Each TypeScript workspace has `TASK.md`, `SPEC.md`, `REFERENCE.md`, `src/solution.ts`, `tests/`, `tsconfig.json`, and `./check.sh`. Each Kriv workspace has `TASK.md`, `SPEC.md`, `REFERENCE.md`, `src/solution.kriv`, `tests/`, and `./check.sh`. The manifest records the language; a work dir cannot be resumed in a different language.
2. Give each workspace to one separate agent context. The agent edits only `src/` and runs `./check.sh`. Each check appends a full result to `.bench/checks.jsonl`. Tests are restored from the canonical task before every check, so the agent cannot change them. (`run --agent openai` is the fully fresh-context path; `prepare`/`collect` works with any external agent harness.)
3. `node cli.ts collect --work-dir <run-dir> --out results/<name>` runs a final verification on each workspace, counts fix rounds, classifies each round, writes `<name>.json` and `<name>.md`, and prints the headline numbers.

`prepare` can be called again on the same work dir to add tasks in batches; existing manifest entries are kept.

### Hosted model flow (`run --agent openai`)

The driver uses the OpenAI chat completions API with tool calls and a fresh message history per task. Set:

- `KRIV_BENCH_API_KEY` (or `OPENAI_API_KEY`)
- `KRIV_BENCH_BASE_URL` (or `OPENAI_BASE_URL`, default `https://api.openai.com/v1`)
- `KRIV_BENCH_MODEL` (or `OPENAI_MODEL`)

Optional: `KRIV_BENCH_HTTP_TIMEOUT_MS` (default 180000), `KRIV_BENCH_REASONING_EFFORT` (for example `none` to turn thinking off on providers that support it; leave it unset for the provider default, as in both `hy4-flash` dev-set baselines), and `--concurrency N` (default 1; each task still has its own fresh message history and workspace).

The base URL must point to the API root, for example `https://openrouter.ai/api/v1`. A trailing `/chat/completions` or `/responses` is removed automatically. HTTP 429 and 5xx responses get up to 5 total attempts (the first try plus 4 retries), with a wait that follows `Retry-After` (5 s steps otherwise, at most 60 s).

```bash
KRIV_BENCH_API_KEY=... KRIV_BENCH_BASE_URL=... KRIV_BENCH_MODEL=... \
  node cli.ts run --agent openai --suite dev --out results/<name>
KRIV_BENCH_API_KEY=... KRIV_BENCH_BASE_URL=... KRIV_BENCH_MODEL=... \
  node cli.ts run --agent openai --lang kriv --suite dev --out results/baseline-kriv
KRIV_BENCH_API_KEY=... KRIV_BENCH_BASE_URL=... KRIV_BENCH_MODEL=hy4-flash \
  node cli.ts run --agent openai --suite dev --out results/baseline-typescript-hy4-flash-default --concurrency 4
```

Without `--out`, the report goes to `results/baseline-typescript-hosted.{json,md}` for TypeScript and `results/baseline-kriv-hosted.{json,md}` for Kriv. Use `--title` to set the report title. In the report, `Started` is the earliest workspace preparation time.

Tools given to the model: `list_files`, `read_file`, `write_file` (under `src/` only), and `run_check`. The model may call `run_check` at most `maxFixRounds + 1` times (default 4 fix rounds, 5 checks). The system prompt is the same for every task and contains the task instructions, the spec, and the language reference (`reference/typescript.md` for TypeScript, `reference/kriv.md` for Kriv). For Kriv the prompt asks for `src/solution.kriv` and says not to define `fn main()`.

If a run stops early (for example after a network error that uses all retries), run the same command again with the same `--work-dir`. Tasks that already finished (a passing check, or a failed check at the limit) keep their old log and are skipped; the other tasks start from a clean workspace. A resume must use the same run ID, suite, language, model, and fix-round limit; a different setting stops with an error. When a resume has no `--note`, the old manifest notes are kept.

## Check and classification

`./check.sh` runs `harness/check-entry.ts`, which:

1. Restores `tests/` from the canonical task. A changed tests hash sets `testsRestored: true`.
2. Type-checks `src/**/*.ts` and `tests/**/*.ts` with `tsc` (`strict`, `erasableSyntaxOnly`, `verbatimModuleSyntax`, `module: NodeNext`, no emit). Compile errors become `compile-error-no-fix` in the TypeScript baseline (code `TSxxxx`). The `compile-error-with-fix` cause and the `fix` field are reserved for Kriv.
3. If compile passes, runs the tests with `node --test` and a custom reporter. Assertion failures (`ERR_ASSERTION`) are `test-failure`. Non-assertion throws, timeouts, and runner crashes are `runtime-error`.
4. Prints feedback with locations, expected and actual values, failing test names, and short stack frames. The full result is appended to `.bench/checks.jsonl`.

For Kriv, `./check.sh` passes `--lang kriv`:

1. Restores `tests/` from `tasks/dev/<id>/kriv/tests/`.
2. Runs `kriv check --json tests/solution.test.kriv` in the workspace. Each error becomes a compile error with code (`KRV-Exxx`), file, line, column, message, `fixState` (`state` from the compiler), and when present the exact patch text formatted from the compiler's `fix` edits. If any error has state `fix`, the cause is `compile-error-with-fix`; otherwise `compile-error-no-fix`. Feedback prints each error's `state` and `fix` patch. A missing compiler binary is a `KRIV-BIN` compile error.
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
