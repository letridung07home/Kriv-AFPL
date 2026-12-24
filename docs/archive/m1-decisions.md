# M1 decisions: Kriv v0 spec

*Historical record. Current state and numbers: [docs/progress/README.md](../progress/README.md) and [context.md](../progress/context.md).*

Status: **M1 complete** (2026-12-21). The v0 spec is frozen. This page records the settled decisions and the M1 outputs; the language itself is [kriv/spec/reference.md](../../kriv/spec/reference.md).

## M1 outputs

| Output | Where | Result |
| --- | --- | --- |
| Reference within the 2,000-token budget | [kriv/spec/reference.md](../../kriv/spec/reference.md) | 1,882 `cl100k_base` tokens (1,886 `o200k_base`), 6,668 characters, 1,094 words. CI gate `ceil(chars / 3.4)` = 1,962 ≤ 2,000. |
| Error catalog | [kriv/spec/errors.md](../../kriv/spec/errors.md) | 81 codes: 66 compile (11 `fix`, 55 `no-fix` with reasons), 9 runtime, 6 test. Every code is defined once. |
| Error list for the TypeScript baseline error classes | [kriv/spec/m0-errors.md](../../kriv/spec/m0-errors.md) | Every error class from the kept TypeScript baseline (`hy4-flash`, no thinking), in cost order, each mapped to a Kriv class or marked gone. M1 was frozen against an earlier M0 table; this table is re-based on the kept baseline. |
| 10 broken programs with repairs | [kriv/spec/repairs/](../../kriv/spec/repairs/README.md) | 10 fixtures, 10 codes, 12 edits across 10 patches; the chain repair (06) inserts `needs { time }` in one 3-edit patch and fixture 03 deletes a whole `needs` clause. |
| Stdlib signatures | [kriv/spec/stdlib.md](../../kriv/spec/stdlib.md) | 54 one-line signatures with rules (53 at M1; M5 added `fake.missing_file`; RNG algorithm, JSON pretty format, fake call logs pinned). |
| Checks | [kriv/spec/verify.mjs](../../kriv/spec/verify.mjs) | 18/18 pass: budget, keywords, catalog, stdlib, M0 coverage and table shape, fixture patches and message templates, example consistency, docs numbers, links and table shapes. |

After M4 and the while diagnostic (2026-12-22): the catalog is 88 codes: 73 compile (17 `fix`, 56 `no-fix` with reasons), 9 runtime, 6 test. M4 added `KRV-E337`..`KRV-E342`, fixtures 11-19 (19 in total, every fix class covered), the generated [no-fix list](../../kriv/spec/no-fix.md) printed by `kriv spec`, and `kriv/compiler/tests/m4.rs`; `KRV-E344` adds the `while` no-fix diagnostic and loop recovery. `node kriv/spec/verify.mjs` passes every check. See [m4-decisions.md](m4-decisions.md).

## Settled questions

### 1. Syntax family

**Brace-based, newline-terminated, no semicolons.** This keeps the layout close to what agents already write for TypeScript and other brace languages while removing whole error classes: the semicolon error has one safe fix (newline or delete), and single-quoted strings have a safe conversion fix.

- Words, not symbols, for logic: `and`, `or`, `not`. Conditions are Bool; there is no truthiness.
- One loop form: `for x in list` and `for i in a..b`. No `while`; bounded loops use `for _ in 0..n` with `break`.
- One way to return a value: `return expr`; every path of a result function must return (`KRV-E303`).
- `match` is the only way to inspect a union. It is exhaustive. As a statement its arms may be blocks; as a value every arm is an expression of one type.
- Functions are top-level only. No closures, no first-class functions, no user methods.
- `let` infers from the initializer; `let name: Type = expr` adds a checked annotation. `let` bindings are mutable and may shadow (`TS2588` and `TS2451` cannot occur).
- Formatter rules are fixed in the reference: 2-space indent, one statement per line, no wrapping by width, no column alignment, one blank line between top-level items, LF, final newline.

### 2. Core types

