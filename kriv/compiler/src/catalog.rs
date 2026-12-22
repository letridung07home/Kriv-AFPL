// Generated from kriv/spec/errors.md. This is the compiler error catalog.

pub struct ErrorMeta {
    pub code: &'static str,
    pub state: &'static str,
    pub template: &'static str,
    pub rule: &'static str,
}

pub const CATALOG: &[ErrorMeta] = &[
    ErrorMeta { code: "KRV-E001", state: "no-fix", template: "unexpected character {ch}", rule: "Not a Kriv token; rewrite the line." },
    ErrorMeta { code: "KRV-E002", state: "fix", template: "strings use double quotes", rule: "Replace the single-quoted literal with a double-quoted string: escape `\"` and unescape `\\'`. If the literal holds any escape other than `\\\" \\\\ \\n \\t \\r \\'`, it is reported as an invalid escape instead." },
    ErrorMeta { code: "KRV-E003", state: "no-fix", template: "unterminated string", rule: "Add the closing quote; the intended end is not known." },
    ErrorMeta { code: "KRV-E004", state: "no-fix", template: "invalid escape {esc}", rule: "Only those five escapes exist." },
    ErrorMeta { code: "KRV-E005", state: "no-fix", template: "integer literal out of range", rule: "Int is 64-bit signed." },
    ErrorMeta { code: "KRV-E006", state: "fix", template: "semicolons are not used", rule: "Replace `;` with a newline plus the indentation of the current line; delete it when only whitespace follows on the line." },
    ErrorMeta { code: "KRV-E007", state: "no-fix", template: "expected {needed}, found {found}", rule: "A structural edit is needed to match the grammar; the message names the expected form." },
    ErrorMeta { code: "KRV-E101", state: "no-fix", template: "{name} is not declared", rule: "The name is not a local, a top-level declaration, or an import." },
    ErrorMeta { code: "KRV-E102", state: "no-fix", template: "duplicate top-level name {name}", rule: "Top-level names must be unique in a module." },
    ErrorMeta { code: "KRV-E103", state: "fix", template: "{name} is used but not imported; it exists in {path}", rule: "Insert `{name}` in sorted order into the name list of the single import from `{path}`. Place: the import statement." },
    ErrorMeta { code: "KRV-E104", state: "no-fix", template: "cannot import {path}", rule: "The path must be relative, end in `.kriv`, and exist. A path that only misses `./` or `.kriv` and names an existing file is reported as KRV-E342 with a fix." },
    ErrorMeta { code: "KRV-E105", state: "no-fix", template: "{name} is not declared in {path}", rule: "The imported module has no such top-level name." },
    ErrorMeta { code: "KRV-E106", state: "no-fix", template: "import cycle: {chain}", rule: "Modules must form a DAG; restructure imports." },
    ErrorMeta { code: "KRV-E107", state: "no-fix", template: "{name} is reserved", rule: "Keywords, built-in type names, `min`, `max` and stdlib namespaces cannot be declared; `main` is reserved for the entry function." },
    ErrorMeta { code: "KRV-E108", state: "no-fix", template: "duplicate name {name}", rule: "Parameters and imported names in one scope must be unique." },
    ErrorMeta { code: "KRV-E109", state: "fix", template: "{path} is imported more than once", rule: "Merge the second import's names into the first import, sorted and without duplicates, and delete the second import line; both edits in one patch." },
    ErrorMeta { code: "KRV-E110", state: "no-fix", template: "unknown type {type}", rule: "The type is not built in, declared, or imported. The TypeScript names `number`, `string` and `boolean` are reported as KRV-E341 with a fix." },
    ErrorMeta { code: "KRV-E111", state: "no-fix", template: "only T | Null unions are allowed", rule: "Kriv has nullable types; general unions must be named tagged unions." },
    ErrorMeta { code: "KRV-E112", state: "no-fix", template: "{type} takes {n} type argument(s)", rule: "`Map<V>` takes one type argument and `[T]` one element type." },
    ErrorMeta { code: "KRV-E113", state: "no-fix", template: "duplicate field {field} in {type}", rule: "Field names must be unique inside a struct or variant." },
    ErrorMeta { code: "KRV-E114", state: "no-fix", template: "duplicate variant {variant} in {type}", rule: "Variant names must be unique inside a union." },
    ErrorMeta { code: "KRV-E201", state: "no-fix", template: "unknown capability {cap}", rule: "The capability list is closed." },
    ErrorMeta { code: "KRV-E202", state: "fix", template: "duplicate capability {cap}", rule: "Keep the first occurrence of each capability; delete every later occurrence together with the `, ` before it." },
    ErrorMeta { code: "KRV-E203", state: "fix", template: "capabilities must be in canonical order", rule: "Sort the capabilities: console, fs, http, net, random, time." },
    ErrorMeta { code: "KRV-E204", state: "fix", template: "{fn} calls {callee}, which needs {cap}. {fn} does not list it.", rule: "Place: the `needs` clause if present; otherwise the `{` of the function body. Roots are `main`, every `test` block, and every function with no caller in the project (in any module). One patch: for every function from the reported one up the call chain to each root that lacks `{cap}`, insert `{cap}` into its sorted `needs` list, or insert ` needs { {cap} }` before its `{` when it has no clause; the edit replaces the clause or the `{`. Callers in other modules are included. Report once, at the deepest function missing `{cap}` (closest to the direct call)." },
    ErrorMeta { code: "KRV-E205", state: "fix", template: "{fn} lists {cap}, but nothing in it needs {cap}.", rule: "Remove `{cap}` with one adjacent comma and its space (the preceding `, ` for the last item, the following `, ` otherwise); if the list becomes empty, delete the whole ` needs { ... }` clause together with the space before it." },
    ErrorMeta { code: "KRV-E301", state: "no-fix", template: "{name} has type {needed}, found {found}", rule: "The value and the annotation disagree; no safe automatic conversion exists at this place. An `Int` argument for a `String` parameter is reported as KRV-E339 with a fix." },
    ErrorMeta { code: "KRV-E302", state: "no-fix", template: "function returns {needed}, found {found}", rule: "The returned value has the wrong type." },
    ErrorMeta { code: "KRV-E303", state: "no-fix", template: "function can finish without returning {type}", rule: "Every path of a function with a result type must end in `return` or `fail`; the return value needs the author." },
    ErrorMeta { code: "KRV-E304", state: "no-fix", template: "return does not match the function result", rule: "A function with a result needs `return expr`; a function without a result needs bare `return` or nothing." },
    ErrorMeta { code: "KRV-E305", state: "no-fix", template: "condition must be Bool, found {found}", rule: "No truthiness; write a comparison." },
    ErrorMeta { code: "KRV-E306", state: "fix", template: "nullable condition must be Bool; add a null check", rule: "Replace the nullable condition expression with `expr != null`." },
    ErrorMeta { code: "KRV-E307", state: "no-fix", template: "{type} has no member {name}", rule: "The type has no such field or built-in method. A known TypeScript member name with a Kriv equivalent is reported as KRV-E337 with a fix." },
    ErrorMeta { code: "KRV-E308", state: "fix", template: ".length is not a Kriv member; use .len", rule: "Replace `.length` with `.len`; when an empty `()` follows, delete it too. With arguments the member is reported as an unknown member instead." },
    ErrorMeta { code: "KRV-E309", state: "no-fix", template: "{type} has no field {field}", rule: "The struct or variant has no such field." },
    ErrorMeta { code: "KRV-E310", state: "no-fix", template: "missing field {field} of {type}", rule: "Every field must be given; the value needs the author. A missing field of type `T | Null` is reported as KRV-E340 with a fix." },
    ErrorMeta { code: "KRV-E311", state: "no-fix", template: "duplicate field {field} of {type}", rule: "Remove one field; which value is intended is not known." },
    ErrorMeta { code: "KRV-E312", state: "no-fix", template: "invalid variant {variant} for {type}", rule: "The variant does not exist, belongs to another union, or needs/forbids a payload." },
    ErrorMeta { code: "KRV-E313", state: "no-fix", template: "match is not exhaustive; missing {variants}", rule: "Add the missing arms or `_`; the arm results need the author." },
    ErrorMeta { code: "KRV-E314", state: "no-fix", template: "match arm has type {found}, expected {needed}", rule: "All value arms of a match must have one type." },
    ErrorMeta { code: "KRV-E315", state: "no-fix", template: "pattern does not match type {needed}", rule: "The pattern's literal, variant or arity does not fit the matched value." },
    ErrorMeta { code: "KRV-E316", state: "no-fix", template: "match block in value position", rule: "A match used as a value needs expression arms; use a statement match or a helper function." },
    ErrorMeta { code: "KRV-E317", state: "no-fix", template: "operator {op} cannot take {found}", rule: "Operand types do not fit the operator; the right expression needs the author." },
    ErrorMeta { code: "KRV-E318", state: "fix", template: "+ needs two Ints or two Strings; wrap the Int operand with str.from_int", rule: "Place: first character of the `+` expression. One edit replaces `found` (the whole expression) with `needed`: the same expression with the Int operand wrapped in `str.from_int(...)`. In a chain of `+` operators, report only the outermost failing `+`; a nested failing `+` is reported on the next run after the patch is applied." },
    ErrorMeta { code: "KRV-E319", state: "no-fix", template: "cannot compare {left} with {right}", rule: "`==` and `!=` need matching types or `T | Null` against `Null`; compare unions with `match`." },
    ErrorMeta { code: "KRV-E320", state: "no-fix", template: "index must be Int, found {found}", rule: "List and String indices are Int; check a nullable index first." },
    ErrorMeta { code: "KRV-E321", state: "no-fix", template: "{found} is not indexable", rule: "Only lists and Strings support `[i]`; Map uses `.get`." },
    ErrorMeta { code: "KRV-E322", state: "no-fix", template: "{fn} takes {needed} argument(s), found {found}", rule: "Add or remove arguments; defaults do not exist." },
    ErrorMeta { code: "KRV-E323", state: "no-fix", template: "argument {n} of {fn} has type {needed}, found {found}", rule: "The argument type does not match the parameter; no safe conversion exists. An `Int` argument for a `String` parameter is reported as KRV-E339 with a fix." },
    ErrorMeta { code: "KRV-E324", state: "no-fix", template: "{found} is nullable here; {needed} is needed", rule: "Check the value against `null` first (narrowing)." },
    ErrorMeta { code: "KRV-E325", state: "no-fix", template: "{name} has type {needed}, found {found}", rule: "Assignment must keep the variable's type." },
    ErrorMeta { code: "KRV-E326", state: "no-fix", template: "cannot assign to {target}", rule: "Only names, struct fields and list elements are assignable; String is immutable." },
    ErrorMeta { code: "KRV-E327", state: "no-fix", template: "cannot iterate over {found}", rule: "`for` iterates a list or a range." },
    ErrorMeta { code: "KRV-E328", state: "no-fix", template: "cannot infer type; add a type annotation", rule: "Empty list and map literals have no element type." },
    ErrorMeta { code: "KRV-E329", state: "no-fix", template: "duplicate map key {key}", rule: "Remove or rename one key; which value is intended is not known." },
    ErrorMeta { code: "KRV-E330", state: "no-fix", template: "{found} is not callable", rule: "Only functions, variants and stdlib functions can be called." },
    ErrorMeta { code: "KRV-E331", state: "no-fix", template: "main must take no parameters and have no result", rule: "The entry point has a fixed shape." },
    ErrorMeta { code: "KRV-E332", state: "no-fix", template: "{member} is not available on {found}", rule: "Built-in list helpers exist only for those element types; write the loop for others." },
    ErrorMeta { code: "KRV-E333", state: "no-fix", template: "{keyword} is only allowed inside a loop", rule: "There is no loop to break or continue." },
    ErrorMeta { code: "KRV-E334", state: "no-fix", template: "{name} is not a struct", rule: "Struct literals need a struct type; variants use `Type.Variant { ... }`." },
    ErrorMeta { code: "KRV-E335", state: "no-fix", template: "duplicate binding {name} in pattern", rule: "One pattern cannot bind the same name twice." },
    ErrorMeta { code: "KRV-E336", state: "no-fix", template: "{kind} literal needs one type, found {first} and {second}", rule: "All elements of a list literal and all values of a map literal must share one type; the right type or conversion needs the author." },
    ErrorMeta { code: "KRV-E337", state: "fix", template: "{type} has no member {name}; use {needed}", rule: "Place: the member name. Replace `toUpperCase`, `toLowerCase`, `startsWith`, `endsWith`, `indexOf`, `includes` on `String` with `to_upper`, `to_lower`, `starts_with`, `ends_with`, `index_of`, `contains`; `size` on `Map` with `len` and delete an empty `()` after it; `delete` on `Map` with `remove`; `log` on `console` with `print`. A renamed call records needs and checks arguments like the Kriv member or `console.print` it becomes. Other unknown members stay KRV-E307." },
    ErrorMeta { code: "KRV-E338", state: "fix", template: ".len is a property; remove the ()", rule: "Replace `.len()` with `.len` when the call has no arguments. With arguments the member is reported as KRV-E307 instead." },
    ErrorMeta { code: "KRV-E339", state: "fix", template: "argument {n} of {fn} needs String, found Int; wrap it with str.from_int", rule: "Place: the argument expression. When the parameter type is `String` and the argument type is `Int`, replace the argument with `str.from_int(arg)`. Other argument mismatches stay KRV-E323." },
    ErrorMeta { code: "KRV-E340", state: "fix", template: "missing field {field} of {type}; add {field}: null", rule: "When the missing field has type `T | Null`, insert `{field}: null` right after the last field value (a trailing comma stays before the new field; comments and line breaks stay as written). Other missing fields stay KRV-E310; a literal span that does not close with `}` (for example because of a comment) is KRV-E310 no-fix." },
    ErrorMeta { code: "KRV-E341", state: "fix", template: "{type} is not a Kriv type; use {needed}", rule: "Place: the type name. Replace `number` with `Int`, `string` with `String`, `boolean` with `Bool`. Other unknown types stay KRV-E110." },
    ErrorMeta { code: "KRV-E342", state: "fix", template: "cannot import {path}; use {needed}", rule: "Place: the import path string. Add a missing `./` prefix and/or `.kriv` suffix when the corrected path names an existing file next to the importing file. Other invalid paths stay KRV-E104." },
    ErrorMeta { code: "KRV-E344", state: "no-fix", template: "Kriv uses for loops, not while", rule: "v0 has no `while` loop. Rewriting the condition and loop state with `for` needs the author's logic." },
    ErrorMeta { code: "KRV-E401", state: "no-fix", template: "test needs {cap}, which has no fake provider", rule: "Test mode links only fake providers; `net` is real-only in v0." },
    ErrorMeta { code: "KRV-E402", state: "no-fix", template: "fake.{fn} is only allowed in a test block", rule: "Test setup does not exist at run time." },
    ErrorMeta { code: "KRV-E403", state: "no-fix", template: "expect needs Bool, found {found}", rule: "Write `expect actual == expected` or another Bool condition." },
    ErrorMeta { code: "KRV-E404", state: "no-fix", template: "duplicate test name {name}", rule: "Test names must be unique in a module." },
    ErrorMeta { code: "KRV-R001", state: "no-fix", template: "`{message}` (from `fail expr`)", rule: "The message is the program's own." },
    ErrorMeta { code: "KRV-R002", state: "no-fix", template: "division by zero", rule: "The value needs a zero check." },
    ErrorMeta { code: "KRV-R003", state: "no-fix", template: "index out of range: {detail}", rule: "The index needs a bounds check." },
    ErrorMeta { code: "KRV-R004", state: "no-fix", template: "invalid argument to {fn}: {detail}", rule: "The argument needs a valid value." },
    ErrorMeta { code: "KRV-R005", state: "no-fix", template: "io error: {detail}", rule: "The path or filesystem state needs a change." },
    ErrorMeta { code: "KRV-R006", state: "no-fix", template: "http error: {detail}", rule: "The environment or URL needs a change." },
    ErrorMeta { code: "KRV-R007", state: "no-fix", template: "no fake route: {method} {url}", rule: "Register the route in the test." },
    ErrorMeta { code: "KRV-R008", state: "no-fix", template: "network error: {detail}", rule: "The network or address needs a change." },
    ErrorMeta { code: "KRV-R009", state: "no-fix", template: "cyclic value in equality", rule: "Compare selected fields instead." },
    ErrorMeta { code: "KRV-T001", state: "no-fix", template: "assertion failed", rule: "Wrong value; edit the logic that computes it." },
    ErrorMeta { code: "KRV-T002", state: "no-fix", template: "expected failure, none raised", rule: "The call must fail as the spec says." },
    ErrorMeta { code: "KRV-T003", state: "no-fix", template: "wrong failure message", rule: "The failure message must match the spec." },
    ErrorMeta { code: "KRV-T004", state: "no-fix", template: "unexpected runtime failure", rule: "Use `expect_fail` only when the spec requires a failure; otherwise fix the cause." },
    ErrorMeta { code: "KRV-T005", state: "no-fix", template: "test timed out", rule: "The code likely loops forever." },
    ErrorMeta { code: "KRV-T006", state: "no-fix", template: "test result changed on rerun", rule: "Determinism rule broken (real time, entropy, or order-dependent state)." },
];

pub fn meta(code: &str) -> &'static ErrorMeta {
    CATALOG
        .iter()
        .find(|m| m.code == code)
        .unwrap_or_else(|| panic!("unknown error code {}", code))
}

pub fn state(code: &str) -> &'static str {
    meta(code).state
}

pub fn template(code: &str) -> &'static str {
    meta(code).template
}
