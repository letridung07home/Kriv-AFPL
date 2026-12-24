# Kriv core plan

Status: M5 complete (2026-12-22). The five core decisions are settled and the v0 spec is frozen: [kriv/spec/](../../kriv/spec/README.md). The Rust compiler and runtime build pure programs and world programs end to end. Every fix class has a repair test, and the remaining no-fix compile classes are listed with reasons. The 25 dev tasks now have Kriv v0 files, and the dev-set TypeScript and Kriv baselines are published at one fixed model and setting (`hy4-flash`, thinking off): one-try rates 96.0% and 56.0%, mean fix rounds 0.32 and 1.36. The Kriv no-fix comparison is also done: one-try rate 56.0% (14/25), final pass 88.0% (22/25), mean fix rounds 1.60. The 25 held-out tasks are built with TypeScript and Kriv v0 files; three tests were added (two in `http-list-items`, one in `notes-index`) and the final revised set was run once per language at the same setting: TypeScript one-try 100.0% (25/25), final pass 100.0% (25/25), mean fix rounds 0.12; Kriv one-try 88.0% (22/25), final pass 96.0% (24/25), mean fix rounds 0.56. Decisions and outputs: [m1-decisions.md](m1-decisions.md), [m2-decisions.md](m2-decisions.md), [m3-decisions.md](m3-decisions.md), [m4-decisions.md](m4-decisions.md), [m5-decisions.md](m5-decisions.md), [m5-report.md](m5-report.md).

Stage outputs and counts below are historical records as last updated at M5 close; current counts are in [kriv/spec/counts.md](../../kriv/spec/counts.md).

## 1. Decisions so far

1. **Main number: one-try rate.** A task succeeds when it passes all tests with at most 1 fix round.
2. **Build: a native compiler in Rust.**
3. **v0 scope:** pure code and core types, plus HTTP client, network, files, time, and random. No closures, user generics, threads, or servers in v0.
4. **Errors without a safe repair:** fix most, label the rest. Every error class has a tested fix or a visible no-fix label with a reason.
5. **Build shape:** the Rust compiler emits C. The system C compiler turns that into a native binary. A Rust runtime library supplies strings, lists, maps, JSON, HTTP, files, clock, and random. Normal builds link the real runtime. Test builds link the fake runtime only.

Why the C output first: it needs the least code generation work and uses a mature optimizer. The Kriv compiler is one Rust binary; it calls the system C compiler to build the program. Cranelift or LLVM can replace the C output later. The front end and the runtime do not change.

## 2. The number we serve

**Fix round:** one edit to solution code after the agent gets feedback. Feedback is a compile error, a failed test, or a runtime error. A `kriv fix` run that applies a patch counts as the edit it makes; a check with no new edit adds no round. The first draft is round 0.

**Main number: one-try rate.** The share of tasks that pass all tests with 0 or 1 fix rounds.

Report next to it:

- mean and median fix rounds;
- the share at 0 rounds and at 2 or more rounds;
- final pass rate (does the agent finish at all?);
- fix success rate (an applied fix removes the error and adds no new error);
- wall-clock time per task, compile time included (secondary number).

The exact target is set after the baseline run. Direction: mean at or below 1, and one-try rate at least twice the baseline.

### How we measure

- A task has a short spec, starter files, tests, and one command to check the work. The agent can read and run the tests. It cannot edit them; the harness resets them.
- Tests for every language are deterministic and cannot be edited. The difference between languages is how much help the agent gets to write code that passes them.
- Dev set: about 25 tasks. We use it to find error classes and design fixes.
- Held-out set: about 25 tasks. We run it once for the final claim.
- Same model, same prompt, same reference in context, fresh context per task. Repeat with a second model if budget allows.
- Baseline: the same tasks in TypeScript. Same spec, same tests; only the language changes. Exception: a task that passes an object of functions (for example `Rng` in `seeded-shuffle`, `AttemptService` in `retry-backoff`) is rewritten in Kriv to the same logic over capability calls, with fakes that script and observe the calls, because v0 has no interfaces or first-class functions. The task skill and the assertions keep the same meaning; identity checks become mutation checks. [m1-decisions.md](m1-decisions.md) section 7 lists each disclosed change and its pinned test translation.
- Comparison run: Kriv with the `fix` field removed from errors. The gap to full Kriv shows what the fixes themselves give.
- Every failed check counts, including test failures and runtime errors. A test failure is feedback too.
- Each round is labeled by cause: compile error with fix, compile error without fix, test failure, runtime error. This tells us where to spend the next work.

