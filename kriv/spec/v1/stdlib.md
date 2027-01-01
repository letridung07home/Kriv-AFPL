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
