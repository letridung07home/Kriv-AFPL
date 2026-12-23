# Project context

Stable facts for day-to-day work. For current numbers and next steps, start at [README.md](README.md).

## Goal

Kriv-AFPL is an agent-first programming language. We compare Kriv v0 with TypeScript on the same tasks and tests. The main number is the **one-try rate**: the share of tasks that pass all tests with 0 or 1 fix rounds.

Use the 25-task dev set to find error classes and test fixes. Run the 25-task held-out set once after dev improves to confirm a gain. Do not tune a fix to a task by name.

## Frozen v0 language

- Rust compiler emits C; a Rust runtime supplies strings, lists, maps, JSON, HTTP, files, clock, random, and fakes.
- Pure code plus world capabilities (`console`, `fs`, `http`, `net`, `random`, `time`). No closures, user generics, threads, or servers in v0.
- One loop form: `for x in list` and `for i in a..b`. There is no `while`.
- Every compile error is structured data: code, place, found text, needed text, state, and one patch when state is `fix`. Every no-fix class stores a reason. If two repairs are plausible, the class is no-fix.
- Current counts: 88 codes (73 compile: 17 `fix`, 56 `no-fix` with reasons; 9 runtime; 6 test) and 19 repair fixtures. Every `fix` class has at least one fixture. `KRV-E344` is the `while` no-fix diagnostic with loop recovery.

Spec links: [reference.md](../../kriv/spec/reference.md), [stdlib.md](../../kriv/spec/stdlib.md), [errors.md](../../kriv/spec/errors.md), [no-fix.md](../../kriv/spec/no-fix.md), and [repairs](../../kriv/spec/repairs/README.md).

## Benchmark setting

All kept M5 runs use the same setting:

- hosted `hy4-flash`, thinking off: `KRIV_BENCH_REASONING_EFFORT=none`;
- concurrency 4, a fresh chat per task, and 4 fix rounds (5 checks);
- dev set: 25 tasks, with TypeScript, Kriv, and Kriv no-fix runs;
- held-out set: 25 tasks, with one TypeScript run and one Kriv run.

The no-fix run removes the offered fix patch from compile feedback (`--no-fix`), so fix-class errors count as `compile-error-no-fix`. A resume must use the same model, reasoning effort, concurrency, and no-fix mode. Full details: [m5-report.md](../m5-report.md) and [m5-decisions.md](../m5-decisions.md).

## Terms

- **Fix round:** one edit to solution code after failing feedback. The first draft is round 0.
- **One-try rate:** tasks that pass with 0 or 1 fix rounds.
- **Final pass rate:** tasks that pass at the end, within the round limit.
- **Fix success rate:** applied rounds where the primary error class goes away and no new class appears.
- **Round cause:** `compile-error-no-fix`, `compile-error-with-fix`, `test-failure`, or `runtime-error`.
- **Class round cost:** each failing round's cost is split evenly over its error classes; primary cost counts only the first class.

## Rules for new fixes

1. Target the no-fix compile classes by round cost: all no-fix classes with cost at least 2.0 on dev, plus classes with cost at least 0.9 on held-out. Reassess a low-cost class before spending work on it. Held-out cost can select a target; held-out runs only confirm a gain after dev improves. Do not tune a fix to held-out or to a task by name.
2. Add a patch only when it is exact and deterministic and does not need the author's value, branch, or name choice.
3. Do not mark a broad class as `fix` if only a narrow case is safe. Add a narrow fix class and keep the broad class `no-fix` for the other cases.
4. Each fix class needs a repair fixture: `broken/`, `fixed/`, and `error.json` with one error and one patch that gives a clean check. Raw fixture rules are in [repairs/README.md](../../kriv/spec/repairs/README.md).
5. Re-run the dev set after each new fix at the same setting. Keep the fix only if tasks in that class need fewer rounds and one-try rises without new failures. Re-run held-out once after dev improves.
6. Stop work on a class when it no longer appears at the top of round cost.

