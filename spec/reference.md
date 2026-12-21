# Kriv v0 reference

Kriv compiles to C, then to a native binary. Code is pure unless it lists `needs`. Stdlib: `spec/stdlib.md`.

## Lexical

UTF-8, LF. Comment: `#` to end of line. Names: `[A-Za-z_][A-Za-z0-9_]*` except `_` (the wildcard); keywords are reserved. Int literals are decimal digits. Strings use double quotes and escapes `\" \\ \n \t \r`; single quotes are not strings (KRV-E002). No semicolons (KRV-E006); one statement per line.

Keywords: `fn` `type` `import` `from` `test` `needs` `let` `if` `else` `for` `in` `break` `continue` `return` `fail` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`

## Types

`Int` (64-bit signed, wrapping; `/` truncates toward zero, `%` keeps the dividend sign; `/0` and `%0` fail), `Bool`, `String` (immutable Unicode scalars; compared by scalar order), `Null` (`null`), `[T]` (mutable list), `Map<V>` (String keys, insertion order), structs, tagged unions, and `T | Null` (nullable; the only union syntax).

Built in: `Json = Null | Bool(Bool) | Int(Int) | Str(String) | Arr([Json]) | Obj(Map<Json>)`. Stdlib types: `HttpRequest`, `HttpResponse`, opaque `Tcp` (`spec/stdlib.md`). `Json.Null` is JSON null; `null` has type `Null`.

Top-level `type` and `fn` are exported and may refer to each other in any order. Struct `type Point = { x: Int, y: Int }`: value `Point { x: 1, y: 2 }`. Union `type Side = White | Black` or `type Result = Ok { value: Json } | Err(String)`: variants are qualified, `Side.White`, `Result.Ok { value: v }`, `Result.Err("bad")`.

## Memory

Int, Bool, Null and String are immutable. List, Map, struct and union values are heap objects with reference counting; assignment and argument passing copy the handle, so mutations are shared. `let` may shadow. Cycles are allowed and not freed. `==` and `!=` compare structurally (maps: same keys, any order; unions: same variant and payloads); on a cycle `==` fails (KRV-R009). `< <= > >=` take Int or String only; `==` needs matching types (or `T | Null` against `Null`).

## Expressions

Precedence, low to high: `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` `not`; postfix `.name`, `(args)`, `[i]`; primary. `+` adds Ints or joins Strings, never mixed. `and` and `or` short-circuit. Conditions must be Bool: no truthiness.

Literals: `42`, `"hi"`, `true`, `false`, `null`, `[1, 2]`, `{ "a": 1 }` (Map, string-literal keys), struct and variant forms above. Elements, arguments and map values take their type from context; `[]` and `{}` need an expected type; a literal has one element type (KRV-E336).

`let name = expr` infers the type; `let name: Type = expr` checks it. Assignment: `lvalue = expr` (a name with `.field` or `[i]` steps).

`match expr { pat => expr, ... }` is an expression; as a statement its arms may also be blocks. In a value position every arm is an expression of one type. Patterns: `_`, a binding `x`, a literal, or `Type.Variant`, `Type.Variant(p, ...)`, `Type.Variant { f, g: pat }` (shorthand `f` binds `f`). A union match must cover every variant; a literal match needs `_` or a binding. In `if`, `for` and `match` headers, `{` starts the block; parenthesize a struct literal there.

## Statements

- `for x in list { }` and `for i in a..b { }`: the only loop form. A range is half-open and ascending; both ends are evaluated once. List length is read once. `break` and `continue` apply to the nearest loop; `_` drops the loop variable.
- `if cond { } else if cond { } else { }`.
- `return expr` returns a value; `return` alone exits a function without a result. A function with a result type must return on every path (KRV-E303).
- `fail expr` raises a runtime error (KRV-R001) with a String message.
- Any expression is also a statement; its value is dropped.

Null narrowing: a local `x: T | Null` is `T` on the right of `x != null and ...` and `x == null or ...`, in the `if` block for condition `x != null`, in the `else` block for `x == null`, and after `if x == null { ... }` whose block always exits (`return`, `fail`, `break`, `continue`). Narrowing ends when `x` is reassigned.

## Functions and needs

`fn name(p: T, ...) -> R needs { caps } { body }`

Omit `-> R` for no result; omit `needs` when pure. Functions are top-level only. `fn main()` is the `kriv build`/`kriv run` entry; no parameters, no result.

Capabilities are a closed ordered list: `console`, `fs`, `http`, `net`, `random`, `time`. A function lists exactly the capabilities used by its calls and by the functions it calls. Missing: KRV-E204; one patch adds it to every function on the call chain to each root, across files. Unused: KRV-E205, removed. Out of order: KRV-E203, sorted. Duplicate: KRV-E202, deleted. Roots: `main`, `test` blocks (needs fakeable), and functions with no caller.

## Modules

One file is one module. Imports come first: `import { a, B } from "./util.kriv"`. The path is relative, ends in `.kriv`, imported once; the formatter sorts names. Imports must be acyclic. Built-in type names, `min`, `max` and stdlib namespaces `console fs http json net random str time fake` are reserved; `main` is the entry name.

## Tests

A test is a root: `test "name" { ... }` holds setup, `expect expr` (Bool; for `actual == expected` a failure reports test name, line, expected, actual and the first difference path, KRV-T001, no fix) and `expect_fail expr, "message"` (passes only on that exact message). Setup (`spec/stdlib.md`, test blocks only): `fake.clock(ms)` (starts 0; `time.sleep` advances it), `fake.seed(n)` (starts 0), `fake.file`, `fake.http` routes, `fake.output`, `fake.requests`, `fake.sleeps`, `fake.random` script. Isolation: clock 0, seed 0, empty temp fs, no routes, empty console and call logs. `net` has no fake: a test that needs `net` fails to compile (KRV-E401). `kriv test` runs every test in the entry file and its imports, twice and in reverse order; results must match.

## Errors as data

Every compile error has `code`, `file`, `line`, `column`, `state` (`fix` or `no-fix`), `message` (one template per code), `found`, `needed`, and for `fix` one patch: a list of exact edits (same JSON field names). All independent errors appear in one run. Every `no-fix` error has a reason; a guess is `no-fix`. Runtime: `KRV-Rxxx`; tests: `KRV-Txxx`. Catalog: `spec/errors.md`.

## Formatter

`kriv fmt` uses one layout: 2-space indent; one statement per line; `{` ends the line; `} else {`; match arms one per line with a trailing comma; single spaces around binary operators and after `,` `:`; parameter, argument, list, map, struct and needs lists stay on one line and never wrap; type declarations stay on one line; no column alignment; one blank line between top-level items, none inside blocks; LF, final newline; statement order kept. Formatting twice gives the same text.
