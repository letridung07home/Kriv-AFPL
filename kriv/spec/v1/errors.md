# Kriv v1 error catalog

Every compile error is data, never free text. One line per error class below is the complete catalog for v1; `kriv-v1 spec` prints it. The catalog has three parts: compile errors (`KRV-Exxx`), runtime failures (`KRV-Rxxx`) and test failures (`KRV-Txxx`).

## Data shape

Each compile error object has these fields:

- `code`: `KRV-Exxx`, fixed per class.
- `file`, `line`, `column`: 1-based place. `line` and `column` start at the first character of `found`.
- `state`: `fix` or `no-fix`.
- `message`: the fixed template for the code with placeholders filled in.
- `found`: the text at the error place, as written (for a deletion it is the text to delete).
- `needed`: the text that belongs there (empty when the fix only deletes text).
- `fix`: present only when `state` is `fix`. One patch: an ordered list of edits `{ file, line, column, old, new }`. Each edit replaces `old` at `line:column` with `new`. A patch with several edits (a capability chain) is still one patch, applied as a unit.

Text form shown to the agent:

```
KRV-E204  app.kriv:5:11  state: fix
  main calls total, which needs time. main does not list it.
  found:  needs { http }
  needed: needs { http, time }
  fix:    app.kriv:5:11  replace `needs { http }` with `needs { http, time }`
```

Rules: the compiler reports all independent errors in one run; message text is fixed per code; a fix is offered only when the repair is exact and adds no new error; when two repairs are plausible the class is `no-fix`. Every `no-fix` class stores a reason. Codes are never reused and a retired code is not reassigned.

## Compile errors: lexical and syntax (E0xx)

| Code | Message template | Found → needed | State | Fix patch rule or no-fix reason |
| --- | --- | --- | --- | --- |
| KRV-E001 | `unexpected character {ch}` | character → (none) | no-fix | Not a Kriv token; rewrite the line. |
| KRV-E002 | `strings use double quotes` | `'...'` → `"..."` | fix | Replace the single-quoted literal with a double-quoted string: escape `"` and unescape `\'`. If the literal holds any escape other than `\" \\ \n \t \r \'`, it is reported as an invalid escape instead. |
| KRV-E003 | `unterminated string` | opening `"` → closing `"` | no-fix | Add the closing quote; the intended end is not known. |
| KRV-E004 | `invalid escape {esc}` | escape → one of `\" \\ \n \t \r` | no-fix | Only those five escapes exist. |
| KRV-E005 | `integer literal out of range` | literal → 64-bit signed literal | no-fix | Int is 64-bit signed. |
| KRV-E006 | `semicolons are not used` | `;` → newline and indent (or nothing at end of line) | fix | Replace `;` with a newline plus the indentation of the current line; delete it when only whitespace follows on the line. |
| KRV-E007 | `expected {needed}, found {found}` | token → expected token or construct | no-fix | A structural edit is needed to match the grammar; the message names the expected form. |

## Compile errors: names, modules, declarations (E1xx)

