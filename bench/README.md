# Kriv benchmark harness (M0)

This folder holds the M0 measurement kit from `docs/core-plan.md`:

- `harness/`: task runner, checker, cause classifier, round counter, metrics, report writer, OpenAI-compatible agent driver.
- `reference/typescript.md`: the language reference given to the agent in context for the TypeScript baseline. A Kriv reference replaces it later; the prompt and protocol stay the same.
- `tasks/dev/`: the 25-task dev set. Each task has a spec, starter code, fixed tests, and a hidden reference solution.
- `results/`: baseline run data (`*.json`) and the report (`*.md`).

`bench/` needs Node.js 24 or newer. Install dependencies once with `npm install` in this folder.

## Baseline status

See [results/README.md](results/README.md) for why there are three report pairs and which one to use.

- `results/baseline-typescript-fresh.md`: **hosted-model baseline** with a fresh message history per task. Model: `nvidia/nemotron-3.5-lightning:free` via OpenRouter. Result: one-try rate 76.0% (19/25), mean fix rounds 1.00, final pass rate 80.0% (20/25), 25 fix rounds, fix success rate 32.0% (8/25). Round causes: compile-error-no-fix 13, test-failure 10, runtime-error 2. Top error classes by round cost: `test:assertion` 10.5, `TS2345` 1.7, `runtime:Error` 1.5. Five tasks failed at the check limit: chess-move-validator, cron-next, json-patch-apply, mini-interpreter, sql-select. The dev set did not hit a ceiling.
- Reproducing this run: the project secret `KRIV_BENCH_MODEL` is now `nvidia/nemotron-3.5-lightning:free`, the model used here. During the run, the secret still held `nvidia/nemotron-3.5-super-vl:free`, which failed with upstream timeouts and HTTP 503 errors, so the run used the reachable sibling slug. The saved `KRIV_BENCH_BASE_URL` still ends in `/responses`; the driver trims that suffix. With the current secrets, run `node cli.ts run --agent openai --suite dev --out results/<name>`. Upstream timeouts stopped the run three times; each resume kept finished task logs.
- `results/baseline-typescript.md`: **provisional subagent baseline** (kept for history). All 25 tasks passed the first check with Freebuff coding subagents, so it shows 0 fix rounds and no error classes. The subagents inherit this chat's conversation, so this is not a fully fresh context.
- `results/baseline-typescript-v1-ceiling.{json,md}`: first dev-set ceiling run (25/25 first-check pass with subagents).

## Task layout

```
tasks/dev/<task-id>/
  task.json                  id, title, difficulty, needs, optional timeoutMs
  spec.md                    the full task spec shown to the agent
  starter/src/solution.ts    the file the agent edits
  tests/solution.test.ts     fixed tests, reset before every check
  solution/src/solution.ts   hidden reference solution; used by validate only
```

Each task is self-contained in one file, `src/solution.ts`. Side effects are explicit interfaces passed as arguments: `Clock`, `Rng`, `Http`, `FileSystem`. Tests pass fake implementations, so all tasks are deterministic and fit the Kriv v0 capability list. Starter code always compiles and always fails at least one test.

## Commands

Run all commands from the `bench/` folder (or prefix paths with `bench/`).

```bash
node cli.ts list
node cli.ts validate --suite dev            # reference passes twice, starter compiles and fails
node cli.ts prepare --work-dir <dir> ...    # make isolated task workspaces for an external agent
node cli.ts collect --work-dir <dir> ...    # verify final state, compute metrics, write report
node cli.ts run --agent openai --suite dev  # run a hosted OpenAI-compatible model on the suite
node cli.ts report --in results/baseline-typescript.json
npm test                                     # harness unit tests (rounds, classifier, metrics, base URL)
```

### External agent flow (`prepare` / `collect`)

1. `node cli.ts prepare --work-dir <run-dir> --run-id <id> --task <id>...` creates one isolated workspace per task at `<run-dir>/ws/<task-id>/` and writes `<run-dir>/manifest.json`. Each workspace has `TASK.md`, `SPEC.md`, `REFERENCE.md`, `src/solution.ts`, `tests/`, `tsconfig.json`, and `./check.sh`.
2. Give each workspace to one separate agent context. The agent edits only `src/` and runs `./check.sh`. Each check appends a full result to `.bench/checks.jsonl`. Tests are restored from the canonical task before every check, so the agent cannot change them. (`run --agent openai` is the fully fresh-context path; `prepare`/`collect` works with any external agent harness.)
3. `node cli.ts collect --work-dir <run-dir> --out results/<name>` runs a final verification on each workspace, counts fix rounds, classifies each round, writes `<name>.json` and `<name>.md`, and prints the headline numbers.