## 3. One rule for design choices

A feature goes in only if it removes an error class or makes a fix possible. The question for every proposal is: which fix rounds does it save?

## 4. What each pillar means in code

| Pillar | What we build | How we check it |
| --- | --- | --- |
| Errors with a fix | Every error is data, not text: code, file and place, found text, needed text, a fix state, and one patch (an exact text edit). `kriv fix` applies safe patches. Error text is fixed per code. | For each error class with a fix, a broken program and its repair. Apply the patch: the error is gone and no new error appears. No error without a code. Each no-fix class has a stored reason and a count. |
| One way to write each thing | Closed grammar with one spelling per idea. No macros, traits, inheritance, operator overloading, implicit conversions, or truthiness. One loop form, one error model, one import form. | Tests reject alias forms. Each feature is listed once in the reference. A new feature needs a removed error class. |
| Side effects in the type | Every function lists `needs`. The capability list is closed and ordered. A call needs the callee's capabilities. The checker pushes them up to the root. A declared capability that is not used is also an error. Test blocks are roots too; their needs must be fakeable. | Missing capability: the fix adds it along the whole call chain up to the root, in one patch. Pure code cannot reach the world. |
| Deterministic tests | Test mode links only fake providers: fake clock, fixed random seed, fake network, fresh temp folder. Time moves only when the program sleeps or advances it. Maps keep a fixed iteration order. No threads in v0. | Run every test twice and in reverse order: same result. A test that needs a capability outside the fake set fails to compile. A network call with no fake route fails with the method and URL. |
| Stable text | One formatter (the one standard layout). It never wraps lines by width and never aligns columns. It keeps statement order. | Format twice: same text. Change one token: the diff touches only that line. Error text matches stored samples. |
| Small reference | One reference file, generated from the compiler's own tables. Budget: the full grammar fits in 2,000 tokens. Target: the whole reference (types, effects, test rules) also fits in 2,000 tokens. Stdlib signatures and error codes are generated one-line lists. `kriv spec` prints it. | CI counts tokens. Every keyword and error code appears once. A feature that does not fit is cut. |

### The error model in more detail

- The compiler shows all independent errors in one run. One agent edit can then fix several errors and save a round.
- Every error has a code, a place in the file, the found text, and the needed text.
- Every error class has one of two states:
  - **fix:** one tested patch. `kriv fix` can apply it.
  - **no-fix:** a visible label with a reason. This is a tracked defect, not a resting place.
- A fix must be safe. It removes the error and does not guess about values or intent. If two repairs are plausible, the class is no-fix.
- The benchmark report gives the share of errors that carry a fix, and the no-fix codes that cost the most rounds. M4 works that list down in cost order.
- Test failures get the same care: failing line, expected value, actual value, and the first difference. They get a patch only when the repair is mechanical, such as a missing import.

Example error, for `main` that calls `total` (which needs `time`) but lists only `http`:

```
KRV-E204  app.kriv:5:11   state: fix
  main calls total, which needs time. main does not list it.
  found:  needs { http }
  needed: needs { http, time }
  fix:    app.kriv:5:11  replace `needs { http }` with `needs { http, time }`
```

The same fields are available as JSON for tools.

## 5. How the pieces fit

```
kriv (Rust compiler binary)
  syntax    lexer, parser, syntax tree, formatter
  check     types, needs, error catalog, fix patches
  codegen   typed program -> C
  driver    calls cc, links the runtime, builds and runs tests
kriv-runtime (Rust library with a C interface)
  values    strings, lists, maps, JSON
  world     clock, random, HTTP, network, files, console
  modes     run = real providers, test = fake providers
kriv/spec/  reference, error catalog, generated one-line lists
bench/      harness, dev set (TypeScript and Kriv v0 files), held-out set, baselines
```

## 6. Risks