| Code | Message template | Found → needed | State | Fix patch rule or no-fix reason |
| --- | --- | --- | --- | --- |
| KRV-E101 | `{name} is not declared` | `{name}` → declared name | no-fix | The name is not a local, a top-level declaration, or an import. |
| KRV-E102 | `duplicate top-level name {name}` | `{name}` → unique name | no-fix | Top-level names must be unique in a module. |
| KRV-E103 | `{name} is used but not imported; it exists in {path}` | old import line → new import line with `{name}` | fix | Insert `{name}` in sorted order into the name list of the single import from `{path}`. Place: the import statement. Covers aliases and interfaces in the imported-name list. |
| KRV-E104 | `cannot import {path}` | path string → relative `.kriv` path to an existing file | no-fix | The path must be relative, end in `.kriv`, and exist. A path that only misses `./` or `.kriv` and names an existing file is reported as KRV-E342 with a fix. |
| KRV-E105 | `{name} is not declared in {path}` | `{name}` → name declared in that module | no-fix | The imported module has no such top-level name. |
| KRV-E106 | `import cycle: {chain}` | cycle path → acyclic imports | no-fix | Modules must form a DAG; restructure imports. |
| KRV-E107 | `{name} is reserved` | `{name}` → other name | no-fix | Reserved keywords (`from` is allowed as a field, parameter, local, binding, or literal or pattern field name), built-in type names (including `Float` and `Result`), `min`, `max`, and stdlib namespaces (including `math`) cannot be declared; type parameters may not use reserved built-in names; interfaces follow the top-level reserved-name rules; `main` is reserved for the entry function. `Result` is a reserved built-in type name; declaring a type or type parameter named `Result` is rejected. `Ok` and `Err` are not reserved names. |
| KRV-E108 | `duplicate name {name}` | second `{name}` → other name | no-fix | Parameters, type parameters, and imported names in one scope must be unique. |
| KRV-E109 | `{path} is imported more than once` | second import line → (none) | fix | Merge the second import's names into the first import, sorted and without duplicates, and delete the second import line; both edits in one patch. |
| KRV-E110 | `unknown type {type}` | `{type}` → declared type | no-fix | The type is not built in, declared, or imported; type parameters are scoped to their declaration. Unknown bound names are KRV-E110; non-interface bound names are KRV-E361. The TypeScript names `number`, `string` and `boolean` are reported as KRV-E341 with a fix. |
| KRV-E111 | `only T \| Null unions are allowed` | `A \| B` → `T \| Null` or a named union | no-fix | Kriv has nullable types; general unions must be named tagged unions. |
| KRV-E112 | `{type} takes {n} type argument(s)` | whole written type form → declared arity form (`Map<V>`, `Box<T>`, `Pair<A, B>`) or plain name (`Point`, `T`) | no-fix | `{type}` is the named declaration, built-in, or type parameter without arguments; `{n}` is the required count (`1` for `Map<V>`, `0` for non-generic names and type parameters); found is the whole written type form; needed is the declared arity form or the plain name for a zero-parameter or non-generic name. Covers `Map<V>`, user generic types, aliases, interfaces, generic parameters, missing or extra arguments, arguments on non-generic names, and arguments on type parameters. Place: whole written type form. `Result` expects exactly two type arguments; bare `Result`, `Result<Int>`, `Result<Int, String, Bool>`, and bare construction `Result.Ok(...)` report `KRV-E112` with message `Result takes 2 type argument(s)`, found = the whole written type form (or the `Result` type-name base), needed = `Result<T, E>`, place = that written form (or base). |
| KRV-E113 | `duplicate field {field} in {type}` | repeated field name → unique field names | no-fix | Field names must be unique inside a struct, variant, or interface. |
| KRV-E114 | `duplicate variant {variant} in {type}` | repeated variant name → unique variant names | no-fix | Variant names must be unique inside a union. |

## Compile errors: needs (E2xx)

| Code | Message template | Found → needed | State | Fix patch rule or no-fix reason |
| --- | --- | --- | --- | --- |
| KRV-E201 | `unknown capability {cap}` | `{cap}` → one of console, fs, http, net, random, time | no-fix | The capability list is closed. Also covers function-type `needs` lists. |
| KRV-E202 | `duplicate capability {cap}` | list with repeat → list without it | fix | Keep the first occurrence of each capability; delete every later occurrence together with the `, ` before it. Also covers function-type `needs` lists. |
| KRV-E203 | `capabilities must be in canonical order` | unsorted list → sorted list | fix | Sort the capabilities: console, fs, http, net, random, time. Also covers function-type `needs` lists. |
| KRV-E204 | `{fn} calls {callee}, which needs {cap}. {fn} does not list it.` | with a clause: old clause → clause with `{cap}`; without one: `{` → `needs { {cap} } {` | fix | Place: the `needs` clause if present; otherwise the `{` of the function body. Roots are `main`, every `test` block, and every function with no caller in the project (in any module). One patch: for every function from the reported one up the call chain to each root that lacks `{cap}`, insert `{cap}` into its sorted `needs` list, or insert ` needs { {cap} }` before its `{` when it has no clause; the edit replaces the clause or the `{`. Callers in other modules are included. Report once, at the deepest function missing `{cap}` (closest to the direct call). A call to a function value records every capability in its type at the call site like a direct capability call; `{callee}` is the callee source text, or `function` for a lambda literal. |
| KRV-E205 | `{fn} lists {cap}, but nothing in it needs {cap}.` | current needs clause → clause without `{cap}`, or empty when the clause is deleted | fix | Remove `{cap}` with one adjacent comma and its space (the preceding `, ` for the last item, the following `, ` otherwise); if the list becomes empty, delete the whole ` needs { ... }` clause together with the space before it. Creating, passing, or returning a function value does not use its capabilities, and a function type has no unused-capability check. |