`prepare` can be called again on the same work dir to add tasks in batches; existing manifest entries are kept.

### Hosted model flow (`run --agent openai`)

The driver uses the OpenAI chat completions API with tool calls and a fresh message history per task. Set:

- `KRIV_BENCH_API_KEY` (or `OPENAI_API_KEY`)
- `KRIV_BENCH_BASE_URL` (or `OPENAI_BASE_URL`, default `https://api.openai.com/v1`)
- `KRIV_BENCH_MODEL` (or `OPENAI_MODEL`)

Optional: `KRIV_BENCH_HTTP_TIMEOUT_MS` (default 180000), `KRIV_BENCH_REASONING_EFFORT` (for example `none` to turn thinking off on providers that support it), and `--concurrency N` (default 1; each task still has its own fresh message history and workspace).

The base URL must point to the API root, for example `https://openrouter.ai/api/v1`. A trailing `/chat/completions` or `/responses` is removed automatically. HTTP 429 and 5xx responses get up to 5 total attempts (the first try plus 4 retries), with a wait that follows `Retry-After` (5 s steps otherwise, at most 60 s).

```bash
KRIV_BENCH_API_KEY=... KRIV_BENCH_BASE_URL=... KRIV_BENCH_MODEL=... \
  node cli.ts run --agent openai --suite dev --out results/<name>
```

Without `--out`, the report goes to `results/baseline-typescript-hosted.{json,md}`. Use `--title` to set the report title. In the report, `Started` is the earliest workspace preparation time.

Tools given to the model: `list_files`, `read_file`, `write_file` (under `src/` only), and `run_check`. The model may call `run_check` at most `maxFixRounds + 1` times (default 4 fix rounds, 5 checks). The system prompt is the same for every task and contains the task instructions, the spec, and `reference/typescript.md`.

If a run stops early (for example after a network error that uses all retries), run the same command again with the same `--work-dir`. Tasks that already finished (a passing check, or a failed check at the limit) keep their old log and are skipped; the other tasks start from a clean workspace. A resume must use the same run ID, suite, model, and fix-round limit; a different setting stops with an error. When a resume has no `--note`, the old manifest notes are kept.

## Check and classification

`./check.sh` runs `harness/check-entry.ts`, which:

1. Restores `tests/` from the canonical task. A changed tests hash sets `testsRestored: true`.
2. Type-checks `src/**/*.ts` and `tests/**/*.ts` with `tsc` (`strict`, `erasableSyntaxOnly`, `verbatimModuleSyntax`, `module: NodeNext`, no emit). Compile errors become `compile-error-no-fix` in the TypeScript baseline (code `TSxxxx`). The `compile-error-with-fix` cause and the `fix` field are reserved for Kriv.
3. If compile passes, runs the tests with `node --test` and a custom reporter. Assertion failures (`ERR_ASSERTION`) are `test-failure`. Non-assertion throws, timeouts, and runner crashes are `runtime-error`.
4. Prints feedback with locations, expected and actual values, failing test names, and short stack frames. The full result is appended to `.bench/checks.jsonl`.

Check limits: a run allows `maxFixRounds + 1` checks (default 5). Further checks after a pass or after the limit are refused without logging.

## Rounds and metrics

- A **fix round** is one edit to solution code after failing feedback. The first check of a new solution hash after a failed one adds one round. Round 0 is the first draft. Repeated checks on the same solution do not add rounds.
- Each round is labeled by the cause of the failing check that triggered the edit. Its error classes come from that feedback.
- The final verification check (marked `verify: true`) decides final pass. The report counts versions of the solution, not raw check calls.
- **One-try rate**: tasks that pass with 0 or 1 fix rounds.
- **Fix success rate**: share of applied rounds where the primary error class from the feedback is gone in the next check and no new error class appears.
- Error class cost: each round's cost is split evenly over the error classes in its triggering feedback; primary cost counts only the first error class. Failed-check occurrences count every logged failing check containing the class; the final verification check is not counted.

See `results/` for the current report and full definitions.
