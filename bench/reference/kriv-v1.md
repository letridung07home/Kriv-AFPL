# Kriv reference (benchmark v1)

The solution file is `src/solution.kriv`. Tests are in `tests/solution.test.kriv` and import your types and functions from `../src/solution.kriv` as `import { name } from "../src/solution.kriv"`. Every top-level `type` and `fn` is exported. Do not define `fn main()`; the tests are the roots.

`./check.sh` runs `kriv-v1 check` on the tests entry, then `kriv-v1 test`. A compile error gives a code, a `state` (`fix` or `no-fix`), and, when `state` is `fix`, the exact text patch that removes the error. A test failure gives the test name, line, expected value, actual value, and the first difference path. Tests run twice and in reverse order, so they must be deterministic.

# Kriv v1 reference

Kriv compiles to C and a native binary. Pure unless `needs`. Stdlib: `spec/stdlib.md`.

## Lexical

UTF-8, LF; comments `#` to line end. Names `[A-Za-z_][A-Za-z0-9_]*` (`_` wildcard). Keywords are reserved except `from`: field, parameter or local name (not top-level). Int literals decimal digits; Float literals: digits, optional `.` fraction, optional `e`/`E` exponent, at least one (`1.5`, `1e3`; no `1.`/`.5`); non-finite KRV-E362. Strings: double quotes, escapes `\" \\ \n \t \r`; single quotes not strings (KRV-E002). No semicolons (KRV-E006); one statement per line.

Keywords: `fn` `type` `interface` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in` `break` `continue` `return` `fail` `try` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`

## Types

`Int` (64-bit signed, wrapping; `/` truncates to zero, `%` keeps dividend sign; `/0`/`%0` fail), `Float` (finite IEEE binary64; no NaN/Infinity; `/0` KRV-R002; overflow KRV-R010), `Bool`, `String` (immutable Unicode scalars, scalar order), `Null` (`null`), `[T]` mutable list, `Map<V>` (String keys, insertion order), structs, tagged unions, `T | Null` (nullable; only union), function types `fn(T, ...) -> R` (omit `-> R` for no result; optional `needs { caps }`, pure if omitted; a value fits an expected function type when its needs are a subset; `(fn(T) -> R) | Null` and `fn(T) | Null` are nullable). Generic types (`type Box<T> = { value: T }`), `interface I<T> { f: T }`, and type arguments `Box<Int>` are nominal; bare `T` is a type parameter. Alias `type A = T` is transparent (printed expanded; cycles KRV-E357); a `type` RHS of form `T | Null` is an alias, any other `|` a union. Interface `I` is a field set usable only as a generic function type-parameter bound `T: I` (as a type KRV-E356); a struct fits `I` when all `I` fields fit. Duplicate/reserved type parameters: KRV-E108/KRV-E107; wrong arity: KRV-E112.

Built in: `Json = Null | Bool(Bool) | Int(Int) | Float(Float) | Str(String) | Arr([Json]) | Obj(Map<Json>)`, `Result<T, E> = Ok(T) | Err(E)`. Stdlib types: `HttpRequest`, `HttpResponse`, opaque `Tcp`. `Json.Null` is JSON null; `null` has type `Null`.

Exported top-level `type`/`interface`/`fn` may refer to each other in any order. Struct `type P = { x: Int, y: Int }`: `P { x: 1, y: 2 }`. Union `type Side = White | Black` or `type Res = Ok { value: Json } | Err(String)`: qualified variants `Side.White`, `Res.Ok { value: v }`, `Res.Err("bad")`. Generic literals take type arguments (`Box<Int> { value: 1 }`, `Maybe<Int>.Some(x)`); patterns omit them (`Maybe.Some(x)`), by the scrutinee. Aliases expand in types, literals, patterns. Generic types and functions memoize; max 64 per declaration (KRV-E360).

## Memory

Int/Float/Bool/Null/String are immutable. List/Map/struct/union and closures are ref-counted heap values; assignment/argument passing copy the handle; mutations are shared; closures capture by reference; each `let` execution and `for` iteration is a fresh binding; cycles allowed and not freed. Generic code monomorphizes; aliases/bounds have no runtime form. `==` and `!=` compare structurally (maps: same keys, any order; unions: same variant and payloads; never function-containing types, KRV-E354); on a cycle `==` fails (KRV-R009). `< <= > >=` take two Ints, two Floats, or two Strings; `==` needs matching types (or `T | Null` against `Null`); Float `==` is numeric and renders via `str.from_float`.