## Compile errors: types and calls (E3xx)

| Code | Message template | Found → needed | State | Fix patch rule or no-fix reason |
| --- | --- | --- | --- | --- |
| KRV-E301 | `{name} has type {needed}, found {found}` | initializer type → annotated type | no-fix | The value and the annotation disagree; no safe automatic conversion exists at this place. An `Int` argument for a `String` parameter is reported as KRV-E339 with a fix. |
| KRV-E302 | `function returns {needed}, found {found}` | returned type → declared result type | no-fix | The returned value has the wrong type. |
| KRV-E303 | `function can finish without returning {type}` | end of function → `return {type}` | no-fix | Every path of a function with a result type must end in `return` or `fail`; the return value needs the author. `try` is not a normal return path; a result function still needs explicit return paths, while a `try` statement does not satisfy them. |
| KRV-E304 | `return does not match the function result` | `return expr` or `return` → the other form | no-fix | A function with a result needs `return expr`; a function without a result needs bare `return` or nothing. |
| KRV-E305 | `condition must be Bool, found {found}` | condition → Bool expression | no-fix | No truthiness; write a comparison. |
| KRV-E306 | `nullable condition must be Bool; add a null check` | `expr` → `expr != null` | fix | Replace the nullable condition expression with `expr != null`. |
| KRV-E307 | `{type} has no member {name}` | `.name` → existing field or method | no-fix | The type has no such field or built-in method. An unbounded type parameter has no members; a bounded type parameter exposes only its interface fields. A known TypeScript member name with a Kriv equivalent is reported as KRV-E337 with a fix. |
| KRV-E308 | `.length is not a Kriv member; use .len` | `.length` → `.len` | fix | Replace `.length` with `.len`; when an empty `()` follows, delete it too. With arguments the member is reported as an unknown member instead. |
| KRV-E309 | `{type} has no field {field}` | `{field}: ...` → existing field | no-fix | The struct or variant has no such field. |
| KRV-E310 | `missing field {field} of {type}` | literal → literal with `{field}: value` | no-fix | Every field must be given; the value needs the author. A missing field of type `T \| Null` is reported as KRV-E340 with a fix. |
| KRV-E311 | `duplicate field {field} of {type}` | repeated field → one field | no-fix | Remove one field; which value is intended is not known. |
| KRV-E312 | `invalid variant {variant} for {type}` | variant form → declared variant with the right payload form | no-fix | The variant does not exist, belongs to another union, or needs/forbids a payload. |
| KRV-E313 | `match is not exhaustive; missing {variants}` | match arms → arms covering all variants | no-fix | Add the missing arms or `_`; the arm results need the author. Built-in `Result` is a tagged union; an exhaustive match needs the `Ok` and `Err` variants, and aliases expand to the same variants. |
| KRV-E314 | `match arm has type {found}, expected {needed}` | arm expression type → common arm type | no-fix | All value arms of a match must have one type. |
| KRV-E315 | `pattern does not match type {needed}` | pattern → pattern of the scrutinee type | no-fix | The pattern's literal, variant or arity does not fit the matched value. Generic union pattern type names resolve from the scrutinee; type arguments in patterns are KRV-E007. |
| KRV-E316 | `match block in value position` | block arm → expression arm | no-fix | A match used as a value needs expression arms; use a statement match or a helper function. |
| KRV-E317 | `operator {op} cannot take {found}` | operands → {needed} | no-fix | Operand types do not fit the operator; the right expression needs the author. Covers operators on bare or parameter-containing types. Mixed Int/Float operands and Float range bounds are reported here. Needed text is `two Ints, two Floats, or two Strings` for `+` and comparisons, `two Ints or two Floats` for `-`, `*`, `/`, `two Ints` for `%`, `Int or Float` for unary `-`, and `Int` for `..`. |
| KRV-E318 | `+ needs two Ints or two Strings; wrap the Int operand with str.from_int` | `String + Int` or `Int + String` → `String + str.from_int(Int)` | fix | Place: first character of the `+` expression. One edit replaces `found` (the whole expression) with `needed`: the same expression with the Int operand wrapped in `str.from_int(...)`. In a chain of `+` operators, report only the outermost failing `+`; a nested failing `+` is reported on the next run after the patch is applied. The message names Int and String because the fix applies to `String + Int` / `Int + String`; `+` also accepts two Floats, while mixed Int/Float and Float/String expressions report KRV-E317. |
| KRV-E319 | `cannot compare {left} with {right}` | left operand → operand of the other type | no-fix | `==` and `!=` need matching types or `T \| Null` against `Null`; compare unions with `match`. Int and Float are distinct types and matches must agree; no conversion is added. Applies before KRV-E354 and KRV-E355 for mismatched operand types. |
| KRV-E320 | `index must be Int, found {found}` | index expression → Int expression | no-fix | List and String indices are Int; check a nullable index first. |
| KRV-E321 | `{found} is not indexable` | indexed value → `[T]` or String | no-fix | Only lists and Strings support `[i]`; Map uses `.get`. A bare type parameter is not indexable. |
| KRV-E322 | `{fn} takes {needed} argument(s), found {found}` | call arguments → matching count | no-fix | Add or remove arguments; defaults do not exist. `{fn}` is the callee source text, `function` for a lambda literal, or the `List.<helper>` path for a library helper. |
| KRV-E323 | `argument {n} of {fn} has type {needed}, found {found}` | argument → parameter type | no-fix | The argument type does not match the parameter; no safe conversion exists. An `Int` argument for a `String` parameter is reported as KRV-E339 with a fix. `{fn}` follows the KRV-E322 rule. |
| KRV-E324 | `{found} is nullable here; {needed} is needed` | nullable expression → non-null value | no-fix | Check the value against `null` first (narrowing). |
| KRV-E325 | `{name} has type {needed}, found {found}` | assigned value type → binding type | no-fix | Assignment must keep the variable's type. |
| KRV-E326 | `cannot assign to {target}` | whole assignment target → `assignable name, field or list element` | no-fix | Only names, struct fields and list elements are assignable; String is immutable. A field read through an interface bound is read-only: direct assignment `x.f = value` is KRV-E326; mutating through the read value follows the value's rules. |
| KRV-E327 | `cannot iterate over {found}` | iterable → `[T]` or `a..b` | no-fix | `for` iterates a list or a range. A bare type parameter is not iterable. |
| KRV-E328 | `cannot infer type; add a type annotation` | `let x = []` / `{}` → `let x: Type = ...` | no-fix | Empty list and map literals have no element type. |
| KRV-E329 | `duplicate map key {key}` | repeated key → unique keys | no-fix | Remove or rename one key; which value is intended is not known. |
| KRV-E330 | `{found} is not callable` | callee → function name or constructor | no-fix | Only functions, function values, variants and stdlib functions can be called. A bare type parameter and a bare interface or type name in a value or callee position are not callable. |
| KRV-E331 | `main must take no type parameters, parameters, or result` | main header → `fn main()` | no-fix | The entry point takes no type parameters, parameters, or result. |
| KRV-E332 | `{member} is not available on {found}` | receiver → `[Int]`/`[Float]`/`[String]` for `sort`, `[String]` for `join` | no-fix | Built-in list helpers exist only for those element types; write the loop for others, or use `List.sort_by` for any element type with a comparator. |
| KRV-E333 | `{keyword} is only allowed inside a loop` | `break`/`continue` → inside `for` or `while` | no-fix | There is no loop to break or continue. |
| KRV-E334 | `{name} is not a struct` | literal type name → struct type | no-fix | Struct literals need a struct type; aliases expand in struct-literal type names, variants use `Type.Variant { ... }`, and an interface name as a struct-literal type is KRV-E356 rather than KRV-E334. |
| KRV-E335 | `duplicate binding {name} in pattern` | repeated binding name → distinct names | no-fix | One pattern cannot bind the same name twice. |
| KRV-E336 | `{kind} literal needs one type, found {first} and {second}` | elements or values of two types → elements or values of one type | no-fix | All elements of a list literal and all values of a map literal must share one type; the right type or conversion needs the author. |
| KRV-E337 | `{type} has no member {name}; use {needed}` | TypeScript member name → Kriv member name | fix | Place: the member name. Replace `toUpperCase`, `toLowerCase`, `startsWith`, `endsWith`, `indexOf`, `includes` on `String` with `to_upper`, `to_lower`, `starts_with`, `ends_with`, `index_of`, `contains`; `size` on `Map` with `len` and delete an empty `()` after it; `delete` on `Map` with `remove`; `log` on `console` with `print`. A renamed call records needs and checks arguments like the Kriv member or `console.print` it becomes. Other unknown members stay KRV-E307. |
| KRV-E338 | `.len is a property; remove the ()` | `.len()` → `.len` | fix | Replace `.len()` with `.len` when the call has no arguments. With arguments the member is reported as KRV-E307 instead. |
| KRV-E339 | `argument {n} of {fn} needs String, found Int; wrap it with str.from_int` | argument expression → `str.from_int(argument)` | fix | Place: the argument expression. When the parameter type is `String` and the argument type is `Int`, replace the argument with `str.from_int(arg)`. Other argument mismatches stay KRV-E323. |
| KRV-E340 | `missing field {field} of {type}; add {field}: null` | literal → literal with `{field}: null` | fix | When the missing field has type `T \| Null`, insert `{field}: null` right after the last field value (a trailing comma stays before the new field; comments and line breaks stay as written). Other missing fields stay KRV-E310; a literal span that does not close with `}` (for example because of a comment) is KRV-E310 no-fix. |
| KRV-E341 | `{type} is not a Kriv type; use {needed}` | `number`/`string`/`boolean` → `Int`/`String`/`Bool` | fix | Place: the type name. Replace `number` with `Int`, `string` with `String`, `boolean` with `Bool`. `number` still fixes to `Int`; `Float` has no TypeScript name mapping. Other unknown types stay KRV-E110. |
| KRV-E342 | `cannot import {path}; use {needed}` | path string → corrected path string | fix | Place: the import path string. Add a missing `./` prefix and/or `.kriv` suffix when the corrected path names an existing file next to the importing file. Other invalid paths stay KRV-E104. |
| KRV-E349 | `?. needs a nullable base, found {found}` | base type → `T \| Null` (`T` → `T \| Null`); plain `Null` → `` `T \| Null` (where `T` is a value type) `` | no-fix | Safe access needs a nullable base with an underlying value type. |
| KRV-E350 | `?? needs a nullable left, found {found}` | left type → `T \| Null` or `Null` | no-fix | Coalescing is only for nullable values. |
| KRV-E351 | `?? right has type {found}, expected {needed}` | right type → `T \| Null` | no-fix | The right must fit `T \| Null`, with no conversion. |
| KRV-E352 | `?: branch has type {found}, expected {needed}` | failing branch type → context expected type or then-branch type | no-fix | The branches need one type, with no conversion. |
| KRV-E353 | `call needs a function, found {found}` | callee type → `fn(...)` | no-fix | Only functions, function values, and stdlib methods can be called, and a value of another type is not callable. Covers calls on bare type parameters and nullable function fields. |
| KRV-E354 | `cannot compare {found}; it contains a function` | operand type → `a type without function values` | no-fix | Function values have no equality, and a type that contains a function type cannot be compared structurally. Applies only when both operand types match and no type parameter remains. |
| KRV-E355 | `cannot compare {found}; it contains a type parameter` | operand type → `a type without type parameters` | no-fix | Equality needs a concrete type without type parameters; only `null` checks are allowed on a nullable type parameter; instantiate for other comparisons. |
| KRV-E356 | `{found} is an interface, not a type` | interface name or written interface type form → `a type` | no-fix | Interfaces are field contracts usable only as generic function type-parameter bounds, not values or runtime types. |
| KRV-E357 | `type alias cycle: {chain}` | cycle chain → `acyclic aliases` | no-fix | Alias expansion must end at a concrete type; break the cycle. |
| KRV-E358 | `type {found} does not implement {needed}` | concrete or symbolic type → interface bound text (`I` or `I<Args>`) | no-fix | A bound requires a struct with every interface field at a fitting type; add missing fields or fix field types; at a symbolic check, a type parameter satisfies the bound only through a same-or-fitting declared interface bound, or a substituted generic struct field set. |
| KRV-E359 | `cannot infer type parameter {name}` | type parameter name → `a typed argument or expected function type` | no-fix | No argument or expected type fixes this parameter, and explicit type arguments do not exist in this set. |
| KRV-E360 | `generic instantiation limit exceeded for {name}` | declaration name → `at most 64 distinct instantiations` | no-fix | Each distinct generic type or function instance expands at codegen; generic type and function declarations may have at most 64 concrete instances; aliases and interface bounds emit no code and are not counted; remove polymorphic recursion or use a non-generic helper. The 64-instance cap applies to built-in `Result` monomorphizations with declaration name `Result`; aliases expand before counting. For built-in `Result` only, the single report is at the written type form or literal type-name base that first requests the 65th distinct concrete instance (or the enclosing written form at the use site for an alias or generic substitution), with found = that written form and needed = `at most 64 distinct instantiations`; the rejected instance is `Type::Error`, and existing user generic type and function reporting stays unchanged. |
| KRV-E361 | `bound must be an interface, found {found}` | bound name → `declared interface` | no-fix | Only interface names can constrain a generic function type parameter; use an interface declaration. |
| KRV-E362 | `number literal out of range` | literal → `a finite Float literal` | no-fix | Float is finite IEEE 754 binary64, so a literal that rounds to a non-finite value is not valid; use a smaller literal. |
| KRV-E363 | `try needs a Result, found {found}` | operand type → `Result<T, E>` | no-fix | `try` propagates only a built-in `Result<T, E>` value; aliases expand, and nullable, `Json`, and user unions are not accepted. No fix class, no repair fixture. |
| KRV-E364 | `try needs a function returning Result, found {found}` | `no result` or declared result type → `a function returning Result` | no-fix | An early error returns from the nearest enclosing function or lambda, whose declared result must be `Result<U, F>`. No fix class, no repair fixture. |
| KRV-E365 | `try error type {found} does not fit function error type {needed}` | operand error type → enclosing function error type | no-fix | The early `Err` value must fit the enclosing result's error type; no implicit conversion is added. No fix class, no repair fixture. |