- `Int` is the only number: 64-bit signed, wrapping arithmetic, `/` truncates toward zero, `%` keeps the dividend sign, `/0` fails at runtime. No `Float` in v0. JSON numbers must be integers in Int range; `json.parse` returns `null` otherwise. No dev task needs a non-integer.
- `Bool`, `String` (immutable Unicode scalars; `.len`, `s[i]`, `.slice`, `.split`, `.trim`, `.contains`, `.starts_with`, `.ends_with`, `.index_of`), `Null`.
- `[T]` mutable list, `Map<V>` with String keys and insertion order. Map equality ignores insertion order; iteration (`.keys()`) uses insertion order.
- Structs and tagged unions are nominal and declared with `type`. Variants are always qualified by their union type (for example `Result.Ok { value: v }`), so variant names never clash.
- Nullable is `T | Null`, the only unnamed union. Null narrowing is flow-based on locals: `if x != null`, `else` after `x == null`, the right side of `and`/`or`, and after an `if x == null` block that always exits. Narrowing ends when `x` is reassigned.
- Built-in `Json` is a tagged union: `Null | Bool(Bool) | Int(Int) | Str(String) | Arr([Json]) | Obj(Map<Json>)`. `Json.Null` is JSON null; `null` has type `Null` and fits any `T | Null`.
- No user generics, no type aliases, no anonymous record types, no optional fields, no default arguments. Missing optional data is explicit `T | Null` and must be given as `null`; a present JSON null is `Json.Null`, not `null` (section 7).
- No regex type or literal in v0. The string methods above cover the scanning the dev tasks need; regex descriptions in task specs describe the accepted language, not a required API.

### 3. Memory model

- Int, Bool, Null and String are immutable values.
- List, Map, struct and union values are heap objects with reference counting. Assignment and argument passing copy the handle: mutations through one handle are visible through all handles. This matches the dev tasks that mutate `cache.entries`/`limiter.hits` in place and those that promise not to change their input.
- `let` may shadow. Reference cycles are allowed and are not freed by reference counting (leak, not an error).
- `==` and `!=` are structural on all types (maps compare key sets and values, ignoring order; unions compare variant and payload). A reference cycle makes `==` fail with `KRV-R009`.
- No manual allocation, no null pointers, no ownership annotations. Rust's runtime implements handles; generated C uses opaque pointer wrappers.

### 4. Error model

- Compile errors are data: `code`, `file`, `line`, `column`, `state` (`fix` or `no-fix`), `message` (one template per code), `found`, `needed`, and for `fix` one patch (ordered exact text edits, same field names in JSON). The compiler reports all independent errors in one run.
- `fix` only when the repair is exact and safe; two plausible repairs or any guess means `no-fix` with a stored reason. Missing capability (`KRV-E204`) is one patch that adds the capability along the whole call chain to each root. Roots are `main`, each test block and every function with no caller in the project; one patch may span files; fixture 06 shows it.
- Runtime failures are `KRV-Rxxx` and stop the test or run with code, message, line and 1-based call stack. The program raises one with `fail expr` (`KRV-R001`).
- Test failures are feedback, not compile errors: `KRV-T001` reports test name, line, expected, actual and first difference path; `expect_fail expr, "msg"` checks required failures (`KRV-T002`, `KRV-T003`). No test failure carries a patch in v0: a wrong value needs a semantic edit.
- 11 of 66 compile classes have fixes; 55 carry reasons. Fix classes: single-quoted strings, semicolons, unimported names, duplicate import paths, duplicate/unsorted/unused/missing capabilities, nullable conditions, `.length`, String+Int, and nothing else in v0. (M4 raises this to 17 of 72: add TypeScript member names, `.len()`, Int for String at a call, missing nullable field, TypeScript type names, and import path form; see [m4-decisions.md](m4-decisions.md).)

### 5. Modules

