# Kriv benchmark harness

This folder holds the benchmark measurement kit:

- [translation.md](translation.md): the Kriv translation rules that map the TypeScript tasks to Kriv v0 capabilities, fakes, and explicit types.
- `harness/`: task runner, checker, cause classifier, round counter, metrics, report writer, OpenAI-compatible agent driver.
- [reference/typescript.md](reference/typescript.md): the language reference given to the agent in context for the TypeScript baseline.
- [reference/kriv.md](reference/kriv.md): the Kriv v0 reference given to the agent in context for the Kriv baseline: a short bench preamble plus `kriv/spec/reference.md` and `kriv/spec/stdlib.md`. The prompt and protocol are the same as the TypeScript baseline. `node kriv/spec/verify.mjs` checks that the body from `# Kriv v0 reference` equals `reference.md` plus `stdlib.md`.
- [reference/kriv-v1.md](reference/kriv-v1.md): the Kriv v1 reference for v1 benchmark runs: a v1 bench preamble plus `kriv/spec/v1/reference.md` and `kriv/spec/v1/stdlib.md`. Only the harness v1 mode (`--kriv-v1` with `--lang kriv`) uses it; default Kriv runs stay v0. `node kriv/spec/v1/verify.mjs` checks that the body from `# Kriv v1 reference` equals the v1 reference plus stdlib.
- `tasks/dev/`, `tasks/heldout/`, and `tasks/heldout-v2/`: the dev, held-out, and harder held-out v2 task sets. Each task has a TypeScript version and a Kriv v0 version with the same test names and test counts: spec, starter code, fixed tests, and a hidden reference solution. The older held-out set stays as history; the held-out v2 set is the harder set built in M6 Phase 0 (run rules: [benchmark-protocol.md](../docs/progress/benchmark-protocol.md#benchmark-setting)). The final revised held-out set has three added tests: two in `http-list-items` (the 101st-page test queues 101 responses so an uncapped solution fails its assertion) and one in `notes-index`.
- `results/`: kept reports in stage/phase folders: `*.md` and the small summary `*.json` in git; the full `*.full.json` is gitignored and published to the `bench-runs` GitHub release. See [results/README.md](results/README.md).

`bench/` needs Node.js 24 or newer. Install dependencies once with `npm ci` in this folder. The Kriv checks also need the compiler binary at `../kriv/target/release/kriv` (or `../kriv/target/debug/kriv`); build it with `cargo build --release --offline` in `kriv/`. Set `KRIV_BIN` to use another path.

## Reports

Kept reports are grouped by stage and phase; what each one is, the conventions they share, and their headline results are in [results/README.md](results/README.md). Each report has a readable `.md`, a small summary `.json` tracked in git (`meta`, `metrics`, and a `fullReport` URL with byte size and SHA-256), and a full `.full.json` stored outside git as an asset of the `bench-runs` GitHub release. `collect` and `run` write all three files and upload the full file automatically when `GITHUB_TOKEN` or `GH_TOKEN` is set in the environment; without a token, `publish-full` uploads it later. Raw run data stays in `runs/` (ignored by git).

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

`<suite>` is `dev`, `heldout`, or `heldout-v2`; the current task counts are in [kriv/spec/counts.md](../kriv/spec/counts.md). Each task is self-contained in one file, `src/solution.ts` (TypeScript) or `src/solution.kriv` (Kriv). In TypeScript, side effects are explicit interfaces passed as arguments: `Clock`, `Rng`, `Http`, `FileSystem`. In Kriv, the same effects use capabilities and fake providers (`needs { time }`, `fake.http`, `fake.random`, `fake.file`, `fake.missing_file`, `fs.*`), as recorded in [translation.md](translation.md) and each task's Kriv `spec.md`. Starter code always compiles and always fails at least one test in both languages. Select the language with `--lang typescript` (default) or `--lang kriv`.

## Commands

Run all commands from the `bench/` folder (or prefix paths with `bench/`).

```bash
node cli.ts list
node cli.ts validate --suite dev               # TypeScript: reference passes twice, starter compiles and fails
node cli.ts validate --suite dev --lang kriv   # Kriv: reference passes twice, starter compiles and fails
node cli.ts validate --suite heldout           # TypeScript held-out: all valid
node cli.ts validate --suite heldout --lang kriv  # Kriv held-out: all valid
node cli.ts validate --suite heldout-v2        # TypeScript held-out v2: all valid
node cli.ts validate --suite heldout-v2 --lang kriv  # Kriv held-out v2: all valid
node cli.ts prepare --work-dir <dir> ...       # make isolated task workspaces for an external agent
node cli.ts collect --work-dir <dir> --out results/m6/phase1/<name>  # verify final state, compute metrics, write summary, full report, and .md
node cli.ts run --agent openai --suite dev --out results/m6/phase1/<name> --concurrency 4
node cli.ts publish-full results/m6/phase1/<name>.full.json  # upload a full report by hand (collect/run do this automatically when GITHUB_TOKEN or GH_TOKEN is set)
node cli.ts report --in results/m6/phase1/<name>.json
npm test                                       # harness unit tests (rounds, classifier, metrics, base URL, Kriv parsing, manifest checks)
```

The full dev run command is in [workflow.md](../docs/development/workflow.md#4-run-and-judge-the-dev-set); flag usage text is in `cli.ts`. Put each new report in the folder for its stage and phase (folders: [results/README.md](results/README.md#folder-layout)); the examples use `results/m6/phase1/<name>`. To reproduce a kept report, use its path under `results/` for `--out` and its name for `--work-dir` (`runs/<name>`); the `*.json` manifest records the model, reasoning effort, concurrency, and `noFix` mode.

### External agent flow (`prepare` / `collect`)

1. `node cli.ts prepare --work-dir <run-dir> --run-id <id> --task <id>...` (add `--lang kriv` for Kriv) creates one isolated workspace per task at `<run-dir>/ws/<task-id>/` and writes `<run-dir>/manifest.json`. Each TypeScript workspace has `TASK.md`, `SPEC.md`, `REFERENCE.md`, `src/solution.ts`, `tests/`, `tsconfig.json`, and `./check.sh`. Each Kriv workspace has `TASK.md`, `SPEC.md`, `REFERENCE.md`, `src/solution.kriv`, `tests/`, and `./check.sh`. Add `--no-fix` (Kriv only) to remove the offered safe-fix patch from compile feedback; the workspace `./check.sh` passes `--no-fix` too. The manifest records the language and no-fix mode; a work dir cannot be resumed in a different language or no-fix mode.
2. Give each workspace to one separate agent context. The agent edits only `src/` and runs `./check.sh`. Each check appends a full result to `.bench/checks.jsonl`. Tests are restored from the canonical task before every check, so the agent cannot change them. (`run --agent openai` is the fully fresh-context path; `prepare`/`collect` works with any external agent harness.)
3. `node cli.ts collect --work-dir <run-dir> --out results/m6/phase1/<name>` runs a final verification on each workspace, counts fix rounds, classifies each round, writes the full `<name>.full.json` (gitignored), the small summary `<name>.json`, and `<name>.md`, and prints the headline numbers. When `GITHUB_TOKEN` or `GH_TOKEN` is set, `collect` uploads the full file to the `bench-runs` release before it writes the summary; if the upload fails, the command fails and does not write the summary (the full file and `.md` stay locally). Without a token, run `node cli.ts publish-full results/m6/phase1/<name>.full.json` later (see [results/README.md](results/README.md#full-reports-outside-git)).

`prepare` can be called again on the same work dir to add tasks in batches; existing manifest entries are kept.

### Kriv v1 mode

Add `--kriv-v1` together with `--lang kriv` to `validate`, `prepare`, or `run` to measure Kriv v1 rules. It applies to Kriv only. The v1 rules include the kept G1 core syntax set (`while`, bare statement `match` arms, `from` names, and `?.`/`??`/`?:`), kept on 2027-01-01 ([archived G1 plan](../docs/archive/plans/2027-01-01-g1-core-syntax-set.md); reports in `results/g1/`), the kept G2 functions and closures set (function types, lambdas, closures, `needs` with function values, comparison rules, and the four `List` helpers), kept on 2027-01-01 ([archived G2 plan](../docs/archive/plans/2027-01-01-g2-functions-and-closures.md); reports in `results/g2/`), and the kept G3 generics, interfaces, and type aliases set (generic types and functions, interfaces and bounds, and type aliases), kept on 2027-01-01 ([archived G3 plan](../docs/archive/plans/2027-01-01-g3-generics-interfaces-and-aliases.md); reports in `results/g3/`), the kept G4 numbers and text set (`Float`, math helpers, character and text helpers, `Json.Float`, and `[Float]` sort), kept on 2027-01-01 ([archived G4 plan](../docs/archive/plans/2027-01-01-g4-numbers-and-text.md); reports in `results/g4/`), and the kept G5 error values and early exit set (built-in `Result<T, E>` and prefix `try`), kept on 2027-01-02 ([archived G5 plan](../docs/archive/plans/2027-01-02-g5-error-values-and-early-exit.md); reports in `results/g5/`). The earlier single-form v1 experiments were rejected and reverted on 2026-12-25, and the v1 Phase 4 dev gate ran with no feature delta that failed. A v1 workspace copies `reference/kriv-v1.md` to `REFERENCE.md`, writes `TASK.md` with "Kriv v1 rules", and `./check.sh` runs the `kriv-v1` binary. Build it with `cargo build --release --offline --manifest-path kriv/Cargo.toml`; set `KRIV_V1_BIN` to use another path. The workspace `.bench/meta.json`, the run manifest, and the report `meta` record `krivV1: true`, and the report Run table shows the Kriv v1 language baseline. Default Kriv runs stay v0 with `reference/kriv.md` and the `kriv` binary (`KRIV_BIN` overrides it). A work directory cannot be resumed with a different `--kriv-v1` setting:

```bash
node cli.ts validate --suite dev --lang kriv --kriv-v1
KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
  node cli.ts run --agent openai --lang kriv --kriv-v1 --suite dev --concurrency 4 \
  --out results/v1/phase4/<name> --work-dir runs/<name> --run-id <id>
```

### Hosted model flow (`run --agent openai`)

The driver uses the OpenAI chat completions API with tool calls and a fresh message history per task. Set:

- `KRIV_BENCH_API_KEY` (or `OPENAI_API_KEY`)
- `KRIV_BENCH_BASE_URL` (or `OPENAI_BASE_URL`, default `https://api.openai.com/v1`)
- `KRIV_BENCH_MODEL` (must be `hy4-flash`; the default when unset or empty)

Optional: `KRIV_BENCH_HTTP_TIMEOUT_MS` (default 180000), `KRIV_BENCH_REASONING_EFFORT` (must be `none`, thinking off; the default when unset or empty), and `--concurrency N` (default 1; each task still has its own fresh message history and workspace).

The driver enforces the fixed setting before it prepares a workspace or sends a request, and again before each task starts. Any other `KRIV_BENCH_MODEL` or `KRIV_BENCH_REASONING_EFFORT` value stops the run with an error, because another model or thinking setting can change results and increase cost. `OPENAI_MODEL` is ignored. All kept runs use `--concurrency 4`.

The base URL must point to the API root, for example `https://openrouter.ai/api/v1`. A trailing `/chat/completions` or `/responses` is removed automatically. HTTP 429 and 5xx responses get up to 5 total attempts (the first try plus 4 retries), with a wait that follows `Retry-After` (5 s steps otherwise, at most 60 s).

```bash
KRIV_BENCH_API_KEY=... KRIV_BENCH_BASE_URL=... KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
  node cli.ts run --agent openai --suite dev --out results/m6/phase1/<name>
KRIV_BENCH_API_KEY=... KRIV_BENCH_BASE_URL=... KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
  node cli.ts run --agent openai --lang kriv --suite dev --out results/m6/phase1/<name> --concurrency 4
```

`--out` is required for `run` and `collect`, and must use the folder for the report's stage and phase; the examples use `results/m6/phase1/<name>` (see [results/README.md](results/README.md#folder-layout)). Use `--title` to set the report title. `collect` and `run` write the summary `<name>.json`, the full `<name>.full.json`, and `<name>.md`. When `GITHUB_TOKEN` or `GH_TOKEN` is set, they upload the full file to the `bench-runs` release before writing the summary; without a token, publish it later with `node cli.ts publish-full <name>.full.json` (needs `GITHUB_TOKEN` or `GH_TOKEN` with release write access). In the report, `Started` is the earliest workspace preparation time. The run manifest stores `model`, `reasoningEffort` (`none` for new runs; older reports may show `null` or a provider default), `concurrency`, and `noFix`; the report header shows the reasoning effort, concurrency, and fix-patch mode. `--no-fix` is valid for Kriv only. It removes the offered safe-fix patch from every compile error: feedback shows `state: no-fix` and no `fix:` line, and those errors count as `compile-error-no-fix`.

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

Terms are defined in [GLOSSARY.md](../GLOSSARY.md): fix round, first draft, one-try rate, final pass rate, fix success rate, round cause, and class round cost. Harness rules:

- The first check of a new solution hash after a failed one adds one round. Repeated checks on the same solution do not add rounds.
- Each round is labeled by the cause of the failing check that triggered the edit. Its error classes come from that feedback.
- The final verification check (marked `verify: true`) decides final pass. The report counts versions of the solution, not raw check calls.
- Failed-check occurrences count every logged failing check containing the class; the final verification check is not counted.

See [results/README.md](results/README.md) for the report pairs and their headline results.