## Compile errors: tests (E4xx)

| Code | Message template | Found → needed | State | Fix patch rule or no-fix reason |
| --- | --- | --- | --- | --- |
| KRV-E401 | `test needs {cap}, which has no fake provider` | needs `{cap}` → fakeable call or capability | no-fix | Test mode links only fake providers; `net` is real-only in v0. |
| KRV-E402 | `fake.{fn} is only allowed in a test block` | `fake.{fn}(...)` → move into `test` or use the real namespace | no-fix | Test setup does not exist at run time. |
| KRV-E403 | `expect needs Bool, found {found}` | `expect` operand → Bool expression | no-fix | Write `expect actual == expected` or another Bool condition. |
| KRV-E404 | `duplicate test name {name}` | second test name → unique name | no-fix | Test names must be unique in a module. |

## Runtime failures (KRV-Rxxx)

A runtime failure stops the current test (or run) at the failing line. In a test it is reported with the test name, code, message, line and 1-based stack of Kriv calls. `expect_fail` turns a matching failure into a pass.

| Code | Message template | Raised by | State | Reason |
| --- | --- | --- | --- | --- |
| KRV-R001 | `{message}` (from `fail expr`) | `fail expr` statement | no-fix | The message is the program's own. |
| KRV-R002 | `division by zero` | `/` or `%` with a zero right operand, including Float `/` with a zero divisor (`0.0` or `-0.0`) | no-fix | The value needs a zero check. |
| KRV-R003 | `index out of range: {detail}` | `s[i]`, `xs[i]`, `xs[i] = v`, `slice`, `pop`, `insert`, `remove`, `String.code_point`; detail is `{i} for length {n}`, `slice {a}..{b}`, or `pop on empty list` | no-fix | The index needs a bounds check. |
| KRV-R004 | `invalid argument to {fn}: {detail}` | `random.int`, `time.sleep`, `split("")`, `json.stringify`, `net.connect`, `math.sqrt`, `math.pow`, `str.from_code_point`; details are `invalid argument to math.sqrt: negative input`, `invalid argument to math.pow: domain error`, and `invalid argument to str.from_code_point: invalid scalar` | no-fix | The argument needs a valid value. |
| KRV-R005 | `io error: {detail}` | `fs.*` on a bad path or failing operation | no-fix | The path or filesystem state needs a change. |
| KRV-R006 | `http error: {detail}` | `http.request` transport failure in run mode | no-fix | The environment or URL needs a change. |
| KRV-R007 | `no fake route: {method} {url}` | `http.request` in test mode with no matching `fake.http` route | no-fix | Register the route in the test. |
| KRV-R008 | `network error: {detail}` | `net.connect`, `Tcp.send`, `Tcp.recv_line`, `Tcp.close` in run mode | no-fix | The network or address needs a change. |
| KRV-R009 | `cyclic value in equality` | `==` or `!=` on a value that contains itself | no-fix | Compare selected fields instead. |
| KRV-R010 | `number out of range` | Float `+`/`-`/`*`/`/` overflow, `math.*` non-finite results, and `math.to_int` outside Int range | no-fix | The value is outside the finite Float or Int range; check the operand or use a smaller value. |