- One file is one module. Imports come first: `import { a, B } from "./util.kriv"`. One import per path; the formatter sorts names; relative paths ending in `.kriv`; imports are acyclic.
- Every top-level `type` and `fn` is exported. There is no `export` keyword, so `TS2459` cannot occur and there are no type-only imports.
- `main` is the build/run entry with no parameters and no result. Test blocks are the test roots.
- Stdlib namespaces (`console fs http json net random str time fake`), built-in type names, `min`, `max` and `main` are reserved.

### 6. Effects and fakes

- Capabilities are a closed ordered list: `console`, `fs`, `http`, `net`, `random`, `time`. A function lists exactly the capabilities its calls need (direct stdlib calls plus called functions). Missing, unused, out-of-order and duplicate entries each have their own code; the first three have fixes.
- `fn main()`, each `test "name" { ... }` block (its needs are computed from its calls and must all be fakeable), and every function with no caller in the project are roots. `net` is real-only in v0, so a test that needs `net` fails to compile with `KRV-E401`; that is the concrete case of the plan's "no fake provider" rule.
- Test mode links fake providers only: fake clock (starts at 0; `time.sleep` advances it, no real wait), SplitMix64 RNG seeded by `fake.seed` (starts at 0), fresh temp fs per test, fake HTTP route queues (no match fails with `KRV-R007` and prints method and URL), captured console. Each test starts isolated.
- `kriv test` runs every test twice and in reverse order; a difference is `KRV-T006`.

### 7. Stdlib and the world

- 54 one-line signatures in [kriv/spec/stdlib.md](../../kriv/spec/stdlib.md) (53 at M1; M5 added `fake.missing_file`): pure `min`, `max`, `json.parse`/`json.stringify`, `str.from_int`/`str.parse_int`; built-in methods on String (including `to_lower`/`to_upper`), List and Map; capability namespaces `console`, `fs`, `http`, `time`, `random`, `net`; test setup `fake` (`clock`, `seed`, `file`, `missing_file`, `http` queue, `output`, `requests`, `sleeps`, `random` script, `random_calls`).
- **No async in v0.** The plan excludes threads and async. World operations are plain calls gated by `needs`; tests fake the world instead of injecting promises. In the TypeScript baseline, side effects arrive as interface arguments (`Clock`, `Rng`, `Http`, `FileSystem`); the Kriv translation replaces each with its capability and built-in namespace, and tests configure the fake providers and read their call logs instead of passing objects:

| TypeScript baseline | Kriv v0 |
| --- | --- |
| `Clock { nowMs, sleep }` | `needs { time }`; `time.now_ms()`, `time.sleep(ms)`; `fake.clock(ms)`, sleep list from `fake.sleeps()` |
| `Rng { nextInt }` | `needs { random }`; `random.int(n)`; `fake.seed(n)` (SplitMix64) or scripted `fake.random(values)`, calls from `fake.random_calls()` |
| `Http { request }` | `needs { http }`; `http.request(req)`; `fake.http(method, url, status, body)` queue, sent requests from `fake.requests()` |
| `FileSystem { readText, writeText }` | `needs { fs }`; `fs.read_text`, `fs.write_text`, `fs.exists`, `fs.list`; fresh temp fs per test |
| `AttemptService` (retry-backoff) | HTTP retry with `needs { http, time }` using a queued fake route (first responses fail, later succeed), `fake.sleeps()` and `fake.requests()` |
| `Promise<T>` in signatures | plain `T`; failures use `fail` / runtime codes |