- **The number can mislead.** We fix the counting rules before the first run, use held-out tasks, and run the no-fix comparison.
- **Semantic errors may dominate.** A correct fix engine does not help if the agent writes the wrong function. We track why every round happened. If most rounds are semantic, we fix docs, examples, and types before adding more fixes.
- **A native toolchain adds steps.** Each program build calls the C compiler, and that time counts in wall-clock. We measure compile time from M2 and keep the generated C small. A C compiler is required; Linux and macOS have one by default.
- **A language is big.** The walking skeleton is small on purpose. v0 excludes closures, generics, threads, and servers.
- **Optimizing for one model.** We check at least one other model when budget allows, and we never tune fixes to a benchmark task by name.

## 7. Order of work

### M0: Measure first

Build the harness and the TypeScript baseline. Run the dev set.

Output: baseline fix rounds, and the error classes that cost the most rounds, with each round labeled by cause.

We do not freeze the language before this.

### M1: Freeze the v0 spec

Write the reference (2,000-token budget), the error list for the top error classes from M0, and 10 broken programs with their repairs.

Settle the remaining language questions: syntax, core types, memory model, error model, modules, and the first stdlib signatures.

Done (2026-12-21). Output: [kriv/spec/reference.md](../../kriv/spec/reference.md) (1,882 `cl100k_base` tokens, CI gate 1,962 ≤ 2,000), [kriv/spec/errors.md](../../kriv/spec/errors.md) (81 codes, 11 fix classes), [kriv/spec/m0-errors.md](../../kriv/spec/m0-errors.md) (all error classes in the TypeScript baseline), [kriv/spec/repairs/](../../kriv/spec/repairs/README.md) (10 broken programs with one-patch repairs), [kriv/spec/stdlib.md](../../kriv/spec/stdlib.md) (54 one-line signatures; 53 at M1, M5 added `fake.missing_file`). `node kriv/spec/verify.mjs` passes every check. See [m1-decisions.md](m1-decisions.md).

### M2: Walking skeleton

Build the Rust compiler and runtime: syntax, checker, formatter, fixer, C output, runtime library, and driver. Commands: `kriv check`, `kriv fix`, `kriv fmt`, `kriv test`, `kriv build`, `kriv run`, `kriv spec`. Pure language first. Errors come out as data.

Done when one sample program becomes a native binary and passes its tests, and a broken version is repaired by one patch.

Done (2026-12-22). Output: Rust workspace with `kriv/compiler/` (`kriv` binary: `check`, `fix`, `fmt`, `test`, `build`, `run`, `spec`) and `kriv/runtime/` (`kriv-runtime` static library with a C interface); C output linked with the system C compiler; errors as JSON data; `kriv/compiler/tests/m2.rs` covers the 10 repair fixtures, the sample, and `kriv spec`; [kriv/examples/sample/](../../kriv/examples/sample/app.kriv) passes 4 tests in both pass orders, builds a native binary, and its [broken copy](../../kriv/examples/sample-broken/app.kriv) is repaired by one `kriv fix` patch. See [m2-decisions.md](m2-decisions.md). `node kriv/spec/verify.mjs` still passes every check.

### M3: World and fake tests

Add the capability list (`time`, `random`, `http`, `net`, `fs`, and the rest). Build the runtime in two modes: real providers for `build` and `run`, fake providers for `test`. Test builds link the fake runtime only. A test whose needs include a capability outside the fake set fails to compile. Add fixed iteration order and per-test isolation.

Done when the same test gives the same result twice and in reverse order, and a network call with no fake route fails with the method and URL.

Done (2026-12-22). Output: real providers for `console`, `fs`, `http`, `net`, `random`, and `time` in `kriv build` and `kriv run`; fake providers in `kriv test`, whose builds link `libkriv_runtime_fake.a` only; a test that needs `net` fails to check with [KRV-E401](../../kriv/spec/errors.md); each test runs in its own child process with a fresh fake world and a 5000 ms timeout (`KRIV_TEST_TIMEOUT_MS` overrides it; KRV-T005 reports `limit: N ms`); a call with no fake route fails with `KRV-R007 no fake route: {method} {url}`; [kriv/examples/world/app.kriv](../../kriv/examples/world/app.kriv) passes 7 tests in both pass orders; `kriv/compiler/tests/m3.rs` adds 13 integration tests. See [m3-decisions.md](m3-decisions.md). `node kriv/spec/verify.mjs` still passes every check.

### M4: Fix coverage

