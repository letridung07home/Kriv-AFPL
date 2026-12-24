# M2 decisions (walking skeleton)

*Historical record. Current state and numbers: [docs/progress/README.md](../progress/README.md) and [context.md](../progress/context.md).*

Status: M2 complete (2026-12-22). Scope: the pure language. World calls (`console`, `fs`, `http`, `net`, `random`, `time`, `fake`) type-check, but `kriv build`, `kriv run` and `kriv test` stop with a driver error that names the call and M3. The fake and real providers arrive in M3.

## Layout

- `kriv/compiler/` is the Rust crate `kriv` (library plus one binary). Modules: `lexer`, `parser`, `ast`, `loader`, `checker`, `formatter`, `fixer`, `codegen`, `driver`, `catalog`, `stdlib`. `checker/` splits the check phases: `model` (shared data), `context` (shared checker state, lookups and exit analysis), `types` (type resolution and fit), `decls` (functions and tests), `stmts` (statements and lvalues), `cond` (conditions, match and patterns), `exprs` (expressions and operators), `calls` (call checks), `needs` (capability analysis), with `mod.rs` as the entry point and phase order.
- `kriv/runtime/` is the Rust crate `kriv-runtime`, built as `staticlib` with a C header (`kriv/runtime/src/kriv_runtime.h`). It owns values, reference counting, equality, JSON, rendering, and the test/report harness. `lib.rs` is the module facade; modules by concern: `value` (values, heap objects, reference counting, temps), `runtime` (failure state, handlers, frames), `construct` (C ABI constructors), `int`, `string`, `collections` (lists, maps, structs, unions), `equality`, `escape` (shared string escaping), `render` (rendering and diff paths), `json`, and `test` (test/report harness).
- `kriv/compiler/build.rs` runs `rustc` to build `libkriv_runtime.a` and embeds it, plus the header, in the compiler binary. `kriv build` writes the C file, header and static library to a temp folder, then calls `cc -std=c11 -O2` (override with `KRIV_CC`) and links `-lm -lpthread -ldl`.
- `kriv/compiler/src/catalog.rs` and `kriv/compiler/src/stdlib.rs` are generated from `kriv/spec/errors.md` and `kriv/spec/stdlib.md` by `kriv/compiler/tools/gen_tables.mjs` (run from anywhere). `kriv spec` prints `kriv/spec/reference.md`, then the generated stdlib and error one-line lists. `kriv/spec/verify.mjs` checks the built binary's `kriv spec` output when a binary exists.

## Runtime model

- Every Kriv value is a 16-byte cell `KVal { int64_t tag; int64_t payload; }` (Null, Bool, Int, String, List, Map, Struct, Variant). Strings hold Unicode scalar vectors; Int is 64-bit wrapping.
- Heap objects (`KStr`, `KList`, `KMap`, `KStruct`, `KVariant`) start with a refcount header. List, Map, struct and union are shared handles; mutation is visible through all handles.
- Generated functions keep every owned heap reference in a frame temp list (`KTemps`). `kriv_keep(&_t, v)` registers a reference; `kriv_temps_release(&_t)` releases all at function exit. Runtime mutation helpers retain new values and release old ones. A cycle is allowed; it is not freed.
- Runtime failures use `setjmp`/`longjmp` handlers. The runtime raises numeric R codes (1..9); tests use 1001..1006. A failure leaks the active frame temps (accepted in M2; test processes are short-lived).
- Structural equality detects cycles with a visited set and fails with KRV-R009.
- Type ids: 1 = `Json`, 2 = `HttpRequest`, 3 = `HttpResponse`, user types start at 4. Generated C defines `kriv_program_info` (type id, name, field and variant names in declaration order) for value rendering and first-difference paths.

## Front end and fixes

- Errors are data: `code`, `file`, `line`, `column`, `state`, `message`, `found`, `needed`, and for `fix` one patch (list of exact edits with the same field names). Text output is fixed per code; `--json` prints an array of error objects.
- All independent errors are reported in one run. Parser recovery limits follow-on errors; type error nodes stop checks that depend on them.
- The checker runs declarations, then signatures, then function and test bodies. It fills `expr.ty`, `expr.res`, pattern bindings and field orders for codegen.
- The ten `kriv/spec/repairs/` fixtures are compiler tests: `kriv check --json` in the fixture's `broken/` folder must equal its `error.json` exactly, and `kriv fix` must produce the fixture's `fixed/` files and leave zero errors.
- `kriv fix` applies safe patches per round: patches whose edits overlap an earlier patch in the same file are skipped for that round. The driver re-checks and repeats (at most 16 rounds) until the entry is clean or no patch applies, so a clause with two unused capabilities, or an unsorted list with unused capabilities, is cleared cleanly. A fix is reported as applied only after its file is written. With `--json` it prints `{"applied":[...],"remaining":[...]}` when it applied a fix and the remaining error array when it applied none.