- **Interface-parameter tasks are translated deliberately.** v0 has no interfaces, first-class functions or closures, so a task that passes an object of functions is rewritten to the equivalent capability calls with scripted/observed fakes: `Rng` becomes `random.int` with `fake.random(values)` + `fake.random_calls()`, and `AttemptService` becomes an HTTP retry with queued `fake.http` routes + `fake.requests()` + `fake.sleeps()`. This is one explicit spec change for the Kriv bench translation, recorded as an exception in [docs/core-plan.md](core-plan.md) section 2; the skill and the assertions keep the same meaning (a TypeScript reference-identity check becomes a mutation check), and M3 must keep them.
- **Optional fields and JSON `null`.** JSON values are always `Json` variants; JSON null is `Json.Null`, not Kriv `null`. A TypeScript optional field `x?: T` becomes `x: T | Null`, with `null` for "absent" and a value for "present". This stays unambiguous when `T` is `Json`: `null` means absent, `Json.Null` means a present JSON null, and `Json` never holds Kriv `null`. If an optional field's present payload can itself be Kriv `null` (not `Json.Null`), add an explicit `has_<field>: Bool` next to it; no dev task needs that flag.
- **`seeded-shuffle` (pinned).** Function: `fn seeded_shuffle(items: [Int]) -> [Int] needs { random }`. `Rng.nextInt(n)` becomes `random.int(n)`; each test declares `needs { random }` and calls `fake.random(values)` before `seeded_shuffle`, checks the result, and checks `fake.random_calls()` for the `n` of each call in order. In the small-list test the script is empty (`fake.random([])`) and `fake.random_calls().len == 0`; any call would fail with KRV-R004. Kriv has no reference-identity operator: `==` on lists is structural, and two handles can share one list. So `assert.notEqual(result, items)` and `assert.notEqual(seededShuffle(single, scriptedRng([])), single)` become mutation checks: after `expect items == [5, 6, 7]`, set `result[0] = 99` and check `expect items == [5, 6, 7]` again; for the one-element case, push to the returned list (`out.push(8)`) and check `expect single == [9]`. Returning the input handle fails these checks; returning a copy passes. All other checks (result values, input unchanged, call order and count) stay the same.
- **`json-patch-apply` (pinned).** Types: `type PatchResult = Ok { value: Json } | Err(String)` and `type PatchOp = { op: String, path: String, from: String | Null, value: Json | Null }`. (M5 note: `from` is a reserved keyword, so the bench files name the field `from_path`; see [m5-decisions.md](m5-decisions.md).) Function: `fn apply_patch(doc: Json, ops: [PatchOp]) -> PatchResult`. An op built without `from` or `value` gets `from: null` / `value: null`; a present JSON null is `Json.Null`, so absent `value` is `value == null` and present `value: null` is a `Json.Null` payload. Tests use a small op helper or full struct literals; the invalid-op table becomes a list of `PatchOp` values with `from: null` / `value: null` where the TypeScript case omits a field, and `op: "test"` stays a string. JSON objects and expected results are built as `Json.Obj({ "key": ... })` and arrays as `Json.Arr([...])`, with map string keys. Wrong-typed `op`, `path` or `from` cases cannot be written in Kriv and do not occur in the dev tests. Deep copy (for `doc` and `copy`) is a recursive helper; `doc` and `ops` must compare equal before and after.
- **`validate-user` (pinned).** Types: `type UserInput = { name: Json, email: Json, age: Json }`. Function: `fn validate_user(user: UserInput) -> [String]`. Each field is inspected with `match`: `name` and `email` need `Json.Str`; `age` needs `Json.Int` in 0..150. Test values map as: string → `Json.Str(v)`, integer → `Json.Int(v)`, `null` → `Json.Null`, boolean → `Json.Bool(v)`; a helper builds `UserInput` for the spread cases. The TypeScript values `36.5`, `NaN`, `Infinity` and `undefined` have no Kriv `Json` form (v0 has no Float, NaN or Infinity): `undefined` maps to `Json.Null` (the null case is already tested), and the three non-integer number cases are replaced by `Json.Bool(true)` for age so the wrong-type branch stays tested. The loss is recorded in the task translation notes. "Integer" in the Kriv spec is "is `Json.Int`", because no non-integer number exists.
- **Dates and case.** v0 has no date type: UTC calendar math (for example days-from-civil) is pure Int arithmetic over `time.now_ms()` timestamps (tests set them with `fake.clock`). Case-insensitive parsing uses `String.to_lower()`/`to_upper()`.

### 8. TypeScript baseline error classes