Take the top error classes from M0 and from real runs. Add a fix test for each. Keep the no-fix list short and visible.

Done (2026-12-22). Output: six new safe fix classes (`KRV-E337` TypeScript members, `KRV-E338` `.len()`, `KRV-E339` Int for String at a call, `KRV-E340` missing nullable field, `KRV-E341` TypeScript type names, `KRV-E342` import path form); the fixer now applies one patch across files (cross-file `KRV-E204`); 19 repair fixtures in [kriv/spec/repairs/](../../kriv/spec/repairs/README.md) cover every fix class; [kriv/spec/no-fix.md](../../kriv/spec/no-fix.md) and `kriv spec` show the 56 remaining no-fix compile classes with reasons (including the later `KRV-E344` `while` diagnostic); the catalog (88 codes, 17 fix classes) keeps every no-fix reason; `kriv/compiler/tests/m4.rs` adds 13 integration tests (14 after `KRV-E344`). See [m4-decisions.md](m4-decisions.md). `node kriv/spec/verify.mjs` passes every check.

### M5: First real number

Run the held-out set. Run the TypeScript baseline and the no-fix comparison. Publish a short report. Pick the next step from the data: more fixes, faster builds, or more language.

Done (2026-12-22). The 25 dev tasks now have Kriv v0 files (`bench/tasks/dev/<id>/kriv/`: spec, starter, tests, reference solution) using the section 7 mapping, and the harness accepts `--lang kriv` for `validate`, `prepare`, and `run`. Both dev-set baselines use one fixed setting: `hy4-flash` via the project hosted endpoint, `KRIV_BENCH_REASONING_EFFORT=none` (thinking off), concurrency 4, fresh chat per task, and 4 fix rounds. The run manifest and report header record `reasoningEffort` and `concurrency`. TypeScript baseline ([baseline-typescript-hy4-flash-nothinking.md](../../bench/results/m5/baseline-typescript-hy4-flash-nothinking.md)): one-try rate 96.0% (24/25), final pass rate 96.0% (24/25), mean fix rounds 0.32, first draft pass 80.0% (20/25), 8 fix rounds (test-failure 7, compile-error-no-fix 1); json-patch-apply failed at the limit. Kriv baseline ([baseline-kriv-hy4-flash-nothinking.md](../../bench/results/m5/baseline-kriv-hy4-flash-nothinking.md)): one-try rate 56.0% (14/25), final pass rate 92.0% (23/25), mean fix rounds 1.36, fix success rate 41.2% (14/34), first draft pass 40.0% (10/25); 34 rounds (compile-error-no-fix 24, test-failure 6, compile-error-with-fix 3, runtime-error 1); top classes by round cost: `KRV-E007` 5.5, `KRV-E303` 5.2, `KRV-T001` 5.0, `KRV-E101` 4.1. TypeScript leads on every pass-rate and fix-round measure on the dev set; neither run hit the ceiling. The no-fix Kriv comparison ([baseline-kriv-hy4-flash-nothinking-nofix.md](../../bench/results/m5/baseline-kriv-hy4-flash-nothinking-nofix.md)) uses the same settings with `--no-fix`, which removes the offered safe-fix patch from compile feedback: one-try rate 56.0% (14/25), final pass rate 88.0% (22/25), mean fix rounds 1.60, fix success rate 45.0% (18/40), first draft pass 32.0% (8/25); 40 rounds (compile-error-no-fix 31, test-failure 8, runtime-error 1; compile-error-with-fix 0). The full Kriv run had only 3 fix-class rounds (none a fix success), and first-draft passes differ between the two Kriv runs (10/25 vs 8/25), so the offered patches show no clear benefit on the dev set. A first baseline attempt found a codegen bug for temporaries in `else if` conditions; it is fixed with a regression test in `kriv/compiler/tests/m2.rs`, and the published runs use the fixed build. The final short report is [m5-report.md](m5-report.md); it recommends more fixes for the highest-cost no-fix compile classes. Details: [m5-decisions.md](m5-decisions.md).