## Test failures (KRV-Txxx)

Test failures are feedback, not compile errors. They report the test name, the failing line in the test file, and the values below. None carries a patch in v0: a wrong value needs a semantic edit, and the feedback gives what is needed to make it.

| Code | Message template | Reported values | State | Reason |
| --- | --- | --- | --- | --- |
| KRV-T001 | `assertion failed` | expected, actual, first difference path (for example `[2].age`, `{"user"}.name`, or `index 0`); line of the `expect` | no-fix | Wrong value; edit the logic that computes it. |
| KRV-T002 | `expected failure, none raised` | expected message, actual result value, line of `expect_fail` | no-fix | The call must fail as the spec says. |
| KRV-T003 | `wrong failure message` | expected message, actual message, line where the failure was raised | no-fix | The failure message must match the spec. |
| KRV-T004 | `unexpected runtime failure` | runtime code `KRV-Rxxx`, message, line where raised, call stack | no-fix | Use `expect_fail` only when the spec requires a failure; otherwise fix the cause. |
| KRV-T005 | `test timed out` | test name, limit in ms | no-fix | The code likely loops forever. |
| KRV-T006 | `test result changed on rerun` | test name, first run result, second or reversed run result | no-fix | Determinism rule broken (real time, entropy, or order-dependent state). |