M1 was frozen against an earlier M0 run from another model (20 classes; its report was removed from `bench/results/` on 2026-12-22 and stays in git history). The kept table is re-based on the TypeScript baseline at the fixed setting (`hy4-flash`, no thinking): it put 87.5% of fix rounds on `test:assertion` (7 of 8 rounds, in 4 tasks), and its one compile class is `TS2554` (argument count, 1 round), which Kriv reports as `KRV-E322` with no fix. M1 does not invent a patch for a wrong value; it answers with structured test feedback (expected, actual, first difference path), exhaustive matches, explicit types and deterministic stdlib behavior. Other parts of the M1 design remove three TypeScript classes by design (`TS2459` missing export, `TS2588` const reassignment, `TS2451` block redeclaration) and add safe fixes for habitual errors (`KRV-E308` `.length`, `KRV-E103` missing import name, `KRV-E318` String+Int, `KRV-E306` nullable condition). The table is [kriv/spec/m0-errors.md](../../kriv/spec/m0-errors.md).

## Pinned grammar and semantic details for M2

These details are part of the frozen v0 spec. They are kept here so the reference stays within its token budget.

- **Trailing commas:** optional in import lists, needs lists, parameter lists, argument lists, list and map literals, struct literal fields, variant payload lists, type declarations and match arms. Empty `import {}` and `needs {}` are syntax errors (KRV-E007): `needs` takes at least one capability. The formatter removes trailing commas except on match arms, where it writes one after every arm.
- **Ranges:** `a..b` exists only in a `for` header. `a` and `b` are full expressions and `..` takes the lowest precedence there, so `for i in 0..n - 1` means `0..(n - 1)`. A range is not a value: `let r = 0..n` or `(0..n)` is a syntax error (KRV-E007).
- **`null`, literals and mixed types:** `null` has type `Null`; `let x = null` is valid and has type `Null`, and `null` fits an expected `T | Null` (typing `x: T | Null = null`). Only `[]` and `{}` need an expected type (KRV-E328). With an expected element type, every element of a list or map literal must fit it: a value fits `U | Null` when its type is `U`, `Null` or `U | Null`. Without an expected type, a non-empty literal takes the type of its elements, which must all be the same. When elements have different types and do not all fit the expected type, report KRV-E336: `{kind}` is `list` or `map`; `{first}` and `{second}` are the first two distinct element types in source order. A literal whose elements all have one type but differ from the expected type is KRV-E301 (let), KRV-E302 (return) or KRV-E323 (argument).
- **Capability roots and cross-file patches:** roots are `main`, every `test` block and every function with no caller in the project. A caller is any call from a function body or a `test` block, in any module, so a library function called only from another module or from a test block is not a root. For KRV-E204, every call chain from the reported function upward to each root gets `{cap}` added to each function on it that lacks it; the one patch can hold edits in several files, ordered by file, then line. The error is reported once, at the deepest function missing `{cap}` (closest to the direct call).
- **Chained `+`:** in a chain of `+` operators, KRV-E318 reports only the outermost failing `+`; a nested failing `+` is reported on the next run after that patch is applied.
- **Order and keys:** operands, call arguments, and list, map, struct and variant literal items evaluate left to right. Map literal keys are string literals; duplicates are KRV-E329. JSON objects keep insertion order; duplicate keys in input keep the first position with the last value.
- **`not` precedence:** `not` binds tighter than comparisons, so `not a == b` parses as `(not a) == b`; write `not (a == b)`.
- **Patterns:** binding names in one pattern must be distinct (KRV-E335). Any value can be matched with `_` or a binding; literal patterns need Int, String, Bool, Null or a nullable type; variant patterns need that union type. A field pattern is a literal, binding, `_` or nested variant pattern; tuple arity, variant fields and payload form must match (KRV-E315).
- **Match:** zero arms is a syntax error (KRV-E007). Non-exhaustive is KRV-E313; arms after a catch-all are allowed (no error in v0). In value position every arm is an expression and all share one type; in statement position arms may be blocks and expression values are dropped.
- **Struct and variant literals:** struct literals always write `field: value` (no shorthand); pattern shorthand `{ field }` is allowed. `Type {}` is not valid: a no-payload variant is the bare `Type.Variant`, and struct types need at least one field.
- **Test blocks:** the body is a no-result block. `expect` and `expect_fail` are statements allowed only directly inside `test` blocks (elsewhere KRV-E007). Bare `return` exits the test early as a pass; `fail` outside `expect_fail` is an unexpected runtime failure (KRV-T004). `fake.*` is allowed only in test blocks (KRV-E402). Test names must be unique in a module (KRV-E404).
- **`let` and assignment:** `let` always has `= expr`; uninitialized declarations are a syntax error (KRV-E007). An assignment target is a local name with any chain of `.field` and `[i]` steps; the root name resolves to the nearest binding.
- **`for` loop variable:** a fresh binding each iteration; assigning to it changes only that iteration, and the next iteration gets the next value. `break` and `continue` apply to the nearest enclosing `for`.
- **`main`:** `kriv check`, `fmt`, `fix` and `test` do not require `main`. `kriv build` and `kriv run` require a `fn main()` (driver error `no main function` when absent); a `main` with parameters or a result is KRV-E331. `main` cannot name any other declaration (KRV-E107).
- **Names:** types and functions share one top-level namespace per module (KRV-E102); imported names share the module scope (KRV-E108); locals and parameters may shadow anything outer. An unknown member on a type or stdlib namespace is KRV-E307 with that type or namespace as `{type}`; `.length(args)` with arguments is KRV-E307, not KRV-E308.
- **Imports:** the path is relative to the importing file, starts with `./` or `../`, ends in `.kriv` and exists; other forms are KRV-E104.
- **Fake set:** every capability except `net` is fakeable (`console`, `fs`, `http`, `random`, `time`); a test root whose needs include `net` is KRV-E401. `fake.http` queues responses per `(method, url)` and the last repeats; `fake.requests()`, `fake.sleeps()`, `fake.random(values)` and `fake.random_calls()` observe and script the fake world.
- **Test timeout:** KRV-T005 reports the limit in ms; the runner default is set in M3 and does not change the language.

