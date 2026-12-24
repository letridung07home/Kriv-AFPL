# v1 reference draft and token go/no-go (locked 2026-12-24)

Moved from [v1-scope.md](v1-scope.md) on 2026-12-24; the locked text is unchanged.

## v1 reference draft and token go/no-go (locked)

The reference gate is the CI formula `ceil(chars / 3.4) <= 2000`, which allows at most 6,800 characters; the word limit is 1,500. The frozen v0 reference read 6,668 characters and 1,094 words, estimated 1,962, with measured tokenizer counts in [reference-tokens.json](../../kriv/spec/reference-tokens.json) and the ledger in [counts.md](../../kriv/spec/counts.md).

The locked draft below has all four features: **6,790 characters, 1,042 words, estimated 1,998** (2 estimated tokens and 10 characters under the gate). Net change from v0 is +122 characters. **Go/no-go: go**; all four features fit, so none is deferred for budget. Measured tokenizer counts for v1 are recorded in `kriv/spec/v1/reference-tokens.json` when Phase 1 creates the v1 reference file. Any later wording change must keep the same gate and update this plan before implementation.

Wording cuts made to fit the additions (no v0 rule dropped; forms and examples kept, with shorter names `P` and `Res` in the type examples):

- Header and lexical: "then to a native binary" → "and a native binary"; "Code is pure unless it lists `needs`" → "Pure unless `needs`"; comments, names, and strings shortened to phrases; "keywords are reserved" restated to give the `from` exception; keyword list gains `while`.
- Types and memory: "compared by scalar order" and "mutable list" shortened; top-level sentence tightened ("may refer to each other"); heap paragraph shortened to "ref-counted heap values", "assignment/argument passing copy the handle", "`let` shadows; cycles allowed and not freed"; built-in type list shortened to a slash list ("Int/Bool/Null/String"); the Map literal rule keeps "string-literal keys".
- Expressions: literal and collection notes shortened; "take their type from context" → "use context type"; safe-access prose tightened ("yield `null`", "rest of chain"); the `??` sentence adds `Null` right operands and the nullable-left result; match paragraph compressed, with statement arm forms and optional comma added; precedence list adds `?:`, `??`, `?`/`:` and the safe postfix forms.
- Statements and functions: "the only loop form" removed because `while` is added; range, length, loop-control, and wildcard rules kept as clauses; `while` bullet added; return/fail bullets compressed; narrowing paragraph shortened while keeping each narrowing site and exit rule; "functions are top-level only" and the capabilities paragraph compressed ("closed order", "used by calls/callees", "up the call chain").
- Modules, tests, and errors: import paragraph compressed ("One file, one module", "path relative, `.kriv`, imported once"); test setup and failure wording compressed while keeping every fake, isolation rule, and exact-message rule; errors paragraph compressed ("Compile errors: ...", "Every `no-fix` has a reason").
- Formatter: `while`, safe/coalescing/conditional spacing and parenthesization, and block bare statement arms added; list and declaration rules compressed to slash lists.

The reference states the accepted forms and rules. Limits (no `??=`, optional calls, safe assignment, `Json` safe access, `do ... while`, C-style `for`, or truthiness) stay in the spec-delta and scope-limit text.

````text
# Kriv v1 reference

Kriv compiles to C and a native binary. Pure unless `needs`. Stdlib: `spec/stdlib.md`.

## Lexical

UTF-8, LF; comments `#` to line end. Names `[A-Za-z_][A-Za-z0-9_]*` (`_` wildcard). Keywords are reserved except `from`: field, parameter or local name (not top-level). Int literals decimal digits. Strings: double quotes, escapes `\" \\ \n \t \r`; single quotes not strings (KRV-E002). No semicolons (KRV-E006); one statement per line.

Keywords: `fn` `type` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in` `break` `continue` `return` `fail` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`

## Types

`Int` (64-bit signed, wrapping; `/` truncates to zero, `%` keeps dividend sign; `/0`/`%0` fail), `Bool`, `String` (immutable Unicode scalars, scalar order), `Null` (`null`), `[T]` mutable list, `Map<V>` (String keys, insertion order), structs, tagged unions, `T | Null` (nullable; only union).

Built in: `Json = Null | Bool(Bool) | Int(Int) | Str(String) | Arr([Json]) | Obj(Map<Json>)`. Stdlib types: `HttpRequest`, `HttpResponse`, opaque `Tcp`. `Json.Null` is JSON null; `null` has type `Null`.

Exported top-level `type`/`fn` may refer to each other in any order. Struct `type P = { x: Int, y: Int }`: `P { x: 1, y: 2 }`. Union `type Side = White | Black` or `type Res = Ok { value: Json } | Err(String)`: qualified variants `Side.White`, `Res.Ok { value: v }`, `Res.Err("bad")`.

