# Kriv v1 no-fix compile errors (generated)

Generated from [errors.md](errors.md) by `kriv/compiler/tools/gen_tables_v1.mjs`. Do not edit by hand.

Compile classes with a safe one-patch fix: 17. Compile classes with no safe one-patch repair: 61, each with a stored reason. v1 reuses the frozen v0 repair fixtures under [repairs/](../repairs/README.md) read-only. `kriv-v1 spec` prints the same list.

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
| `KRV-E107` | `{name} is reserved` | Reserved keywords (`from` is allowed as a field, parameter, local, binding, or literal or pattern field name), built-in type names, `min`, `max`, and stdlib namespaces cannot be declared; `main` is reserved for the entry function. |
| `KRV-E108` | `duplicate name {name}` | Parameters and imported names in one scope must be unique. |
| `KRV-E110` | `unknown type {type}` | The type is not built in, declared, or imported. The TypeScript names `number`, `string` and `boolean` are reported as KRV-E341 with a fix. |
| `KRV-E111` | `only T \| Null unions are allowed` | Kriv has nullable types; general unions must be named tagged unions. |
| `KRV-E112` | `{type} takes {n} type argument(s)` | `Map<V>` takes one type argument and `[T]` one element type. |
| `KRV-E113` | `duplicate field {field} in {type}` | Field names must be unique inside a struct or variant. |
| `KRV-E114` | `duplicate variant {variant} in {type}` | Variant names must be unique inside a union. |
| `KRV-E201` | `unknown capability {cap}` | The capability list is closed. Also covers function-type `needs` lists. |
| `KRV-E301` | `{name} has type {needed}, found {found}` | The value and the annotation disagree; no safe automatic conversion exists at this place. An `Int` argument for a `String` parameter is reported as KRV-E339 with a fix. |
| `KRV-E302` | `function returns {needed}, found {found}` | The returned value has the wrong type. |
| `KRV-E303` | `function can finish without returning {type}` | Every path of a function with a result type must end in `return` or `fail`; the return value needs the author. |
| `KRV-E304` | `return does not match the function result` | A function with a result needs `return expr`; a function without a result needs bare `return` or nothing. |
| `KRV-E305` | `condition must be Bool, found {found}` | No truthiness; write a comparison. |
| `KRV-E307` | `{type} has no member {name}` | The type has no such field or built-in method. A known TypeScript member name with a Kriv equivalent is reported as KRV-E337 with a fix. |
| `KRV-E309` | `{type} has no field {field}` | The struct or variant has no such field. |
| `KRV-E310` | `missing field {field} of {type}` | Every field must be given; the value needs the author. A missing field of type `T \| Null` is reported as KRV-E340 with a fix. |
| `KRV-E311` | `duplicate field {field} of {type}` | Remove one field; which value is intended is not known. |
| `KRV-E312` | `invalid variant {variant} for {type}` | The variant does not exist, belongs to another union, or needs/forbids a payload. |
| `KRV-E313` | `match is not exhaustive; missing {variants}` | Add the missing arms or `_`; the arm results need the author. |
| `KRV-E314` | `match arm has type {found}, expected {needed}` | All value arms of a match must have one type. |
| `KRV-E315` | `pattern does not match type {needed}` | The pattern's literal, variant or arity does not fit the matched value. |
| `KRV-E316` | `match block in value position` | A match used as a value needs expression arms; use a statement match or a helper function. |
| `KRV-E317` | `operator {op} cannot take {found}` | Operand types do not fit the operator; the right expression needs the author. |
| `KRV-E319` | `cannot compare {left} with {right}` | `==` and `!=` need matching types or `T \| Null` against `Null`; compare unions with `match`. |
| `KRV-E320` | `index must be Int, found {found}` | List and String indices are Int; check a nullable index first. |
| `KRV-E321` | `{found} is not indexable` | Only lists and Strings support `[i]`; Map uses `.get`. |
| `KRV-E322` | `{fn} takes {needed} argument(s), found {found}` | Add or remove arguments; defaults do not exist. `{fn}` is the callee source text, `function` for a lambda literal, or the `List.<helper>` path for a library helper. |
| `KRV-E323` | `argument {n} of {fn} has type {needed}, found {found}` | The argument type does not match the parameter; no safe conversion exists. An `Int` argument for a `String` parameter is reported as KRV-E339 with a fix. `{fn}` follows the KRV-E322 rule. |
| `KRV-E324` | `{found} is nullable here; {needed} is needed` | Check the value against `null` first (narrowing). |
| `KRV-E325` | `{name} has type {needed}, found {found}` | Assignment must keep the variable's type. |
| `KRV-E326` | `cannot assign to {target}` | Only names, struct fields and list elements are assignable; String is immutable. |
| `KRV-E327` | `cannot iterate over {found}` | `for` iterates a list or a range. |
| `KRV-E328` | `cannot infer type; add a type annotation` | Empty list and map literals have no element type. |
| `KRV-E329` | `duplicate map key {key}` | Remove or rename one key; which value is intended is not known. |
| `KRV-E330` | `{found} is not callable` | Only functions, function values, variants and stdlib functions can be called. |
| `KRV-E331` | `main must take no parameters and have no result` | The entry point has a fixed shape. |
| `KRV-E332` | `{member} is not available on {found}` | Built-in list helpers exist only for those element types; write the loop for others, or use `List.sort_by` for any element type with a comparator. |
| `KRV-E333` | `{keyword} is only allowed inside a loop` | There is no loop to break or continue. |
| `KRV-E334` | `{name} is not a struct` | Struct literals need a struct type; variants use `Type.Variant { ... }`. |
| `KRV-E335` | `duplicate binding {name} in pattern` | One pattern cannot bind the same name twice. |
| `KRV-E336` | `{kind} literal needs one type, found {first} and {second}` | All elements of a list literal and all values of a map literal must share one type; the right type or conversion needs the author. |
| `KRV-E349` | `?. needs a nullable base, found {found}` | Safe access needs a nullable base with an underlying value type. |
| `KRV-E350` | `?? needs a nullable left, found {found}` | Coalescing is only for nullable values. |
| `KRV-E351` | `?? right has type {found}, expected {needed}` | The right must fit `T \| Null`, with no conversion. |
| `KRV-E352` | `?: branch has type {found}, expected {needed}` | The branches need one type, with no conversion. |
| `KRV-E353` | `call needs a function, found {found}` | Only functions, function values, and stdlib methods can be called, and a value of another type is not callable. |
| `KRV-E354` | `cannot compare {found}; it contains a function` | Function values have no equality, and a type that contains a function type cannot be compared structurally. |
| `KRV-E401` | `test needs {cap}, which has no fake provider` | Test mode links only fake providers; `net` is real-only in v0. |
| `KRV-E402` | `fake.{fn} is only allowed in a test block` | Test setup does not exist at run time. |
| `KRV-E403` | `expect needs Bool, found {found}` | Write `expect actual == expected` or another Bool condition. |
| `KRV-E404` | `duplicate test name {name}` | Test names must be unique in a module. |