Held-out check (final revised set, one run per language, 2026-12-22). The held-out set has 25 new tasks in `bench/tasks/heldout/<id>/` (225 files: TypeScript and Kriv v0 versions with matching test names and counts; 14 pure, 6 time, 2 http, 2 fs, 1 random; 3 easy, 17 medium, 5 hard; no title overlap with dev). Three tests were added to both languages before this run: two in `http-list-items` for the 100-page cap (exactly 100 pages and a 101st page) and one in `notes-index` for the listed-file missing-read path. The `http-list-items` 101st-page test queues 101 responses with `next: null` on the 101st, so an uncapped solution fails the assertion instead of timing out. The Kriv fake fs gained `fake.missing_file(path)` for the missing-read test (stdlib signatures 53 → 54; compiler and runtime tests in `kriv/compiler/tests/m3.rs` pass). Validation passes for both languages (25/25 each). TypeScript ([baseline-typescript-heldout-hy4-flash-nothinking.md](../../bench/results/m5/baseline-typescript-heldout-hy4-flash-nothinking.md)): one-try rate 100.0% (25/25), final pass rate 100.0% (25/25), first draft pass 88.0% (22/25), mean fix rounds 0.12, 3 rounds (test-failure 3; all 3 fixed: business-days, business-hours and version-compare, 1 round each); no task failed. Kriv ([baseline-kriv-heldout-hy4-flash-nothinking.md](../../bench/results/m5/baseline-kriv-heldout-hy4-flash-nothinking.md)): one-try rate 88.0% (22/25), final pass rate 96.0% (24/25), first draft pass 68.0% (17/25), mean fix rounds 0.56, fix success rate 50.0% (7/14); 14 rounds (compile-error-no-fix 9, test-failure 5; 0 fix-class rounds), top classes by round cost `KRV-T001` 5.0, `KRV-E101` 1.9, `KRV-E315` 1.2, `KRV-E317` 1.0; business-days failed (3 rounds, 5 checks, final test-failure). TypeScript passed all three added tests on their first check. Kriv passed the notes-index missing-read test on its first check and http-list-items (all 8 tests, including both cap tests) on its final check after 4 compile-error rounds. On the final revised set TypeScript leads on one-try (100.0% vs 88.0%), first draft, mean fix rounds, fix success rate and final pass (100.0% vs 96.0%; TypeScript reached both ceilings). The held-out Kriv run had no compile error with a fix, so it does not test the offered patches further. No-fix mode was not run on held-out (the no-fix comparison is dev-only); the difficulty labels are author estimates. Details: [m5-decisions.md](m5-decisions.md).

## 8. Not in v0

No macros, traits, inheritance, operator overloading, or implicit conversions. No closures or first-class functions. No user-defined generics. No threads or async. No package registry. No server framework.

Each of these can return later. Each one must show that it lowers fix rounds.

## 9. M1 decisions (settled)

Settled in [m1-decisions.md](m1-decisions.md) and [kriv/spec/reference.md](../../kriv/spec/reference.md):

- Syntax: brace-based, newline-terminated, no semicolons; one loop form (`for`), `match` for unions, top-level functions, `test` blocks.
- Core types: Int (no Float), Bool, String, Null, `[T]`, `Map<V>`, nominal structs and tagged unions, `T | Null`, built-in `Json`; no user generics, closures, regex or async.
- Memory: reference-counted heap handles for List, Map, struct and union; immutable Int/Bool/Null/String; structural `==`.
- Error model: compile errors as data with `fix` or `no-fix`; runtime failures `KRV-Rxxx`; test failures `KRV-Txxx` with first difference.
- Modules: one file = one module; `import { names } from "./path.kriv"`; all top-level names exported; acyclic.
- Needs: closed ordered list `console, fs, http, net, random, time`; test blocks are roots and must use fakeable capabilities.
- Stdlib: [kriv/spec/stdlib.md](../../kriv/spec/stdlib.md).

M5 (first real number) is complete: the dev-set TypeScript and Kriv baselines and the Kriv no-fix comparison are published, and the final revised held-out set was run once per language (TypeScript one-try 100.0%, final pass 100.0%; Kriv one-try 88.0%, final pass 96.0%) at one fixed model and setting (`hy4-flash`, thinking off). The final short report ([m5-report.md](m5-report.md)) recommended more fixes for the highest-cost no-fix compile classes. After M5, the feasibility review found no other safe narrow fix, so no plan is open ([patch-plan.md](../progress/patch-plan.md)). A harder held-out set or a second model is needed to measure further gains.