## Codegen

- One C function per Kriv function (`kfn_m<module>_<name>`) and per test (`ktest_m<module>_<index>`). Tests call `kriv_enter(name)`; `main` runs every test in the entry file and its imports twice: pass 0 forward, pass 1 reversed. A test result that differs between passes becomes KRV-T006.
- Expressions evaluate into C temporaries; heap results are kept in the frame temp list. Argument and field order: expressions evaluate in source order; struct and named-variant fields are stored in declaration order (missing optional fields are not allowed; the checker reports E310).
- `and`/`or` short-circuit. `+` on Strings calls `kriv_str_concat`; `< <= > >=` on Strings use `kriv_str_cmp`.
- `match` becomes an if/else-if chain. Pattern literal temps are emitted before the chain; arm bindings are emitted inside the arm block. Union matches are exhaustive by the checker.
- `expect a == b` calls `kriv_t_expect_eq` (first difference path); `expect a != b` calls `kriv_t_expect_ne`; other `expect` calls `kriv_t_expect_bool`. `expect_fail expr, "msg"` pushes a handler, and compares the raised message on failure (KRV-T002 when nothing fails, KRV-T003 on a different message). An uncaught runtime failure inside a test becomes KRV-T004.
- World calls are rejected at codegen with the M3 message after a successful check.

## Driver commands

- `kriv check [--json] <file>`: exit 0 when clean; 1 with errors.
- `kriv fix [--json] <file>`: applies safe patches, re-checks, exits 0 when clean.
- `kriv fmt [--check|-w|--write] <file>...`: default prints formatted text; `--check` exits 1 and lists files that differ; `-w` writes in place. Format twice gives the same text. Trailing comments stay after their statement or block header; remaining comments before the next statement or at end of file.
- `kriv test [--json] <file>`: checks, builds all tests across the entry and imported modules, runs them twice, prints the summary (or JSON), exits 0 only when every test passes in both passes.
- `kriv build <file> [-o <out>]`: checks for errors and a `main`, rejects world calls, writes the binary (default name: entry file stem in the current folder).
- `kriv run <file>`: builds in a temp folder and runs the binary, returning its exit code.
- `kriv spec`: prints the frozen reference followed by the generated stdlib signatures and error catalog lines.

## Tests and sample

- `kriv/examples/sample/` is a pure two-file program (structs, unions, match, loops, lists, maps, strings, JSON, tests) with a `main`. `kriv test kriv/examples/sample/app.kriv` passes 4 tests in both pass orders; `kriv build` produces a native binary and `kriv run` exits 0.
- `kriv/examples/sample-broken/` is the same program with one `String + Int` error (KRV-E318). One `kriv fix` patch repairs it to the exact sample text and its tests pass.
- `kriv/compiler/tests/m2.rs` has 13 integration tests: the ten repair fixtures, the sample test/build/run flow, the broken-sample repair, `kriv spec` table checks, the M3 world-call error, multi-error check output, multi-round needs fixes (E202/E203/E205), E109 duplicate import message and fix, formatter trailing comments and idempotence, nullable `+` single error, Unicode simple case mapping, compact JSON first-difference paths, import cycle chains, E310 needed text, build temp folder cleanup, and the runtime C header matching the Rust exports.

## Deferred to M3 or later

- World runtime in real and fake modes, per-test isolation, fake clock/fs/http/random logs, and `net` E401: M3.
- KRV-T005 test timeout: the runner default limit is set in M3 (`docs/m1-decisions.md`).
- Runtime failures leak active temps (longjmp skips release); acceptable for the short-lived test and CLI processes.
- The JSON parser stops at 512 nested arrays or objects and returns `null` beyond that depth; strict RFC 8259 has no depth limit, so revisit if a task needs deeper input.
- The test harness has no timeout yet; the default limit for KRV-T005 is set in M3.