## Memory

Int/Bool/Null/String are immutable. List/Map/struct/union are ref-counted heap values; assignment/argument passing copy the handle; mutations are shared. `let` shadows; cycles allowed and not freed. `==` and `!=` compare structurally (maps: same keys, any order; unions: same variant and payloads); on a cycle `==` fails (KRV-R009). `< <= > >=` take Int or String only; `==` needs matching types (or `T | Null` against `Null`).

## Expressions

Precedence low→high: `?:` (right); `??` (right); `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` `not`; postfix `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, `?.[i]`; primary. `+` adds Ints or joins Strings, never mixed. `and`/`or` short-circuit. Conditions are Bool; no truthiness.

`a?.f`, `a?.[i]`, `a?.m(args)`: nullable `a` evaluated once; if `null`, skip index/args and rest of chain, yield `null`; else `U | Null`. `a ?? b`: `a` (`T | Null`/`Null`) once; if not `null` return `a`, else evaluate `b` (`T`/`T | Null`/`Null`, same `T`); type `T` if `b` is `T`, else `T | Null` for nullable `a`, else `b`'s type. `cond ? x : y`: Bool `cond`; one branch runs; one type (same, `T | Null` for a `Null`/`T | Null` branch, or expected); no conversion.

Literals: `42`, `"hi"`, `true`, `false`, `null`, `[1, 2]`, `{ "a": 1 }` (Map, string-literal keys), struct/variant forms above. Elements/arguments/map values use context type; `[]`/`{}` need an expected type; one element type per literal (KRV-E336).

`let name = expr` infers; `let name: Type = expr` checks. Assignment `lvalue = expr` (name with `.field`/`[i]` steps).

`match expr { pat => expr, ... }`: expression; as a statement, arms: expressions, blocks, or one `return`/`fail`/`if` statement (a block arm, optional comma). Value arms: one expression type. Patterns: `_`, binding `x`, literal, `Type.Variant`, `Type.Variant(p, ...)`, `Type.Variant { f, g: pat }` (`f` binds `f`). Union match covers every variant; literal match needs `_` or a binding. In `if`/`for`/`while`/`match` headers, `{` starts the block; parenthesize struct literals.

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

Omit `-> R` for no result, `needs` when pure; functions are top-level. `fn main()` is the build/run entry: no parameters or result.

Capabilities (closed order): `console`, `fs`, `http`, `net`, `random`, `time`. Lists exactly those used by calls/callees. Missing: KRV-E204, one patch adds it up the call chain to each root, across files. Unused: KRV-E205, removed. Out of order: KRV-E203, sorted. Duplicate: KRV-E202, deleted. Roots: `main`, `test` blocks (needs fakeable), functions with no caller.

## Modules

One file, one module. Imports first: `import { a, B } from "./util.kriv"`; path relative, `.kriv`, imported once; formatter sorts names; acyclic. Reserved: built-in type names, `min`, `max`, stdlib namespaces `console fs http json net random str time fake`; `main` is the entry name.

## Tests

A test is a root: `test "name" { ... }` holds setup, `expect expr` (Bool; `actual == expected` failures report test name, line, expected, actual, first difference path (KRV-T001, no fix)), `expect_fail expr, "message"` (exact message). Setup (test blocks only): `fake.clock(ms)` (`time.sleep` advances it), `fake.seed(n)`, `fake.file`, `fake.http` routes, `fake.output`, `fake.requests`, `fake.sleeps`, `fake.random` script. Isolation: clock 0, seed 0, empty temp fs, no routes, empty console/call logs. `net` has no fake; a test needing `net` fails to compile (KRV-E401). `kriv test` runs the entry file's tests and imports, twice, in reverse order; results must match.

## Errors as data

Compile errors: `code`, `file`, `line`, `column`, `state` (`fix`/`no-fix`), `message` (one template per code), `found`, `needed`, plus one patch of exact edits for `fix` (same JSON field names). All independent errors appear in one run. Every `no-fix` has a reason; a guess is `no-fix`. Runtime `KRV-Rxxx`, tests `KRV-Txxx`; catalog `spec/errors.md`.

## Formatter

`kriv fmt`: 2-space indent; one statement per line; `{` ends line; `} else {`; `while cond {`; match arms one per line, trailing comma; bare statement arms become blocks; single spaces around binary operators, `??`, `?`/`:` in `?:`, after `,`/`:`; none in `?.`, `?.[i]`; parameter/argument/list/map/struct/needs lists never wrap; type declarations one line; no column alignment; one blank line between top-level items, none in blocks; LF, final newline; statement order kept. Formatting twice is identical.
````
