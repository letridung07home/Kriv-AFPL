# Kriv reference (benchmark baseline)

The solution file is `src/solution.kriv`. Tests are in `tests/solution.test.kriv` and import your types and functions from `../src/solution.kriv` as `import { name } from "../src/solution.kriv"`. Every top-level `type` and `fn` is exported. Do not define `fn main()`; the tests are the roots.

`./check.sh` runs `kriv check` on the tests entry, then `kriv test`. A compile error gives a code, a `state` (`fix` or `no-fix`), and, when `state` is `fix`, the exact text patch that removes the error. A test failure gives the test name, line, expected value, actual value, and the first difference path. Tests run twice and in reverse order, so they must be deterministic.

# Kriv v0 reference

Kriv compiles to C, then to a native binary. Code is pure unless it lists `needs`. Stdlib: `spec/stdlib.md`.

## Lexical

UTF-8, LF. Comment: `#` to end of line. Names: `[A-Za-z_][A-Za-z0-9_]*` except `_` (wildcard); keywords are reserved. Int literals are decimal digits. Strings use double quotes and escapes `\" \\ \n \t \r`; single quotes are not strings (KRV-E002). No semicolons (KRV-E006); one statement per line.

Keywords: `fn` `type` `import` `from` `test` `needs` `let` `if` `else` `for` `in` `break` `continue` `return` `fail` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`

## Types

`Int` (64-bit signed, wrapping; `/` truncates toward zero, `%` keeps the dividend sign; `/0` and `%0` fail), `Bool`, `String` (immutable Unicode scalars; compared by scalar order), `Null` (`null`), `[T]` (mutable list), `Map<V>` (String keys, insertion order), structs, tagged unions, and `T | Null` (nullable; the only union syntax).

Built in: `Json = Null | Bool(Bool) | Int(Int) | Str(String) | Arr([Json]) | Obj(Map<Json>)`. Stdlib types: `HttpRequest`, `HttpResponse`, opaque `Tcp` (`spec/stdlib.md`). `Json.Null` is JSON null; `null` has type `Null`.

Top-level `type` and `fn` are exported and may refer to each other in any order. Struct `type Point = { x: Int, y: Int }`: value `Point { x: 1, y: 2 }`. Union `type Side = White | Black` or `type Result = Ok { value: Json } | Err(String)`: variants are qualified, `Side.White`, `Result.Ok { value: v }`, `Result.Err("bad")`.

## Memory

Int, Bool, Null and String are immutable. List, Map, struct and union values are heap objects with reference counting; assignment and argument passing copy the handle; mutations are shared. `let` may shadow. Cycles are allowed and not freed. `==` and `!=` compare structurally (maps: same keys, any order; unions: same variant and payloads); on a cycle `==` fails (KRV-R009). `< <= > >=` take Int or String only; `==` needs matching types (or `T | Null` against `Null`).

## Expressions

Precedence, low to high: `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` `not`; postfix `.name`, `(args)`, `[i]`; primary. `+` adds Ints or joins Strings, never mixed. `and` and `or` short-circuit. Conditions must be Bool: no truthiness.

Literals: `42`, `"hi"`, `true`, `false`, `null`, `[1, 2]`, `{ "a": 1 }` (Map, string-literal keys), struct and variant forms above. Elements, arguments and map values take their type from context; `[]` and `{}` need an expected type; a literal has one element type (KRV-E336).

`let name = expr` infers the type; `let name: Type = expr` checks it. Assignment: `lvalue = expr` (a name with `.field` or `[i]` steps).

`match expr { pat => expr, ... }` is an expression; as a statement, arms may be blocks. In value position every arm is an expression of one type. Patterns: `_`, a binding `x`, a literal, or `Type.Variant`, `Type.Variant(p, ...)`, `Type.Variant { f, g: pat }` (shorthand `f` binds `f`). A union match must cover every variant; a literal match needs `_` or a binding. In `if`, `for` and `match` headers, `{` starts the block; parenthesize a struct literal there.

## Statements

- `for x in list { }` and `for i in a..b { }`: the only loop form. A range is half-open and ascending; both ends evaluate once. List length is read once. `break` and `continue` apply to the nearest loop; `_` drops the loop variable.
- `if cond { } else if cond { } else { }`.
- `return expr` returns a value; `return` alone exits a function with no result. A function with a result type must return on every path (KRV-E303).
- `fail expr` raises a runtime error (KRV-R001) with a String message.
- Any expression is also a statement; its value is dropped.

Null narrowing: a local `x: T | Null` is `T` on the right of `x != null and ...` and `x == null or ...`, in the `if` block for `x != null`, in the `else` block for `x == null`, and after `if x == null { ... }` whose block always exits (`return`, `fail`, `break`, `continue`). Narrowing ends when `x` is reassigned.

## Functions and needs

`fn name(p: T, ...) -> R needs { caps } { body }`

Omit `-> R` for no result; omit `needs` when pure. Functions are top-level only. `fn main()` is the build/run entry; no parameters, no result.

Capabilities are a closed ordered list: `console`, `fs`, `http`, `net`, `random`, `time`. A function lists exactly the capabilities used by its calls and called functions. Missing: KRV-E204; one patch adds it to every function on the call chain to each root, across files. Unused: KRV-E205, removed. Out of order: KRV-E203, sorted. Duplicate: KRV-E202, deleted. Roots: `main`, `test` blocks (needs fakeable), and functions with no caller.

## Modules

One file is one module. Imports come first: `import { a, B } from "./util.kriv"`. The path is relative, ends in `.kriv`, imported once; the formatter sorts names. Imports must be acyclic. Built-in type names, `min`, `max` and stdlib namespaces `console fs http json net random str time fake` are reserved; `main` is the entry name.

## Tests

A test is a root: `test "name" { ... }` holds setup, `expect expr` (Bool; for `actual == expected` a failure reports test name, line, expected, actual and first difference path (KRV-T001, no fix)) and `expect_fail expr, "message"` (passes only on that exact message). Setup (`spec/stdlib.md`, test blocks only): `fake.clock(ms)` (`time.sleep` advances it), `fake.seed(n)`, `fake.file`, `fake.http` routes, `fake.output`, `fake.requests`, `fake.sleeps`, `fake.random` script. Isolation: clock 0, seed 0, empty temp fs, no routes, empty console and call logs. `net` has no fake: a test needing `net` fails to compile (KRV-E401). `kriv test` runs every test in the entry file and its imports, twice and in reverse order; results must match.

## Errors as data

Every compile error has `code`, `file`, `line`, `column`, `state` (`fix` or `no-fix`), `message` (one template per code), `found`, `needed`, and for `fix` one patch: a list of exact edits (same JSON field names). All independent errors appear in one run. Every `no-fix` error has a reason; a guess is `no-fix`. Runtime: `KRV-Rxxx`; tests: `KRV-Txxx`. Catalog: `spec/errors.md`.

## Formatter

`kriv fmt` uses one layout: 2-space indent; one statement per line; `{` ends the line; `} else {`; match arms one per line, trailing comma; single spaces around binary operators and after `,` `:`; parameter, argument, list, map, struct and needs lists never wrap; type declarations stay on one line; no column alignment; one blank line between top-level items, none inside blocks; LF, final newline; statement order kept. Formatting twice gives the same text.

# Kriv v0 stdlib

One line per signature. `kriv spec` prints this list after the reference. In M2 the list is generated from the compiler's tables; until then this file is the table. Each capability namespace needs the capability named in its heading. Methods on values need the capabilities noted below (`Tcp` methods need `net`).

## Pure functions

- `min(a: Int, b: Int) -> Int` — the smaller argument.
- `max(a: Int, b: Int) -> Int` — the larger argument.
- `json.parse(text: String) -> Json | Null` — strict RFC 8259 JSON. Returns `null` when the text is not valid JSON or contains a number that is not an integer in Int range. Text `null` returns `Json.Null`. Duplicate object keys: the last value wins and the key keeps its first position.
- `json.stringify(v: Json, indent: Int) -> String` — valid JSON text, no trailing newline. `indent == 0`: compact, no spaces (`{"a":1}`). `indent > 0`: newlines and exactly `indent` spaces per level; each object member is on its own line as `"key": value`, separated by `,` at the end of the line; the closing `}` is indented like the line that holds the opening `{`; arrays put one element per line the same way; `{}` and `[]` stay on one line. Map keys keep insertion order. Strings escape `\" \\ \b \f \n \r \t` and other scalars below U+0020 as `\u00xx` (lowercase hex). `indent < 0` fails with KRV-R004.
- `str.from_int(n: Int) -> String` — base 10, leading `-` when negative, no leading zeros.
- `str.parse_int(s: String) -> Int | Null` — optional leading `-`, then one or more digits; no spaces, `+` or `_`. Returns `null` if malformed or outside Int range.

## String

- `String.len -> Int` — number of Unicode scalars (property, no parentheses).
- `s[i]` — read only; the scalar at index `i` as a one-scalar String. Out of range: KRV-R003.
- `String.contains(sub: String) -> Bool` — true when `sub` occurs in `s`.
- `String.starts_with(prefix: String) -> Bool` — true when `s` starts with `prefix`.
- `String.ends_with(suffix: String) -> Bool` — true when `s` ends with `suffix`.
- `String.index_of(sub: String) -> Int` — scalar index of the first occurrence, or -1. An empty `sub` returns 0.
- `String.slice(start: Int, end: Int) -> String` — scalars `start` to `end` (end exclusive). Requires `0 <= start <= end <= len`, else KRV-R003.
- `String.split(sep: String) -> [String]` — split at each occurrence of non-empty `sep`; `""` yields `[""]`; empty fields are kept. `sep == ""` fails with KRV-R004.
- `String.trim() -> String` — removes leading and trailing Unicode White_Space scalars.
- `String.to_lower() -> String` — maps each scalar with the simple Unicode lowercase mapping (ASCII `A`-`Z` become `a`-`z`).
- `String.to_upper() -> String` — maps each scalar with the simple Unicode uppercase mapping (ASCII `a`-`z` become `A`-`Z`).

## List `[T]`

- `List.len -> Int` — number of elements (property, no parentheses).
- `xs[i]` — read or write; `0 <= i < len`, else KRV-R003.
- `List.push(v: T)` — appends `v`.
- `List.pop() -> T` — removes and returns the last element. Empty list: KRV-R003.
- `List.insert(i: Int, v: T)` — inserts `v` before index `i`; `0 <= i <= len`, else KRV-R003.
- `List.remove(i: Int) -> T` — removes and returns element `i`; `0 <= i < len`, else KRV-R003.
- `List.sort()` — in place, stable, ascending (Int numeric, String by scalar order). Only `[Int]` and `[String]`; other element types: KRV-E332.
- `List.join(sep: String) -> String` — joins elements with `sep` (empty list: `""`). Only `[String]`; other element types: KRV-E332.

## Map `Map<V>`

- `Map.len -> Int` — number of keys (property, no parentheses).
- `Map.get(k: String) -> V | Null` — value for `k`, or `null` when absent. If `V` is itself nullable, a stored `null` and a missing key both return `null`.
- `Map.set(k: String, v: V)` — inserts or replaces; a replaced key keeps its insertion position.
- `Map.has(k: String) -> Bool` — true when `k` is present.
- `Map.remove(k: String) -> Bool` — removes `k`; true when it was present.
- `Map.keys() -> [String]` — new list of keys in insertion order.

## Capability `console`

- `console.print(text: String)` — needs `console`. Writes `text` then `\n`. In tests: appends `text` to the captured console.

## Capability `fs`

Paths are relative with `/` and have no `..` segment and no leading `/`; otherwise KRV-R005. Files live under the program working folder; in tests, under a fresh temp folder per test.

- `fs.read_text(path: String) -> String | Null` — needs `fs`. Full file text, or `null` when the file does not exist. Other I/O failures: KRV-R005.
- `fs.write_text(path: String, text: String)` — needs `fs`. Creates or replaces the file; its folder must exist, else KRV-R005.
- `fs.exists(path: String) -> Bool` — needs `fs`.
- `fs.list(dir: String) -> [String]` — needs `fs`. File names only, sorted by scalar order. Missing folder: KRV-R005.

## Capability `http`

Types: `HttpRequest { method: String, url: String, headers: Map<String>, body: String | Null }` and `HttpResponse { status: Int, body: String }`.

- `http.request(req: HttpRequest) -> HttpResponse` — needs `http`. Run mode: one HTTP request, no redirects followed; a transport failure is KRV-R006. Test mode: every call is recorded for `fake.requests()`; routes match when method and URL are exactly equal (headers and body are not matched) and return `HttpResponse { status, body }`; each call takes the next queued response for its `(method, url)`, and the last one repeats (so one queued response behaves like a fixed route). No route fails with KRV-R007 `no fake route: {method} {url}`.

## Capability `time`

- `time.now_ms() -> Int` — needs `time`. UTC epoch milliseconds. In tests: the fake clock (starts at 0).
- `time.sleep(ms: Int)` — needs `time`. `ms < 0`: KRV-R004. Run mode sleeps; test mode adds `ms` to the fake clock with no real wait. Time changes only through `sleep` or `fake.clock`.

## Capability `random`

- `random.int(n: Int) -> Int` — needs `random`. `n <= 0`: KRV-R004. Uniform integer in `[0, n)`. Test mode uses SplitMix64 with seed set by `fake.seed` (default 0): `state += 0x9E3779B97F4A7C15`; `z = state`; `z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9`; `z = (z ^ (z >> 27)) * 0x94D049BB133111EB`; `z = z ^ (z >> 31)` (unsigned 64-bit wrapping). Draw `z` repeatedly until `z < floor(2^64 / n) * n`, then return `z mod n`. Run mode seeds from OS entropy.

## Capability `net`

- `net.connect(host: String, port: Int) -> Tcp` — needs `net`. `port` outside 0..65535: KRV-R004. Failure: KRV-R008. No fake in v0: any test block whose needs include `net` fails to compile with KRV-E401.
- `Tcp.send(text: String)` — needs `net`. Writes the UTF-8 bytes of `text`; failure KRV-R008.
- `Tcp.recv_line() -> String | Null` — needs `net`. Reads through the next `\n` and returns the line without that `\n`; a final line without `\n` is returned at end of stream; at end of stream with no data returns `null`. Failure KRV-R008.
- `Tcp.close()` — needs `net`. Closes the connection.

## Test setup `fake` (allowed only inside `test` blocks)

- `fake.clock(ms: Int)` — sets the fake clock to `ms`.
- `fake.seed(seed: Int)` — sets the SplitMix64 state to the 64 bits of `seed`.
- `fake.file(path: String, text: String)` — writes a file into the test's temp fs.
- `fake.missing_file(path: String)` — adds a listed file name with no contents to the test's temp fs: `fs.list` includes it, `fs.read_text` returns `null`, and `fs.exists` is `false`; a later write makes it a normal file.
- `fake.http(method: String, url: String, status: Int, body: String)` — appends a response to the fake route queue for `(method, url)`; calls consume the queue in order and the last response repeats.
- `fake.output() -> [String]` — lines captured from `console.print` since the test started.
- `fake.requests() -> [HttpRequest]` — new list of the requests passed to `http.request` so far in this test, in call order, with copies of method, url, headers and body.
- `fake.sleeps() -> [Int]` — durations in ms passed to `time.sleep` so far in this test, in call order.
- `fake.random(values: [Int])` — sets a script for `random.int` in this test: each call takes the next value, which must satisfy `0 <= value < n` (else KRV-R004). When the script runs out, `random.int` fails with KRV-R004. Without a script, `random.int` uses SplitMix64 seeded by `fake.seed`.
- `fake.random_calls() -> [Int]` — the `n` argument of every `random.int(n)` call so far in this test, in call order.
