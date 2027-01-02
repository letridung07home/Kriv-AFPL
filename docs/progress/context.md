# Project context

Stable facts for day-to-day work. For current numbers and next steps, start at [README.md](README.md). Fix rules for v0: [fix-rules.md](fix-rules.md). Benchmark setting and locked M6 protocol: [benchmark-protocol.md](benchmark-protocol.md).

## Goal

Kriv-AFPL is an agent-first programming language. It has two goals: **growth** and **performance**. Growth means Kriv can express the programs its users need; the feature sets and order are in [language-target.md](language-target.md). Performance means AI agents write correct programs in fewer fix rounds, measured by the **one-try rate** on the same tasks and tests against TypeScript at one fixed setting ([GLOSSARY.md](../../GLOSSARY.md)). Growth sets pass the growth gate; performance changes pass the keep rule ([workflow.md](../development/workflow.md#decision-gates)). Kriv v0 is frozen and stays the baseline. M6 closed with no kept change. The v1 plan (syntax familiarity and adaptation, locked in Phase 0 on 2026-12-24) is complete and archived at [2027-01-01-v1-syntax-familiarity.md](../archive/plans/2027-01-01-v1-syntax-familiarity.md): its four experiments (`while`, bare statement `match` arms, `from` names, and `?.`/`??`/`?:`) were rejected and reverted on 2026-12-25, and the v1 Phase 4 final dev gate failed all gates with no accepted feature, so v1 closed without a freeze, held-out v2 was not run and stays locked, and v0 stays current. The G1 core syntax set growth plan is complete (2027-01-01): set 1 (`while`, bare statement `match` arms, `from` names, `?.`/`??`/`?:`) is kept in the v1 files and the plan is archived at [2027-01-01-g1-core-syntax-set.md](../archive/plans/2027-01-01-g1-core-syntax-set.md). Growth set 2 (first-class functions and closures, with higher-order library helpers) is kept in the v1 files and the plan is archived at [2027-01-01-g2-functions-and-closures.md](../archive/plans/2027-01-01-g2-functions-and-closures.md). Growth set 3 (user generics, interfaces, and type aliases) is kept in the v1 files (Phase 1 implemented 2027-01-01; Phase 2 kept 2027-01-01) and its plan is archived at [2027-01-01-g3-generics-interfaces-and-aliases.md](../archive/plans/2027-01-01-g3-generics-interfaces-and-aliases.md). The G4 numbers and text set is kept in the v1 files (Phase 1 implemented 2027-01-01; Phase 2 kept 2027-01-01) and its plan is archived at [2027-01-01-g4-numbers-and-text.md](../archive/plans/2027-01-01-g4-numbers-and-text.md), and the G5 error values and early exit set is kept in the v1 files (Phase 1 implemented 2027-01-02; Phase 2 kept 2027-01-02) with its plan archived at [2027-01-02-g5-error-values-and-early-exit.md](../archive/plans/2027-01-02-g5-error-values-and-early-exit.md); the active plan is the G6 concurrency and services growth plan in [patch-plan.md](patch-plan.md) (Phase 0 draft, 2027-01-02; set 6 `in plan`). Held-out v2 was not run and stays locked. Do not change v0 to fit the benchmark.

Use the dev set to find error classes and test fixes. Run held-out v2 once per language after the dev gates pass to confirm a gain; the older held-out set stays as history. Do not tune a fix to a task by name.

## Frozen v0 language

v0 stays frozen; M6 closed with no kept change. v1 lives in separate v1 files (`kriv/spec/v1/`, the `kriv-v1` compiler binary, `bench/reference/kriv-v1.md`, `bench/results/v1/`); the default `kriv` binary and v0 behavior are unchanged. The G1 core syntax set is kept in the v1 files (Phase 1 implemented 2027-01-01; Phase 2 kept 2027-01-01): `while`, bare statement `match` arms, `from` names, and `?.`/`??`/`?:` apply in the v1 reference, catalog, generated tables, tests, example, and `kriv-v1` binary. The archived G1 plan never edits v0 spec, behavior, tasks, or reports; v0 stays frozen and current. Growth set 2 is kept in the v1 files only: function types, lambdas, closures, `needs` with function values, comparison rules, and the four `List` helpers apply in the v1 reference, catalog, generated tables, tests, examples, and `kriv-v1` binary; it does not change v0. Growth set 3 is kept in the v1 files only: user generic types and functions, generic interfaces and bounds, and type aliases apply in the v1 reference, catalog, generated tables, tests, example, and `kriv-v1` binary; it does not change v0. Growth set 4 is kept in the v1 files only: `Float`, Float literals, patterns and operators, math helpers, character and text helpers, `Json.Float`, and `[Float]` sort apply in the v1 reference, catalog, generated tables, tests, example, and `kriv-v1` binary (Phase 1 implemented 2027-01-01; Phase 2 kept 2027-01-01); it does not change v0. Growth set 5 is kept in the v1 files only (Phase 1 implemented 2027-01-02; Phase 2 kept 2027-01-02): the built-in `Result<T, E>` type, prefix `try expr`, `KRV-E363`-`KRV-E365`, the `KRV-E107`/`KRV-E112`/`KRV-E303`/`KRV-E313`/`KRV-E360` row updates, the 2,950-token budget and 1,550-word limit, tests, and example apply in the v1 reference, catalog, generated tables, tests, example, and `kriv-v1` binary; it does not change v0. Growth set 6 is `in plan` only (Phase 0 draft, 2027-01-02; [patch-plan.md](patch-plan.md)): the memory and effects design, spec delta, tests, example, and reference draft are recorded, and no G6 feature is in the v1 files yet; v0 stays frozen.

- Rust compiler emits C; a Rust runtime supplies strings, lists, maps, JSON, HTTP, files, clock, random, and fakes.
- Pure code plus world capabilities (`console`, `fs`, `http`, `net`, `random`, `time`). No closures, user generics, threads, or servers in v0.
- One loop form: `for x in list` and `for i in a..b`. There is no `while`.
- Every compile error is structured data: code, place, found text, needed text, state, and one patch when state is `fix`. Every no-fix class stores a reason. If two repairs are plausible, the class is no-fix.
- Design rule: a feature goes in only if it removes an error class or makes a fix possible; the question for every proposal is which fix rounds it saves. This is the core plan's one rule for design choices.
- Current counts: [kriv/spec/counts.md](../../kriv/spec/counts.md) is the generated ledger for error codes, fix share, repair fixtures, stdlib signatures, reference size, token gate, measured tokens, and task-set counts. Every `fix` class has at least one fixture. `KRV-E344` is the `while` no-fix diagnostic with loop recovery.

Spec links: [reference.md](../../kriv/spec/reference.md), [stdlib.md](../../kriv/spec/stdlib.md), [errors.md](../../kriv/spec/errors.md), [no-fix.md](../../kriv/spec/no-fix.md), [semantics.md](../../kriv/spec/semantics.md), [counts.md](../../kriv/spec/counts.md), and [repairs](../../kriv/spec/repairs/README.md).

## Terms

Domain terms such as fix round, one-try rate, dev set, held-out set, and held-out v2 set are defined in [GLOSSARY.md](../../GLOSSARY.md). Metric formulas and harness counting rules stay in [bench/README.md](../../bench/README.md#rounds-and-metrics).

## Commands

Needed tools: Node.js 24 or newer, `git`, Rust (`cargo`, `rustc`), `npm`, and a C compiler (`cc`; set `KRIV_CC` to use another C compiler). From the repo root, run every required repo check with one command, or the checks for one change route with `node check.mjs <route>`:

```bash
node check.mjs
node check.mjs <route>
```

It checks the required tools for the selected steps, then runs them in order and stops at the first failure. The route names are in [AGENTS.md](../../AGENTS.md#1-route-your-change); the step commands and each route's check set live in [docs/development/routes.mjs](../development/routes.mjs). It installs benchmark dependencies in `bench/` when they are missing and does not run the hosted-model benchmarks.

Individual checks, from the repo root:

```bash
node kriv/spec/verify.mjs
node kriv/spec/v1/verify.mjs
cargo test --workspace --manifest-path kriv/Cargo.toml
node kriv/compiler/tools/gen_tables.mjs
node kriv/compiler/tools/gen_tables_v1.mjs
```

Route names, step commands, and check sets live in [routes.mjs](../development/routes.mjs); the full loop, checklists, and check list are in [workflow.md](../development/workflow.md).

For a focused loop while editing, filter one Rust test by name: `cargo test --workspace --manifest-path kriv/Cargo.toml --offline <test-name>`. Run `node kriv/spec/verify.mjs` after doc changes.

Build the compiler before benchmark runs:

```bash
cd kriv
cargo build --release --offline
```

This builds `kriv/target/release/kriv` (v0) and `kriv/target/release/kriv-v1` (v1).

From `bench/`:

```bash
npm test
node cli.ts validate --suite dev --lang kriv
node cli.ts validate --suite heldout --lang kriv
node cli.ts validate --suite heldout-v2 --lang kriv
node cli.ts validate --suite dev --lang kriv --kriv-v1
```

`collect` and `run` write a small summary `<name>.json` in git and a full `<name>.full.json` (gitignored). When `GITHUB_TOKEN` or `GH_TOKEN` is set with release write access, they upload the full file to the `bench-runs` GitHub release automatically before writing the summary. Publish a full file by hand after a token-less run from `bench/`:

```bash
node cli.ts publish-full results/<stage-folder>/<name>.full.json
```

Dev run (set the API key, base URL, and model in the environment; keep secrets out of files):

```bash
cd bench
KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
  node cli.ts run --agent openai --lang kriv --suite dev \
  --out results/<stage-folder>/<name> --work-dir runs/<name> --run-id <id> --concurrency 4
```

Use the folder for the run's stage and phase for `<stage-folder>` ([results/README.md](../../bench/results/README.md#folder-layout)). The harness runs Kriv v0 by default; add `--kriv-v1` with `--lang kriv` for a v1 run, which uses `bench/reference/kriv-v1.md` and the `kriv-v1` binary. A v0 run must not be saved under `results/v1/`. See [bench/README.md](../../bench/README.md) for all run, resume, collect, and report commands. Raw run data stays in `bench/runs/`; report pairs go in the folder for their stage and phase under `bench/results/`.

## File map

| Path | Role |
| --- | --- |
| [`GLOSSARY.md`](../../GLOSSARY.md) | Domain terms: one definition per term for the project and benchmark. |
| [`AGENTS.md`](../../AGENTS.md) | Agent entry point: route by change type, guardrails, and finish steps. |
| [`README.md`](../../README.md) | Repo overview and links to the main owner docs. |
| [`check.mjs`](../../check.mjs) | One local check command: `node check.mjs [route]` runs the full required set or one change route from [routes.mjs](../development/routes.mjs), checks the required tools, and stops at the first failure. |
| [`docs/development/routes.mjs`](../development/routes.mjs) | Change route module: ordered check step commands, route check sets for `check.mjs`, and labels; `verify.mjs` checks that route and step data is complete. |
| [`.github/workflows/spec.yml`](../../.github/workflows/spec.yml) | CI on pushes to `main` and pull requests: runs `node kriv/spec/verify.mjs`. |
| [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) | CI on pushes to `main` and pull requests that change `kriv/`, `bench/`, `check.mjs`, `docs/development/routes.mjs`, or workflows: runs `node check.mjs`. |
| [`kriv/spec/reference.md`](../../kriv/spec/reference.md) | Language reference given to the benchmarked agent; inside the token budget. |
| [`kriv/spec/semantics.md`](../../kriv/spec/semantics.md) | Live v0 rules kept outside the reference: pinned grammar and semantics, CLI contract, runtime model, test runner, and real and fake providers. |
| [`kriv/spec/stdlib.md`](../../kriv/spec/stdlib.md) | Stdlib signatures and rules, one line each; source for the generated compiler table. |
| [`kriv/spec/errors.md`](../../kriv/spec/errors.md) | Source of truth for every error code, state, message, and reason. |
| [`kriv/spec/m0-errors.md`](../../kriv/spec/m0-errors.md) | TypeScript baseline error classes and the Kriv answer for each. |
| [`kriv/spec/no-fix.md`](../../kriv/spec/no-fix.md) | Generated list of no-fix compile classes with reasons. |
| [`kriv/spec/counts.md`](../../kriv/spec/counts.md) | Generated counts: error codes, fix share, repair fixtures, stdlib signatures, reference size, token gate, measured tokens, and task-set counts. |
| [`kriv/spec/reference-tokens.json`](../../kriv/spec/reference-tokens.json) | Measured tokenizer counts for the reference; update with `reference.md`. |
| [`kriv/spec/repairs/`](../../kriv/spec/repairs/README.md) | Repair fixtures: `broken/`, `fixed/`, and exact `error.json` data. |
| [`kriv/spec/spec_sources.mjs`](../../kriv/spec/spec_sources.mjs) | Shared spec-source reader and ledger calculation for `gen_tables.mjs` and `verify.mjs`: parses the catalog and stdlib list, measures the reference, validates the repair fixtures (shape, templates, patches, coverage, README table, numbering), and lists the task sets once. |
| [`kriv/spec/v1/`](../../kriv/spec/v1/README.md) | v1 spec tree: v1 reference, stdlib copy, v1 error catalog, generated v1 no-fix list and counts ledger, `spec_sources.mjs`, and `verify.mjs`. Frozen v0 spec files stay in the parent folder. |
| [`kriv/spec/verify.mjs`](../../kriv/spec/verify.mjs) | Spec, fixture, and doc checks on top of `spec_sources.mjs` and `docs/development/routes.mjs`: bench reference sync, repair-fixture problems, counts ledger, links, anchors, reachability, and route/step data completeness. |
| [`kriv/spec/v1/verify.mjs`](../../kriv/spec/v1/verify.mjs) | v1 checks on top of `kriv/spec/v1/spec_sources.mjs`: token gate, keywords, v1 catalog, stdlib copy, generated v1 files, v1 doc links and reachability, `bench/reference/kriv-v1.md` sync, and the built `kriv-v1 spec` output when a binary exists. |
| [`kriv/compiler/tools/gen_tables.mjs`](../../kriv/compiler/tools/gen_tables.mjs) | Writes `catalog.rs`, `stdlib.rs`, `no-fix.md`, and `counts.md` from the shared spec-source reader and ledger. |
| [`kriv/compiler/tools/gen_tables_v1.mjs`](../../kriv/compiler/tools/gen_tables_v1.mjs) | Writes the v1 `catalog_v1.rs`, `kriv/spec/v1/no-fix.md`, and `kriv/spec/v1/counts.md` from the v1 sources; v0 generated files are not touched. |
| [`kriv/compiler/src/lexer.rs`](../../kriv/compiler/src/lexer.rs) | Tokens, keywords, and lex errors. |
| [`kriv/compiler/src/ast.rs`](../../kriv/compiler/src/ast.rs) | Syntax tree, types, and the error and edit data shapes. |
| [`kriv/compiler/src/parser.rs`](../../kriv/compiler/src/parser.rs) | Recursive-descent parser, syntax errors, and parser recovery. |
| [`kriv/compiler/src/diagnostics.rs`](../../kriv/compiler/src/diagnostics.rs) | Error construction from catalog templates and fix edits. |
| [`kriv/compiler/src/loader.rs`](../../kriv/compiler/src/loader.rs) | Module loading: imports, files, and import cycle and duplicate errors. |
| [`kriv/compiler/src/checker/`](../../kriv/compiler/src/checker/) | Name, type, call, condition, statement, and needs checks: `types.rs`, `exprs.rs`, `calls.rs`, `cond.rs`, `stmts.rs`, `needs.rs`, `decls.rs`; shared state in `mod.rs`, `model.rs`, `context.rs`. |
| [`kriv/compiler/src/fixer.rs`](../../kriv/compiler/src/fixer.rs) | Applies one-patch edits from errors to source files, across files when needed. |
| [`kriv/compiler/src/formatter.rs`](../../kriv/compiler/src/formatter.rs) | Canonical formatter: one layout, no line wrap. |
| [`kriv/compiler/src/codegen.rs`](../../kriv/compiler/src/codegen.rs) | Emits C11 that links the runtime static library. |
| [`kriv/compiler/src/driver.rs`](../../kriv/compiler/src/driver.rs) | Commands `check`, `fix`, `fmt`, `test`, `build`, `run`, and `spec`; calls the C compiler. |
| [`kriv/compiler/src/catalog.rs`](../../kriv/compiler/src/catalog.rs) | Generated v0 error catalog tables (never edit by hand). |
| [`kriv/compiler/src/catalog_v1.rs`](../../kriv/compiler/src/catalog_v1.rs) | Generated v1 error catalog tables (never edit by hand). |
| [`kriv/compiler/src/stdlib.rs`](../../kriv/compiler/src/stdlib.rs) | Generated stdlib tables (never edit by hand). |
| [`kriv/compiler/src/v1.rs`](../../kriv/compiler/src/v1.rs), [`main_v1.rs`](../../kriv/compiler/src/main_v1.rs) | Runtime v1 mode switch and the `kriv-v1` binary entry; the default `kriv` binary runs with v1 mode off. |
| [`kriv/compiler/tests/`](../../kriv/compiler/tests/) | Integration tests: `m2.rs` repairs, sample, spec command, formatter; `m3.rs` world and fakes; `m4.rs` fix and no-fix classes; `v1.rs` v1 scaffold baseline test; `v1_core_syntax.rs` G1 core syntax set tests; `v1_functions.rs` G2 functions and closures tests, including the example test; `v1_generics.rs` G3 generics, interfaces, and aliases tests, including the example test; `v1_numbers_text.rs` G4 numbers and text tests, including the example test; `v1_results.rs` G5 Result and try tests, including the example and task-validation tests. Totals come from the generated tables and `kriv/spec/counts.md`. |
| [`kriv/runtime/src/world.rs`](../../kriv/runtime/src/world.rs) | World capability ABI; real providers for run and build, fake providers for test. |
| [`kriv/runtime/src/world_real.rs`](../../kriv/runtime/src/world_real.rs) | Real world providers for `kriv run` and `kriv build`. |
| [`kriv/runtime/src/world_fake.rs`](../../kriv/runtime/src/world_fake.rs) | Deterministic fake world providers for `kriv test`. |
| [`kriv/runtime/src/test.rs`](../../kriv/runtime/src/test.rs) | Test harness: expectations, pass and error results, and reporting. |
| [`kriv/runtime/src/runtime.rs`](../../kriv/runtime/src/runtime.rs) | Runtime state, failures, handlers, and stack frames. |
| [`kriv/runtime/src/`](../../kriv/runtime/src/) other modules | Values, collections, strings, JSON, equality, escaping, rendering, and RNG. |
| [`kriv/examples/`](../../kriv/examples/) | Sample programs: `sample/`, its broken copy, `world/`, the `v1-core-syntax/` example for the kept G1 set, the `v1-functions/` example for the kept G2 set, the `v1-generics/` example for the kept G3 set, the `v1-numbers-text/` example for the kept G4 set, and the `v1-results/` example for the kept G5 set. |
| [`bench/cli.ts`](../../bench/cli.ts) | Commands: `list`, `validate`, `prepare`, `collect`, `run`, and `report`. |
| [`bench/harness/tasks.ts`](../../bench/harness/tasks.ts), [`types.ts`](../../bench/harness/types.ts) | Task loading and shared types. |
| [`bench/harness/checker.ts`](../../bench/harness/checker.ts) | Restores tests, compiles, runs tests, and formats feedback; batches TypeScript compile checks. |
| [`bench/harness/classify.ts`](../../bench/harness/classify.ts) | Parses compiler and test output into error classes and round causes. |
| [`bench/harness/rounds.ts`](../../bench/harness/rounds.ts) | Counts rounds and fix success from check logs. |
| [`bench/harness/metrics.ts`](../../bench/harness/metrics.ts) | Computes metrics and class costs, and renders the Markdown report. |
| [`bench/harness/workspace.ts`](../../bench/harness/workspace.ts) | Makes isolated task workspaces and `./check.sh`. |
| [`bench/harness/validate.ts`](../../bench/harness/validate.ts) | Validates the dev, held-out, and held-out v2 task sets for both languages. |
| [`bench/harness/collect.ts`](../../bench/harness/collect.ts) | Final verification, run manifest, and report output. |
| [`bench/harness/report.ts`](../../bench/harness/report.ts) | Report file split: small summary JSON with `fullReport` URL, bytes, and SHA-256, plus the full JSON; default `bench-runs` release URL. |
| [`bench/harness/publish.ts`](../../bench/harness/publish.ts) | Uploads full report JSON files to assets of the `bench-runs` GitHub release (create release, skip matching SHA-256, replace). |
| [`bench/harness/agent-openai.ts`](../../bench/harness/agent-openai.ts) | Hosted OpenAI-compatible agent driver and resume logic. |
| [`bench/harness/check-entry.ts`](../../bench/harness/check-entry.ts) | Entry for workspace `./check.sh`. |
| [`bench/harness/reporter.mjs`](../../bench/harness/reporter.mjs) | Custom `node --test` reporter. |
| [`bench/harness/harness.test.ts`](../../bench/harness/harness.test.ts) | Harness unit tests. |
| [`bench/reference/typescript.md`](../../bench/reference/typescript.md), [`kriv.md`](../../bench/reference/kriv.md), [`kriv-v1.md`](../../bench/reference/kriv-v1.md) | Language references given to the benchmarked agent; `kriv.md` is v0 (default runs), `kriv-v1.md` is v1 (`--kriv-v1` runs). |
| [`bench/tasks/dev/`](../../bench/tasks/dev/), [`bench/tasks/heldout/`](../../bench/tasks/heldout/), [`bench/tasks/heldout-v2/`](../../bench/tasks/heldout-v2/) | Dev, held-out, and held-out v2 task sets, TypeScript and Kriv versions. |
| [`bench/results/`](../../bench/results/README.md) | Kept reports in stage/phase folders and the report catalogue: `.md` and small summary `.json` in git; full `.full.json` in the `bench-runs` GitHub release. |
| `bench/runs/` | Raw benchmark workspaces, manifests, and check logs (ignored by git; created by a run). |
| [`docs/`](../) | Progress notes, development guide, and archive. |
| [`docs/development/`](../development/workflow.md) | Workflow, file checklists, check rules, templates, and change routes (`routes.mjs`). |
| [`docs/archive/`](../archive/README.md) | Archived stage records (M1-M5 plans and reports), old logs and results, and the [plans index](../archive/plans/README.md). |
| [`docs/progress/`](README.md) | Current state, stable context, fix rules, benchmark protocol, dev results, v1 plan, spec delta and split scope files, experiments, and log. |