## Commands

Needed tools: Node.js 24 or newer, `git`, Rust (`cargo`, `rustc`), `npm`, and a C compiler (`cc`; set `KRIV_CC` to use another C compiler). From the repo root, run every required repo check with one command:

```bash
node check.mjs
```

It checks the required tools first, then runs in order and stops at the first failure: `git diff HEAD --check`, `cargo test --workspace --manifest-path kriv/Cargo.toml --offline`, the release build, `node kriv/spec/verify.mjs`, `npm ci` in `bench/` when dependencies are missing, `npm test`, `npm run typecheck`, and `validate` for the dev and held-out sets in TypeScript and Kriv. It does not run the hosted-model benchmarks.

Individual checks, from the repo root:

```bash
node kriv/spec/verify.mjs
cargo test --workspace --manifest-path kriv/Cargo.toml
node kriv/compiler/tools/gen_tables.mjs
```

Build the compiler before benchmark runs:

```bash
cd kriv
cargo build --release --offline
```

From `bench/`:

```bash
npm test
node cli.ts validate --suite dev --lang kriv
node cli.ts validate --suite heldout --lang kriv
```

Dev run (set the API key, base URL, and model in the environment; keep secrets out of files):

```bash
cd bench
KRIV_BENCH_MODEL=hy4-flash KRIV_BENCH_REASONING_EFFORT=none \
  node cli.ts run --agent openai --lang kriv --suite dev \
  --out results/<name> --work-dir runs/<name> --run-id <id> --concurrency 4
```

See [bench/README.md](../../bench/README.md) for all run, resume, collect, and report commands. Raw run data stays in `bench/runs/`; reports and JSON stay in `bench/results/`.

## File map

| Path | Role |
| --- | --- |
| `AGENTS.md` | Agent entry point: reading order by change type, guardrails, and links to the owner docs. |
| `check.mjs` | One local check command: tool check, whitespace check, Rust tests and release build, spec checks, harness tests and typecheck, and Kriv and TypeScript task validation. |
| `.github/workflows/spec.yml` | CI on every push and pull request: spec, fixture, count, link, and anchor checks. |
| `.github/workflows/ci.yml` | CI on changes to `kriv/`, `bench/`, `check.mjs`, and workflows: runs `node check.mjs`. |
| `kriv/compiler/src/parser.rs` | Parser and syntax errors (E0xx). |
| `kriv/compiler/src/checker/` | Names, types, calls, conditions, statements, and needs checks. |
| `kriv/compiler/src/fixer.rs` | Applies one-patch edits from errors to source files. |
| `kriv/compiler/src/catalog.rs` | Generated error catalog tables. |
| `kriv/compiler/tools/gen_tables.mjs` | Writes `catalog.rs`, `stdlib.rs`, and `no-fix.md` from `errors.md` and `stdlib.md`. |
| `kriv/spec/errors.md` | Source of truth for every error code and reason. |
| `kriv/spec/repairs/` | Broken and fixed programs with exact `error.json` data. |
| `kriv/compiler/tests/` | Integration tests (`m2.rs`, `m3.rs`, `m4.rs`) and fixture runner. |
| `kriv/spec/verify.mjs` | Spec, fixture, doc number, summary count, link, and anchor checks. |
| `bench/tasks/` | Dev and held-out task files for TypeScript and Kriv. |
| `bench/results/` | Kept baseline reports and JSON. |
| `bench/runs/` | Raw benchmark workspaces, manifests, and check logs. |
| `docs/` | Stage plans, decisions, M5 report, this progress folder, the development guide, and archived plans. |
| `docs/development/` | Stable development workflow, checklists, and templates. |
| `docs/archive/plans/` | Archived finished, replaced, or rejected plans and their index. |
| `docs/progress/` | Current state, stable context, dev results, patch plan, and log. |