## Expressions

Precedence low→high: `?:` (right); `??` (right); `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` `not` `try`; postfix `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, `?.[i]`; primary. `+ - * /` take matching Ints or Floats (`+` joins Strings too); `%` is Int only; unary `-` takes Int or Float; no implicit conversion (`math.to_float`, `math.to_int`). `and`/`or` short-circuit. Conditions are Bool; no truthiness. `try expr`: `expr` is `Result<T, E>` and runs once; `Ok(v)` yields `v`; `Err(e)` returns `Err(e)` from the nearest function or lambda, whose result is `Result<U, F>` with `E` fitting `F`.

`a?.f`, `a?.[i]`, `a?.m(args)`: nullable `a` evaluated once; if `null`, skip index/args and rest of chain, yield `null`; else `U | Null`. `a ?? b`: `a` (`T | Null`/`Null`) once; if not `null` return `a`, else evaluate `b` (`T`/`T | Null`/`Null`, same `T`); type `T` if `b` is `T`, else `T | Null` for nullable `a`, else `b`'s type. `cond ? x : y`: Bool `cond`; one branch runs; one type (same, `T | Null` for a `Null`/`T | Null` branch, or expected); no conversion.

Literals: `42`, `1.5`, `"hi"`, `true`, `false`, `null`, `[1, 2]`, `{ "a": 1 }` (Map, string-literal keys), struct/variant forms above. Elements/arguments/map values use context type; `[]`/`{}` need an expected type; one element type per literal (KRV-E336).

`let name = expr` infers; `let name: Type = expr` checks. Assignment `lvalue = expr` (name with `.field`/`[i]` steps).

`match expr { pat => expr, ... }`: expression; as a statement, arms: expressions, blocks, or one `return`/`fail`/`if` statement (a block arm, optional comma). Value arms: one expression type. Patterns: `_`, binding `x`, literal, `Type.Variant`, `Type.Variant(p, ...)`, `Type.Variant { f, g: pat }` (`f` binds `f`). Union match covers every variant; literal match needs `_` or a binding. In `if`/`for`/`while`/`match` headers, `{` starts the block; parenthesize struct literals.

`fn(p: T, ...) -> R { body }` is an anonymous function value (omit `-> R` for no result; typed parameters; block body; no `needs` clause, needs inferred); `return` exits it, `break`/`continue` cannot cross it. A named function as a value has its `fn(T, ...) -> R` type and declared `needs`. Calling a function value needs its type's capabilities.

## Statements

- `for x in list { }`, `for i in a..b { }`: half-open ascending range; both ends evaluate once; list length read once; `break`/`continue` to nearest loop; `_` drops the variable.
- `while cond { }`: Bool `cond` before each iteration; return paths, `needs` as `for`.
- `if cond { } else if cond { } else { }`.
- `return expr` returns a value; bare `return` exits a no-result function; result functions return on every path (KRV-E303).
- `fail expr`: runtime error (KRV-R001), String message.
- Any expression is a statement; value dropped.

Null narrowing: local `x: T | Null` is `T` right of `x != null and ...` and `x == null or ...`, in `if`/`else` blocks for `x != null`/`x == null`, and after `if x == null { ... }` that always exits (`return`/`fail`/`break`/`continue`); ends on `x` reassignment.

## Functions and needs

`fn name(p: T, ...) -> R needs { caps } { body }`

Omit `-> R` for no result, `needs` when pure; named functions are top-level. `fn main()` is the build/run entry: no type parameters, parameters, or result. Generic functions `fn name<T: I, U>(p: T, ...) -> R` allow one interface bound per type parameter. Infer type arguments from arguments, or an expected function type for a value; unresolved KRV-E359, bound failure KRV-E358. Calls and values monomorphize; no explicit type arguments. Unbounded `T` is opaque: `==`/`!=` on types with a type parameter is KRV-E355, except `null` checks; operators, members, indexing, iteration, and calls on bare `T` keep existing errors. A bounded `T` reads bound fields (`x.f`), not assigns (KRV-E326).

Capabilities (closed order): `console`, `fs`, `http`, `net`, `random`, `time`. Lists exactly those used by calls/callees. Missing: KRV-E204, one patch adds it up the call chain to each root, across files. Unused: KRV-E205, removed. Out of order: KRV-E203, sorted. Duplicate: KRV-E202, deleted. Roots: `main`, `test` blocks (needs fakeable), functions with no caller.

## Modules

One file, one module. Imports first: `import { a, B } from "./util.kriv"`; path relative, `.kriv`, imported once; formatter sorts names; acyclic. Reserved: built-in type names, `min`, `max`, stdlib namespaces `console fs http json math net random str time fake`; `main` is the entry name.

## Tests

A test is a root: `test "name" { ... }` holds setup, `expect expr` (Bool; `actual == expected` failures report test name, line, expected, actual, first difference path (KRV-T001, no fix)), `expect_fail expr, "message"` (exact message). Setup (test blocks only): `fake.clock(ms)` (`time.sleep` advances it), `fake.seed(n)`, `fake.file`, `fake.http` routes, `fake.output`, `fake.requests`, `fake.sleeps`, `fake.random` script. Isolation: clock 0, seed 0, empty temp fs, no routes, empty console/call logs. `net` has no fake; a test needing `net` fails to compile (KRV-E401). `kriv test` runs the entry file's tests and imports, twice, in reverse order; results must match.

## Errors as data

Compile errors: `code`, `file`, `line`, `column`, `state` (`fix`/`no-fix`), `message` (one template per code), `found`, `needed`, plus one patch of exact edits for `fix` (same JSON field names). All independent errors appear in one run. Every `no-fix` has a reason; a guess is `no-fix`. Runtime `KRV-Rxxx`, tests `KRV-Txxx`; catalog `spec/errors.md`.

## Formatter

`kriv fmt`: 2-space indent; one statement per line; `{` ends line; `} else {`; `while cond {`; match arms one per line, trailing comma; bare statement arms become blocks; single spaces around binary operators, `??`, `?`/`:` in `?:`, after `try` and `,`/`:`; none in `?.`, `?.[i]`; parenthesize a `try` operand that is binary/`??`/`?:` and a `try` base under postfix access/call; parameter/argument/list/map/struct/needs lists never wrap; type declarations one line; no column alignment; one blank line between top-level items, none in blocks; LF, final newline; statement order kept. Anonymous function bodies format as blocks; function types print canonically, with parentheses around a nullable function with a result. Generic parameter/argument lists, interfaces, and aliases stay on one line; patterns omit type arguments. Float literals/patterns print canonically as `str.from_float`. Formatting twice is identical.

# Kriv v1 stdlib

One line per signature. `kriv spec` prints this list after the reference. In M2 the list is generated from the compiler's tables; until then this file is the table. Each capability namespace needs the capability named in its heading. Methods on values need the capabilities noted below (`Tcp` methods need `net`).

## Pure functions

- `min(a: Int, b: Int) -> Int` — the smaller argument.
- `max(a: Int, b: Int) -> Int` — the larger argument.
- `json.parse(text: String) -> Json | Null` — strict RFC 8259 JSON. Returns `null` when the text is not valid JSON, an integer token is outside Int range, or a number token is not finite. Integer tokens in Int range are `Json.Int`; tokens with a fraction or exponent are `Json.Float`. Text `null` returns `Json.Null`. Duplicate object keys: the last value wins and the key keeps its first position.
- `json.stringify(v: Json, indent: Int) -> String` — valid JSON text, no trailing newline. `Json.Float(x)` writes `str.from_float(x)`. `indent == 0`: compact, no spaces (`{"a":1}`). `indent > 0`: newlines and exactly `indent` spaces per level; each object member is on its own line as `"key": value`, separated by `,` at the end of the line; the closing `}` is indented like the line that holds the opening `{`; arrays put one element per line the same way; `{}` and `[]` stay on one line. Map keys keep insertion order. Strings escape `\" \\ \b \f \n \r \t` and other scalars below U+0020 as `\u00xx` (lowercase hex). `indent < 0` fails with KRV-R004.
- `str.from_int(n: Int) -> String` — base 10, leading `-` when negative, no leading zeros.
- `str.parse_int(s: String) -> Int | Null` — optional leading `-`, then one or more digits; no spaces, `+` or `_`. Returns `null` if malformed or outside Int range.
- `str.from_float(x: Float) -> String` — canonical finite decimal text: shortest round-trip digits; plain decimal for `0` and `1e-4 <= |x| < 1e15`, else lowercase `e` with explicit sign; always includes `.` or `e`; `-0.0` prints `-0.0`.
- `str.parse_float(s: String) -> Float | Null` — optional leading `-`, digits, optional `.` and digits, optional exponent (`e`/`E`, optional sign, digits); no spaces, leading `+`, `_`, `NaN`, or `Infinity`; `null` if malformed or not finite.
- `str.from_code_point(code: Int) -> String` — one-scalar String for Unicode scalar value `code` (`0` to `0x10FFFF`, excluding `0xD800` to `0xDFFF`); invalid: KRV-R004.

## Math

- `math.abs(x: Float) -> Float` — absolute value.
- `math.floor(x: Float) -> Float` — largest integral Float `<= x`.
- `math.ceil(x: Float) -> Float` — smallest integral Float `>= x`.
- `math.round(x: Float) -> Float` — nearest integral Float; ties away from zero.
- `math.sqrt(x: Float) -> Float` — square root; `x < 0`: KRV-R004.
- `math.pow(x: Float, y: Float) -> Float` — `x` raised to `y`; domain error: KRV-R004; overflow: KRV-R010.
- `math.min(a: Float, b: Float) -> Float` — smaller argument; equal values return `a`.
- `math.max(a: Float, b: Float) -> Float` — larger argument; equal values return `a`.
- `math.to_float(n: Int) -> Float` — nearest binary64 value (ties to even).
- `math.to_int(x: Float) -> Int` — truncate toward zero; out of Int range: KRV-R010.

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
- `String.is_digit() -> Bool` — true when `s` is one ASCII digit `0`-`9`.
- `String.is_alpha() -> Bool` — true when `s` is one ASCII letter `A`-`Z` or `a`-`z`.
- `String.is_alphanumeric() -> Bool` — true when `s` is one ASCII letter or digit.
- `String.is_space() -> Bool` — true when `s` is one ASCII whitespace scalar (U+0009 to U+000D, U+0020).
- `String.is_upper() -> Bool` — true when `s` is one ASCII uppercase letter `A`-`Z`.
- `String.is_lower() -> Bool` — true when `s` is one ASCII lowercase letter `a`-`z`.
- `String.code_point(i: Int) -> Int` — Unicode scalar value at scalar index `i`; out of range: KRV-R003.

## List `[T]`

- `List.len -> Int` — number of elements (property, no parentheses).
- `xs[i]` — read or write; `0 <= i < len`, else KRV-R003.
- `List.push(v: T)` — appends `v`.
- `List.pop() -> T` — removes and returns the last element. Empty list: KRV-R003.
- `List.insert(i: Int, v: T)` — inserts `v` before index `i`; `0 <= i <= len`, else KRV-R003.
- `List.remove(i: Int) -> T` — removes and returns element `i`; `0 <= i < len`, else KRV-R003.
- `List.sort()` — in place, stable, ascending (Int and Float numeric, String by scalar order). Only `[Int]`, `[Float]`, and `[String]`; other element types: KRV-E332.
- `List.join(sep: String) -> String` — joins elements with `sep` (empty list: `""`). Only `[String]`; other element types: KRV-E332.
- `List.sort_by(cmp: fn(T, T) -> Int)` — in place, stable; `cmp(a, b) < 0` puts `a` before `b`; any element type; `cmp` pure; failure propagates.
- `List.map(f: fn(T) -> U) -> [U]` — new list of `f(x)` in element order; `f` pure; failure propagates.
- `List.filter(pred: fn(T) -> Bool) -> [T]` — new list of elements where `pred(x)` is true, in order; `pred` pure; failure propagates.
- `List.fold(init: U, f: fn(U, T) -> U) -> U` — left fold: `f(acc, x)` for each element in order, from `init`; `f` pure; failure propagates.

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