## Out of v0 (cut on purpose)

Float and decimals; regex literals; closures and first-class functions; user methods; user generics and type aliases; optional struct fields and default arguments; `while`, `const`, `try`/`catch`; date/time types; threads and async; package registry; servers; visibility modifiers; type-only imports. Each would need to remove an error class to return.

## Notes for M2

- `kriv/spec/stdlib.md` and the code tables in `kriv/spec/errors.md` are hand-kept tables for M1. M2 generates both one-line lists from the compiler's tables, and `kriv spec` prints `kriv/spec/reference.md` followed by those lists. `node kriv/spec/verify.mjs` is the regression gate.
- The CI token gate uses `ceil(chars / 3.4)` because the repo has no tokenizer dependency; it is about 4% above the measured `cl100k_base` count on the frozen reference. If the reference changes, re-measure with a real tokenizer and update the numbers in this file, `docs/plan-visual.md`, `docs/core-plan.md` and `kriv/spec/verify.mjs`.
- `kriv/spec/repairs/` becomes the first 10 compiler fix tests: compile `broken/`, compare error data with `error.json`, apply the patch, confirm the error is gone and no new error appears. Fixture 03 covers deleting a whole `needs` clause (with the leading space); fixture 06 covers one chain patch inserting `needs { time }` on three functions that have no clause. Until the compiler exists, `node kriv/spec/verify.mjs` checks each fixture's patch textually and its `message` against the catalog template.
- The dev and held-out bench tasks were TypeScript at M1. M5 added the dev-set and held-out Kriv task files using the mapping in section 7 ([m5-decisions.md](m5-decisions.md)); the held-out tests were revised, earlier held-out runs were replaced, and the final revised set was run once per language. M5 also added `fake.missing_file` to the test setup (stdlib signatures 53 → 54). The TypeScript baseline stays as the comparison.
