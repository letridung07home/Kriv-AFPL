# Kriv v1 no-fix compile errors (generated)

Generated from [errors.md](errors.md) by `kriv/compiler/tools/gen_tables_v1.mjs`. Do not edit by hand.

Compile classes with a safe one-patch fix: 17. Compile classes with no safe one-patch repair: 72, each with a stored reason. v1 reuses the frozen v0 repair fixtures under [repairs/](../repairs/README.md) read-only. `kriv-v1 spec` prints the same list.

| Code | Message template | Why there is no safe patch |
| --- | --- | --- |
| `KRV-E001` | `unexpected character {ch}` | Not a Kriv token; rewrite the line. |
| `KRV-E003` | `unterminated string` | Add the closing quote; the intended end is not known. |
| `KRV-E004` | `invalid escape {esc}` | Only those five escapes exist. |
| `KRV-E005` | `integer literal out of range` | Int is 64-bit signed. |
| `KRV-E007` | `expected {needed}, found {found}` | A structural edit is needed to match the grammar; the message names the expected form. |
| `KRV-E101` | `{name} is not declared` | The name is not a local, a top-level declaration, or an import. |
| `KRV-E102` | `duplicate top-level name {name}` | Top-level names must be unique in a module. |
| `KRV-E104` | `cannot import {path}` | The path must be relative, end in `.kriv`, and exist. A path that only misses `./` or `.kriv` and names an existing file is reported as KRV-E342 with a fix. |
| `KRV-E105` | `{name} is not declared in {path}` | The imported module has no such top-level name. |
| `KRV-E106` | `import cycle: {chain}` | Modules must form a DAG; restructure imports. |
| `KRV-E107` | `{name} is reserved` | Reserved keywords (`from` is allowed as a field, parameter, local, binding, or literal or pattern field name), built-in type names (including `Float` and `Result`), `min`, `max`, and stdlib namespaces (including `math`) cannot be declared; type parameters may not use reserved built-in names; interfaces follow the top-level reserved-name rules; `main` is reserved for the entry function. `Result` is a reserved built-in type name; declaring a type or type parameter named `Result` is rejected. `Ok` and `Err` are not reserved names. |
| `KRV-E108` | `duplicate name {name}` | Parameters, type parameters, and imported names in one scope must be unique. |
| `KRV-E110` | `unknown type {type}` | The type is not built in, declared, or imported; type parameters are scoped to their declaration. Unknown bound names are KRV-E110; non-interface bound names are KRV-E361. The TypeScript names `number`, `string` and `boolean` are reported as KRV-E341 with a fix. |
| `KRV-E111` | `only T \| Null unions are allowed` | Kriv has nullable types; general unions must be named tagged unions. |
| `KRV-E112` | `{type} takes {n} type argument(s)` | `{type}` is the named declaration, built-in, or type parameter without arguments; `{n}` is the required count (`1` for `Map<V>`, `0` for non-generic names and type parameters); found is the whole written type form; needed is the declared arity form or the plain name for a zero-parameter or non-generic name. Covers `Map<V>`, user generic types, aliases, interfaces, generic parameters, missing or extra arguments, arguments on non-generic names, and arguments on type parameters. Place: whole written type form. `Result` expects exactly two type arguments; bare `Result`, `Result<Int>`, `Result<Int, String, Bool>`, and bare construction `Result.Ok(...)` report `KRV-E112` with message `Result takes 2 type argument(s)`, found = the whole written type form (or the `Result` type-name base), needed = `Result<T, E>`, place = that written form (or base). |
| `KRV-E113` | `duplicate field {field} in {type}` | Field names must be unique inside a struct, variant, or interface. |
| `KRV-E114` | `duplicate variant {variant} in {type}` | Variant names must be unique inside a union. |
| `KRV-E201` | `unknown capability {cap}` | The capability list is closed. Also covers function-type `needs` lists. |
| `KRV-E301` | `{name} has type {needed}, found {found}` | The value and the annotation disagree; no safe automatic conversion exists at this place. An `Int` argument for a `String` parameter is reported as KRV-E339 with a fix. |
| `KRV-E302` | `function returns {needed}, found {found}` | The returned value has the wrong type. |
| `KRV-E303` | `function can finish without returning {type}` | Every path of a function with a result type must end in `return` or `fail`; the return value needs the author. `try` is not a normal return path; a result function still needs explicit return paths, while a `try` statement does not satisfy them. |
| `KRV-E304` | `return does not match the function result` | A function with a result needs `return expr`; a function without a result needs bare `return` or nothing. |
| `KRV-E305` | `condition must be Bool, found {found}` | No truthiness; write a comparison. |
| `KRV-E307` | `{type} has no member {name}` | The type has no such field or built-in method. An unbounded type parameter has no members; a bounded type parameter exposes only its interface fields. A known TypeScript member name with a Kriv equivalent is reported as KRV-E337 with a fix. |
| `KRV-E309` | `{type} has no field {field}` | The struct or variant has no such field. |
| `KRV-E310` | `missing field {field} of {type}` | Every field must be given; the value needs the author. A missing field of type `T \| Null` is reported as KRV-E340 with a fix. |
| `KRV-E311` | `duplicate field {field} of {type}` | Remove one field; which value is intended is not known. |
| `KRV-E312` | `invalid variant {variant} for {type}` | The variant does not exist, belongs to another union, or needs/forbids a payload. |
| `KRV-E313` | `match is not exhaustive; missing {variants}` | Add the missing arms or `_`; the arm results need the author. Built-in `Result` is a tagged union; an exhaustive match needs the `Ok` and `Err` variants, and aliases expand to the same variants. |
| `KRV-E314` | `match arm has type {found}, expected {needed}` | All value arms of a match must have one type. |
| `KRV-E315` | `pattern does not match type {needed}` | The pattern's literal, variant or arity does not fit the matched value. Generic union pattern type names resolve from the scrutinee; type arguments in patterns are KRV-E007. |
| `KRV-E316` | `match block in value position` | A match used as a value needs expression arms; use a statement match or a helper function. |
| `KRV-E317` | `operator {op} cannot take {found}` | Operand types do not fit the operator; the right expression needs the author. Covers operators on bare or parameter-containing types. Mixed Int/Float operands and Float range bounds are reported here. Needed text is `two Ints, two Floats, or two Strings` for `+` and comparisons, `two Ints or two Floats` for `-`, `*`, `/`, `two Ints` for `%`, `Int or Float` for unary `-`, and `Int` for `..`. |
| `KRV-E319` | `cannot compare {left} with {right}` | `==` and `!=` need matching types or `T \| Null` against `Null`; compare unions with `match`. Int and Float are distinct types and matches must agree; no conversion is added. Applies before KRV-E354 and KRV-E355 for mismatched operand types. |
| `KRV-E320` | `index must be Int, found {found}` | List and String indices are Int; check a nullable index first. |
| `KRV-E321` | `{found} is not indexable` | Only lists and Strings support `[i]`; Map uses `.get`. A bare type parameter is not indexable. |
| `KRV-E322` | `{fn} takes {needed} argument(s), found {found}` | Add or remove arguments; defaults do not exist. `{fn}` is the callee source text, `function` for a lambda literal, or the `List.<helper>` path for a library helper. |
| `KRV-E323` | `argument {n} of {fn} has type {needed}, found {found}` | The argument type does not match the parameter; no safe conversion exists. An `Int` argument for a `String` parameter is reported as KRV-E339 with a fix. `{fn}` follows the KRV-E322 rule. |
| `KRV-E324` | `{found} is nullable here; {needed} is needed` | Check the value against `null` first (narrowing). |
| `KRV-E325` | `{name} has type {needed}, found {found}` | Assignment must keep the variable's type. |
| `KRV-E326` | `cannot assign to {target}` | Only names, struct fields and list elements are assignable; String is immutable. A field read through an interface bound is read-only: direct assignment `x.f = value` is KRV-E326; mutating through the read value follows the value's rules. |
| `KRV-E327` | `cannot iterate over {found}` | `for` iterates a list or a range. A bare type parameter is not iterable. |
| `KRV-E328` | `cannot infer type; add a type annotation` | Empty list and map literals have no element type. |
| `KRV-E329` | `duplicate map key {key}` | Remove or rename one key; which value is intended is not known. |
| `KRV-E330` | `{found} is not callable` | Only functions, function values, variants and stdlib functions can be called. A bare type parameter and a bare interface or type name in a value or callee position are not callable. |
| `KRV-E331` | `main must take no type parameters, parameters, or result` | The entry point takes no type parameters, parameters, or result. |
| `KRV-E332` | `{member} is not available on {found}` | Built-in list helpers exist only for those element types; write the loop for others, or use `List.sort_by` for any element type with a comparator. |
| `KRV-E333` | `{keyword} is only allowed inside a loop` | There is no loop to break or continue. |
| `KRV-E334` | `{name} is not a struct` | Struct literals need a struct type; aliases expand in struct-literal type names, variants use `Type.Variant { ... }`, and an interface name as a struct-literal type is KRV-E356 rather than KRV-E334. |
| `KRV-E335` | `duplicate binding {name} in pattern` | One pattern cannot bind the same name twice. |
| `KRV-E336` | `{kind} literal needs one type, found {first} and {second}` | All elements of a list literal and all values of a map literal must share one type; the right type or conversion needs the author. |
| `KRV-E349` | `?. needs a nullable base, found {found}` | Safe access needs a nullable base with an underlying value type. |
| `KRV-E350` | `?? needs a nullable left, found {found}` | Coalescing is only for nullable values. |
| `KRV-E351` | `?? right has type {found}, expected {needed}` | The right must fit `T \| Null`, with no conversion. |
| `KRV-E352` | `?: branch has type {found}, expected {needed}` | The branches need one type, with no conversion. |
| `KRV-E353` | `call needs a function, found {found}` | Only functions, function values, and stdlib methods can be called, and a value of another type is not callable. Covers calls on bare type parameters and nullable function fields. |
| `KRV-E354` | `cannot compare {found}; it contains a function` | Function values have no equality, and a type that contains a function type cannot be compared structurally. Applies only when both operand types match and no type parameter remains. |
| `KRV-E355` | `cannot compare {found}; it contains a type parameter` | Equality needs a concrete type without type parameters; only `null` checks are allowed on a nullable type parameter; instantiate for other comparisons. |
| `KRV-E356` | `{found} is an interface, not a type` | Interfaces are field contracts usable only as generic function type-parameter bounds, not values or runtime types. |
| `KRV-E357` | `type alias cycle: {chain}` | Alias expansion must end at a concrete type; break the cycle. |
| `KRV-E358` | `type {found} does not implement {needed}` | A bound requires a struct with every interface field at a fitting type; add missing fields or fix field types; at a symbolic check, a type parameter satisfies the bound only through a same-or-fitting declared interface bound, or a substituted generic struct field set. |
| `KRV-E359` | `cannot infer type parameter {name}` | No argument or expected type fixes this parameter, and explicit type arguments do not exist in this set. |
| `KRV-E360` | `generic instantiation limit exceeded for {name}` | Each distinct generic type or function instance expands at codegen; generic type and function declarations may have at most 64 concrete instances; aliases and interface bounds emit no code and are not counted; remove polymorphic recursion or use a non-generic helper. The 64-instance cap applies to built-in `Result` monomorphizations with declaration name `Result`; aliases expand before counting. For built-in `Result` only, the single report is at the written type form or literal type-name base that first requests the 65th distinct concrete instance (or the enclosing written form at the use site for an alias or generic substitution), with found = that written form and needed = `at most 64 distinct instantiations`; the rejected instance is `Type::Error`, and existing user generic type and function reporting stays unchanged. |
| `KRV-E361` | `bound must be an interface, found {found}` | Only interface names can constrain a generic function type parameter; use an interface declaration. |
| `KRV-E362` | `number literal out of range` | Float is finite IEEE 754 binary64, so a literal that rounds to a non-finite value is not valid; use a smaller literal. |
| `KRV-E363` | `try needs a Result, found {found}` | `try` propagates only a built-in `Result<T, E>` value; aliases expand, and nullable, `Json`, and user unions are not accepted. No fix class, no repair fixture. |
| `KRV-E364` | `try needs a function returning Result, found {found}` | An early error returns from the nearest enclosing function or lambda, whose declared result must be `Result<U, F>`. No fix class, no repair fixture. |
| `KRV-E365` | `try error type {found} does not fit function error type {needed}` | The early `Err` value must fit the enclosing result's error type; no implicit conversion is added. No fix class, no repair fixture. |
| `KRV-E401` | `test needs {cap}, which has no fake provider` | Test mode links only fake providers; `net` is real-only in v0. |
| `KRV-E402` | `fake.{fn} is only allowed in a test block` | Test setup does not exist at run time. |
| `KRV-E403` | `expect needs Bool, found {found}` | Write `expect actual == expected` or another Bool condition. |
| `KRV-E404` | `duplicate test name {name}` | Test names must be unique in a module. |
