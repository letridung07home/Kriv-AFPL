# G3 — generics, interfaces, and type aliases (archived)

- **Status:** archived
- **Archived:** 2027-01-01
- **Outcome:** done (set kept)
- **Replaced by:** None
- **Original location:** `docs/progress/patch-plan.md`

## Phase 2 result (2027-01-01)

The design review confirmed the set before the measurement: it found the implementation follows the locked spec delta for all forms, keeps the Kriv strengths (explicit Bool conditions with no truthiness, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, structured errors, one formatter), adds no form without a job, and confirms the v1-only budget change to 2,700 estimated tokens (v0 stays at 2,000). It found no blocking gap. Cost facts confirmed: reference 9,168 characters, 1,413 words, 2,697 estimated tokens of the 2,700 v1 budget (measured `cl100k_base` 2,659 and `o200k_base` 2,666); 6,621 hand-written lines added or changed, with 48 focused tests in `v1_generics.rs` plus the updated `v1.rs` baseline test; the 3-test example passes twice, is canonical, and is idempotent; seven no-fix rows (`KRV-E355`-`KRV-E361`) and the row updates; no v0 file changed versus pre-G3 commit `a039f6d`. The review's non-blocking notes (stale draft wording in `context.md`, `language-target.md`, and `GLOSSARY.md`; the omitted root `README.md` lines in the Phase 1 progress-log breakdown; and the ambiguous "printed expanded" wording in `kriv/spec/v1/reference.md`, which refers to diagnostic output and not formatter output) were fixed or recorded in the Phase 2 records.

The three pre-registered dev repeats then ran at the fixed setting in Kriv v1 mode with the full kept G1 plus G2 plus G3 set active, with report names `g3-generics-repeat1-kriv-hy4-flash-nothinking` through `g3-generics-repeat3-kriv-hy4-flash-nothinking` in `bench/results/g3/`.

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 72.0% (18/25) | 88.0% (22/25) | 48.0% (12/25) | 1.16 | 29 | 51.7% (15/29) | [repeat 1](../../../bench/results/g3/g3-generics-repeat1-kriv-hy4-flash-nothinking.md) |
| Repeat 2 | 68.0% (17/25) | 92.0% (23/25) | 56.0% (14/25) | 1.12 | 28 | 50.0% (14/28) | [repeat 2](../../../bench/results/g3/g3-generics-repeat2-kriv-hy4-flash-nothinking.md) |
| Repeat 3 | 68.0% (17/25) | 76.0% (19/25) | 56.0% (14/25) | 1.28 | 32 | 28.1% (9/32) | [repeat 3](../../../bench/results/g3/g3-generics-repeat3-kriv-hy4-flash-nothinking.md) |
| **Mean** | **69.3% (17.33/25)** | **85.3% (21.33/25)** | **53.3% (13.33/25)** | **1.19** | **29.7** | **42.7% (38/89)** | |
| Baseline (kept G2 Phase 2 mean) | 66.7% (16.67/25) | 80.0% (20.0/25) | 53.3% (13.33/25) | 1.23 | 30.7 | 39.1% (36/92) | [G2 Phase 2](../../progress/dev-results.md#g2-functions-and-closures-phase-2-2027-01-01) |
| Bar | — | mean ≥ 76.0% (19/25); each stable-pass failure needs a found cause and a fix | — | — | — | — | |

- **Growth gate:** exact spec delta (Phase 1); tests pass (48 focused tests plus updated `v1.rs`; `node check.mjs` passed all 16 checks before the runs); example program (3 tests, canonical, idempotent); cost fits (reference inside the 2,700-token v1 budget; 6,621 hand-written changed lines; seven new no-fix rows); design review confirmed; and no clear regression (mean final pass 85.3% is above the G2 baseline range 76.0-84.0% and meets the pass bar; every stable-pass failure has a found cause and a verified fix in [dev-results.md](../../progress/dev-results.md#g3-generics-interfaces-and-type-aliases-phase-2-2027-01-01)). All five stable-pass failure occurrences (`chess-move-validator` in repeats 1 and 3, `next-birthday` in all three) were solution-side bugs with verified fixes; no set or compiler change. The other failures (`json-patch-apply` in all three repeats, `eval-expr`, `mini-interpreter`, and `sql-select` in repeat 3) are on the four non-stable dev tasks.
- **Risk note:** `KRV-E350` is the top class cost (mean 7.34; 7.66 / 8.13 / 6.23) and appears in rounds before the stable failures. The G3 codes `KRV-E355`-`KRV-E361` did not appear in any run; no final solution declared an `interface` or a generic type or function. The mean final pass 85.3% is above the G2 mean 80.0%; repeat 3 is 76.0%, at the pass bar.
- **Decision:** keep the set. All forms stay in the v1 files with the 2,700-token v1 reference budget; set 3 is `kept` in [language-target.md](../../progress/language-target.md#target-features-in-order); the kept G3 Phase 2 mean is the current dev baseline; held-out v2 was not run and stays locked.
- **Records:** [dev-results.md](../../progress/dev-results.md#g3-generics-interfaces-and-type-aliases-phase-2-2027-01-01), [bench/results/README.md](../../../bench/results/README.md), [progress-log.md](../../progress/progress-log.md), [language-target.md](../../progress/language-target.md#target-features-in-order).

## Original plan text

# Active plan: G3 — generics, interfaces, and type aliases (growth, draft)

Status: Phase 1 done (2027-01-01); draft reviewed against the growth gate; Phase 2 (design review, dev measurement, and decision) next. An audit pass on 2027-01-01 closed the checking-contract, stable-pass, error-row, pointer, and baseline-refresh gaps recorded below. Growth track, set 3 in [language-target.md](../../progress/language-target.md#target-features-in-order): user generics, interfaces, and type aliases. This plan starts from the kept G1 core syntax set and kept G2 functions and closures set in the next-version (v1) files and does not reopen either set. All set work lands in the v1 files (`kriv/spec/v1/`, the `kriv-v1` binary, `bench/reference/kriv-v1.md`, new v1 tests and example); v0 stays frozen, and no task, note, or run file changes in Phase 0 or Phase 1. Phase 0 is docs-only.

## Why this set

- **Set 3 of the growth order.** Only the built-in `[T]` and `Map<V>` are generic today. There are no user generic types or functions, no interfaces, and no type aliases. Reusable data structures and algorithms need user generics; interfaces define module boundaries; type aliases name complex types. Sets 1 and 2 are kept, so the dependency on function types for interface fields is met.
- **One coherent design, not three unrelated additions.** Generic declarations and aliases share type parameters and type arguments; interfaces are field contracts on generic function type parameters, so calls through an interface and interface conformance are checked after type arguments are inferred. Everything monomorphizes to concrete C types and functions: there are no interface values, no dynamic dispatch, and no runtime type arguments. The generic instance cap keeps compile time and binary growth bounded.
- **Expressiveness first, then measured.** The v1 Phase 3 audit found no first-draft errors from translating TypeScript interface parameters to `needs` capabilities ([dev-results.md](../../progress/dev-results.md#v1-phase-3-adaptation-audit-2026-12-25)). This set closes language gaps and unlocks Set 5's generic result type. The dev measurement checks for a clear regression against the kept G2 baseline and does not demand a gain.
- **Risks to close.** Monomorphization can grow without a bound, so the plan caps instantiations (`KRV-E360`); alias resolution can cycle, so cycles are `KRV-E357`; interfaces could drift into dynamic dispatch, so the plan makes them bounds only; generic bodies could use operations an opaque type parameter cannot support, so the plan names the allowed uses and exact errors.

## Set forms

1. **User generics:** generic struct and union declarations (`type Box<T> = { value: T }`, `type Maybe<T> = Some(T) | None`), generic type aliases, generic interfaces, and generic functions (`fn id<T>(x: T) -> T`). Type arguments are nominal and inferred for generic functions; each distinct generic type and function instantiation is monomorphized.
2. **Interfaces:** `interface Name[<T, ...>] { field: Type, ... }` declares a structural field contract. An interface is usable only as one bound on a generic function type parameter (`T: I`); a concrete struct fits when it has every interface field at a fitting type. Bound fields are readable, and function-typed fields are callable, with `needs` from the function type.
3. **Type aliases:** `type Name[<T, ...>] = Type` gives a transparent name to any type (including generic types, function types, and nullable types). Aliases expand everywhere, including struct-literal, variant-literal, and pattern type names; their cycles are rejected.

The set is scoped, tested, and judged as one unit. Do not split it into single forms.

## Spec delta

The rules below are the exact delta on top of the kept G1 plus G2 v1 spec. They use the current v1 reference, catalog, and stdlib as the base. A rule change needs an update to this plan before code.

### 1. Type parameters, generic declarations, and type arguments

- **Grammar:**
  - Type parameters: `< T { , T } >` directly after the declaration name of a generic `type`, `interface`, or `fn`; a generic function type parameter may carry one interface bound: `< T [ : Interface [ < type { , type } > ] ] { , T [ : Interface [ < type { , type } > ] ] } >`. The list is non-empty, comma-separated, and has no trailing comma. Generic `type`, alias, and `interface` declarations take no bounds: a `:` in those parameter lists is a syntax error (`KRV-E007`), not a bound. A generic parameter list is not allowed on `main` (`KRV-E331`).
  - Type arguments: a named type may take `< type { , type } >`; `Map<V>` keeps its one-argument form, and `[T]` keeps its element form. Type arguments may name type parameters in scope, generic types, aliases, and non-generic types. Type arguments are nominal and have no variance (`Box<Int>` does not fit `Box<Int | Null>`, and the reverse also fails). Type arguments are never interface names (`KRV-E356`).
  - Generic declarations: `type Name<T, ...> = { field: Type, ... }` (struct), `type Name<T, ...> = Variant ... | Variant ...` (union), `type Name<T, ...> = Type` (alias), `interface Name<T, ...> { field: Type, ... }`, and `fn name<T, ...>(p: Type, ...) -> Type ...`.
  - A `type` RHS of the form `T | Null` where `T` is exactly one type with no other top-level `|` is a nullable alias, not a union declaration; any other top-level `|` declares a union. Examples: `type Maybe<T> = T | Null` is an alias; `type Maybe<T> = Some(T) | None` is a union; `type Side = White | Black` is a union; `type Alias = Side` is an alias; `type Res<T> = Ok(T) | Err(String)` is a union; `type Header = String | Null` is a nullable alias; `type Bad = A | B` declares a union with variants `A` and `B`, not an alias. Any top-level `|` other than the single nullable form declares a union; general unions are still not types outside a `type` declaration (`KRV-E111`).
- **Type parameter rules:**
  - Type parameter names are local type names in the declaration's parameter list, field types, alias RHS, bounds, function parameter and result types, and function body. They shadow top-level user type names inside that declaration.
  - A type parameter name must not be a reserved built-in type name or other reserved name (`KRV-E107`), and duplicate names in one parameter list are `KRV-E108`. A type parameter may be unused in its declaration. A type parameter takes no type arguments; `T<Int>` is `KRV-E112`.
  - Using a type parameter outside its declaration is an unknown type (`KRV-E110`) unless a top-level type with that name is in scope.
- **Generic type identity and recursion:**
  - A generic type instance is identified by its declaration and its concrete type argument tuple. Different tuples are distinct nominal types; equal tuples are the same type. Generic structs and unions are nominal like non-generic structs and unions.
  - Recursive generic types are allowed when recursion reaches the same instance: `type Node<T> = { value: T, next: Node<T> | Null }`. Instantiation is memoized by declaration plus concrete type arguments, so `Node<Int>` refers to one instance.
  - Each generic type declaration (struct or union) and each generic function declaration may have at most 64 distinct concrete instantiations. Exceeding the cap reports `KRV-E360` at the declaration name; this catches polymorphic recursion such as `type Loop<T> = { next: Loop<[T]> }` and generic functions that call themselves with ever-larger type arguments. Generic aliases and interfaces emit no code and are not counted toward the cap; alias cycles are caught by `KRV-E357`. The checker detects the cap before codegen; it does not emit code for an over-limit program.
- **Arity and errors:**
  - A generic type, alias, interface, or type parameter used without required type arguments, with too few or too many arguments, or with arguments when it is non-generic reports `KRV-E112` with found = the written type form and needed = the correct arity (`Name<...>` or `Name`). The row now covers the built-in `Map<V>` and all user generic declarations.
  - Duplicate field names in a structure or interface report `KRV-E113`; duplicate union variant names report `KRV-E114`; unknown type names report `KRV-E110`; general unions remain `KRV-E111`.
- **Generic literals and patterns:**
  - Generic struct literal: `Box<Int> { value: 1 }`; the type name may be a generic struct declaration or an alias to a struct type. Generic union variants: `Maybe<Int>.Some(1)`, `Maybe<Int>.None`, and named payload forms `Maybe<Int>.Some { value: 1 }` if the variant is a named-payload variant. Type arguments are required on generic declarations and forbidden on non-generic declarations (`KRV-E112`). `Box { value: 1 }` for a generic declaration is missing type arguments (`KRV-E112`); `Point<Int> { ... }` on a non-generic struct is `KRV-E112`.
  - Alias qualifiers work in literal and variant positions: with `type IntBox = Box<Int>` and `type MaybeInt = Maybe<Int>`, `IntBox { value: 4 }` and `MaybeInt.Some(7)` resolve through the alias. Generic alias declarations take type arguments in the same way (`PairAlias<Int> { ... }`).
  - Pattern type names take no type arguments: after `match` on a value of type `Maybe<Int>`, write `Maybe.Some(v)` and `Maybe.None`; the checker resolves the union declaration (or alias to it) against the scrutinee type and substitutes the scrutinee's type arguments into payload patterns. Writing `Maybe<Int>.Some(v)` in a pattern is a syntax error (`KRV-E007`). A pattern type name that does not match the scrutinee's union declaration, or payload patterns whose types do not fit, reports `KRV-E315`; an unknown type name is `KRV-E110`; an interface name is `KRV-E356`.
  - Parser disambiguation: after a bare name in expression position, `<` starts generic type arguments only when the complete `<...,>` list is followed by `{` (struct literal) or `.` (variant); otherwise `<` remains the comparison operator. Thus `a < b`, `a < b > c`, and `f(a < b)` keep their current meaning and evaluation order.
- **Equality and functions:** concrete generic instances follow the normal structural rules. `Box<Int> == Box<Int>` is allowed; an instance whose substituted fields or payloads contain a function type is `KRV-E354`; nullable generic instances compare under the normal nullable rule. Type parameters are covered in section 4.

### 2. Type aliases

- **Grammar and disambiguation:** `type Name[<T, ...>] = Type` declares an alias when the RHS is a single type or the nullable form `T | Null` specified in section 1. `type` declarations that start with `{` remain struct declarations, and RHS forms with other top-level `|` remain union declarations. An alias may name any type except an interface (`KRV-E356`): built-ins, structs, unions, lists, maps, function types (including `needs`), nullable types, generic instances, and other aliases.
- **Transparency:** an alias adds no nominal type and no runtime value. During checking, an alias expands to its underlying type: `type UserId = Int` fits and compares exactly like `Int`; `type FormatterFn = fn(Int) -> String` fits a field or parameter of type `fn(Int) -> String`; `type Table<T> = Map<[T]>` makes `Table<Int>` identical to `Map<[Int]>`. Aliases work in every type position, in `type`/`interface` field types, in generic arguments and bounds, and in struct-literal, variant-literal, and pattern type names.
- **Generic aliases:** `type PairOf<T> = [T]` and `type Boxed<T> = Box<T>` take type parameters and are expanded with their type arguments at every use. Aliases take their full argument list; partial application and higher-kinded aliases are out of scope. Wrong arity is `KRV-E112`. Unused alias type parameters are allowed.
- **Cycles:** direct and mutual alias cycles, including cycles across modules and cycles through generic arguments, report `KRV-E357` with found = the cycle chain (`<module display path>.<name> -> ... -> <module display path>.<name>`, repeating the first name at the end) and needed = `acyclic aliases`. A cycle is detected before expansion reaches codegen; no runtime code is emitted for a cyclic program. Struct and union recursion stays legal and is not an alias cycle.
- **Type text and formatter:** diagnostics print resolved types: aliases are expanded in `found` and `needed` text (`let x: UserId = "a"` reports needed `Int`, found `String`), and generic instances print canonically (`Box<Int>`, `Map<Box<[Int]>>`, `Maybe<fn(Int) -> Int>`). `kriv-v1 spec` prints the reference, stdlib, and catalog as usual; it does not print a program's resolved types. Formatter output keeps the alias spelling written in types, literals, and patterns; it never expands or renames aliases.
- **Top-level names and imports:** alias names are top-level names in the same namespace as types, interfaces, and functions. They follow the reserved-name rules (`KRV-E107`), duplicate top-level names (`KRV-E102`), import rules (`KRV-E103`, `KRV-E105`, `KRV-E108`), and cross-module resolution. Importing an alias imports the name; the alias resolves with its declaration's type parameters and underlying types.

### 3. Interfaces and bounds

- **Keyword and grammar:** add `interface` to the v1 keyword list (v1 only; v0 stays unchanged). `interface Name[<T, ...>] { field: Type, ... }` is a top-level declaration with at least one field, each field `name: Type` and comma-separated. Field names are unique (`KRV-E113`); type parameters follow section 1 (`KRV-E107`, `KRV-E108`, `KRV-E112`); interface names follow top-level name and import rules; `from` is allowed as an interface field name and in field access through a bound, as it is for struct fields. Interface fields may name any type except an interface name (`KRV-E356`), including data types, generic types, aliases, nullable types, and function types with `needs`.
- **Bounds:** a generic function type parameter may take one bound `T: I` or `T: I<type, ...>` where `I` is a declared interface name (local or imported) with matching arity (`KRV-E112`). Type arguments in a bound may name type parameters in scope. A second bound on the same parameter, an absent bound after `:`, or a bound expression with `+` or another separator is `KRV-E007`. A bound name that is not an interface reports `KRV-E361`; an undeclared bound name reports `KRV-E110`. Bounds are allowed only on generic function type parameters: generic types, aliases, and interfaces take no bounds, and `main` is not generic (`KRV-E331`).
- **Interfaces are not runtime types:** an interface name in any type position (annotation, parameter, result, field, alias RHS, list/map element, type argument, `?`/`??`/`?:` context, or generic type argument) reports `KRV-E356` with found = the interface name or interface type form and needed = `a type`. Interfaces have no values, no literals, no constructor, no fields at runtime, and no equality or ordering. A bare interface name used as a value or callee reports `KRV-E330`; an interface name as a struct-literal type (`I { ... }`) reports `KRV-E356` (not `KRV-E334`). There is no `implements` clause, no interface inheritance, no default fields, no methods beyond function-typed fields, and no dynamic dispatch.
- **Conformance:** at each concrete instantiation of a generic function (calls and generic function values), after type arguments are inferred and substituted, every bound is checked. A concrete type `A` fits interface `I<Args>` when, after alias expansion, `A` is a struct type (including a generic struct instance, a built-in struct type, or a struct reached through an alias) and for every field `f: F` of `I` with `Args` substituted, `A` has a field named `f` whose type fits `F` under the normal fitting rules (for function fields, the found needs must be a subset of the interface field's needs). Extra fields on `A` are allowed, field order is irrelevant, and `A` need not declare conformance. Scalars, lists, maps, nullable types, function types, unions, and interface names do not satisfy a bound. Failure reports `KRV-E358` with found = the concrete or symbolic type text (section 4) and needed = the interface bound text (`I` or `I<Args>`); place is the callee name of the generic call or the generic function-name expression of the value; independent bound failures each report once at that use.
- **Bound use inside a generic body:** for a parameter `T` bounded by `I`, field access `x.f` on `x: T` reads interface field `f` and yields its type after substituting the bound's type arguments and the generic function's type parameters. If `f` has a non-nullable function type, `x.f(args)` is a function-field call with the normal argument checks (`KRV-E322`, `KRV-E323`, `KRV-E339`) and needs recorded from the function type at the call site, exactly like other function values. A non-function field call reports `KRV-E353`. A nullable function field is not directly callable: `x.f(args)` reports `KRV-E353` with the nullable field type as found; copy it to a local and narrow the local before calling. `?.` follows the existing nullable-receiver rule (a bound `x: T` is not nullable; `x?.f` is `KRV-E349`). A bound field is read-only for direct assignment: `x.f = value` reports `KRV-E326` with found = `x.f` and needed = `assignable name, field or list element`. Reads yield a normal value, so mutating through the read value (`x.f.g = value` when `g` is a field of the field's struct type, or `x.f[0] = value` for a list field) follows the value's normal mutability rules. An unknown bound field reports `KRV-E307`. A bound does not allow equality, operators, indexing, iteration, calls, or fields not declared by the bound.
- **Unbounded parameters:** a type parameter with no bound exposes no fields or methods. `x.f` reports `KRV-E307`; `x[i]` for `x: T` reports `KRV-E321`; `for y in x` reports `KRV-E327`; `x(args)` reports `KRV-E353`; conditions report `KRV-E305`; literal or variant patterns on `T` report `KRV-E315`; arithmetic, ordering, and unary operators report `KRV-E317`; equality follows section 4 (`KRV-E355`). Type-preserving uses stay allowed: bindings and assignment of `T` values, parameters and returns, passing `T` to fitting parameters, lists/maps of `T`, user generic types containing `T`, fields of known generic structs whose type is `T` or another known field type, `match` with binding/wildcard arms, `fail`, and calling function values whose types fit. Allocating a `[T]` or `Box<T>` and reading its known fields does not inspect `T`.

### 4. Generic functions, inference, and opaque type parameters

- **Declaration and calls:** `fn name<T: I, U>(p: T, ...) -> R [needs { caps }] { body }` declares a generic function. Parameter and result types, the body, and interface bound arguments may use the type parameters; value parameter names still follow `KRV-E108`. Generic functions are top-level like other named functions. A generic function call uses normal named-call syntax with no type arguments; the checker infers a concrete type argument for each type parameter, substitutes them, checks bounds, and records the instantiation. Argument count and argument type errors remain `KRV-E322`, `KRV-E323`, and `KRV-E339`, with the declared parameter type after substituting the type arguments inferred so far. Calling a generic function never performs runtime type work.
- **Inference:** walk arguments left to right once; do not revisit earlier arguments. Infer type arguments by matching each declared parameter type pattern (with type arguments already inferred substituted) against the argument's type:
  - Type parameters bind to concrete types, including through `[T]`, `Map<T>`, nullable `T | Null`, function types `fn(T) -> U`, user generic types `Box<T>`, and type aliases (which are expanded first). A bare parameter `T` accepts an argument of type `Null` and binds `T = Null`. For a nullable parameter `P | Null` where `P` still contains unbound type parameters and the argument has type `Null`, the `Null` argument does not bind those parameters (it fits any `P`); later arguments may bind them, and if they remain unbound at the end the call reports `KRV-E359`. A nullable argument `U | Null` matched against `P | Null` binds the parameters of `P` to the argument's underlying type `U` (which may be the caller's type parameter).
  - Once a type parameter is bound, later parameter types use the concrete type for expected-type checking: `fn pair<T>(a: T, b: T) -> T` called as `pair(1, "x")` binds `T = Int` from argument 1 and reports `KRV-E323` at argument 2 (argument 2 of pair has type Int, found String). A later argument whose type is an empty list or map literal uses the expected parameter type when all its type parameters are already bound; otherwise the existing `KRV-E328` rule applies.
  - When a parameter type still contains an unbound type parameter, check a non-generic argument without an expected type, match the argument type against the parameter pattern to bind the type parameters, and report the normal type-mismatch code of the argument position when the pattern does not match (`KRV-E323` with found/needed canonical type text). A lambda argument has its explicit parameter and result types from G2, so its type can bind callback type parameters. A bare generic function argument needs a concrete expected function type after substituting type arguments inferred from earlier arguments; if the parameter type still contains an unbound type parameter, it reports `KRV-E359` at that argument (for example `apply_twice(id, 1)` does not infer from `id`).
  - After all arguments, any type parameter that is still unbound reports `KRV-E359` at the call with found = the parameter name and needed = `a typed argument or expected function type`. Type parameters that appear only in a bound or only in the result type are not inferred unless the expected function type (for a value) supplies them; they do not add constraint solving beyond parameter matching.
  - Inference uses types, not runtime values; no argument is evaluated twice, and no type argument expression exists to evaluate.
- **Generic function values:** a bare generic function name may be used as a value only when an expected function type is present (`let f: fn(Int) -> Int = id`, passing `apply_twice` to a parameter of type `fn(fn(Int) -> Int, Int) -> Int`). Match the expected function type's parameter and result types against the generic declaration's parameter and result types to bind type parameters, then check bounds; unresolved type parameters are `KRV-E359` at the function-name expression, a type mismatch in the expected type reports the normal code of the position (`KRV-E301`, `KRV-E302`, `KRV-E323`, `KRV-E325`), and a bound failure is `KRV-E358` at the function-name expression. Without an expected type, a generic function value reports `KRV-E359`. Inside a generic body, the expected function type may contain the body's type parameters (for example `let f: fn(T) -> T = id` with outer type parameter `T`); the value then instantiates with those symbolic type arguments and records the corresponding instantiation template (`id<T>`). A generic function value becomes a concrete function value of the instantiation and has that function's declared needs.
- **Needs:** a generic function's declared `needs` applies to every monomorphized copy. Calls to a generic function record call edges to the generic declaration, so `KRV-E204` adds a capability to the generic function's declaration and up the call chain once, and `KRV-E205` removes unused listed capabilities from the declaration as usual. Calls through function-typed bound fields record the capabilities in the interface field's function type in the generic body; a generic function that only creates, passes, or returns a function value does not gain its capabilities. A test root still rejects `net` with `KRV-E401`, including through a generic function value or bound field.
- **Opaque type parameters and errors:** inside a generic body, a type parameter `T` is opaque. Only the type-preserving uses in section 3 and fields of known generic structs are allowed. Equality of matching types, or a nullable type against `Null`, keeps its normal rule: comparing a nullable value with `null` stays allowed even when its underlying type contains a type parameter (needed for null checks and narrowing). Other `==`/`!=` between two values whose matching type contains an unbound type parameter (bare `T`, `[T]`, `Box<T>`, `fn(T) -> Int`, nullable `T | Null` against another `T | Null`, and similar) report `KRV-E355` at the `==`/`!=` expression with found = the operand type and needed = `a type without type parameters`; operand type mismatch still reports `KRV-E319` first, and `KRV-E354` applies only when both operand types match and no type parameter remains (at concrete instantiation or for concrete fields). `KRV-E355` has precedence over `KRV-E354` when a type contains both a type parameter and a function type. Comparing a concrete generic nullable instance such as `Box<Int> | Null` with `Null` is allowed; comparing it with another `Box<Int> | Null` follows the normal structural rule. Other unsupported operations keep the existing error codes named in section 3. A generic function may call itself when the concrete instantiation graph repeats an instance; polymorphic recursion that keeps producing new instances stops at the cap (`KRV-E360`).
- **Generic function body checking:** each generic function declaration is checked once with symbolic type parameters. Calls inside the body to other generic functions infer type arguments that may contain the caller's type parameters and record an instantiation template (`fn outer<T>(x: T) -> Box<T> { return wrap(x) }` records `wrap<T>`; `outer<Int>` then instantiates `wrap<Int>`). Generic function values in the body with expected symbolic function types record templates the same way (`id<T>`).
  - **Symbolic bound checks:** every bound requirement at a call or generic function value in the body is checked with the current substitution, which may contain caller type parameters. Symbolic conformance is structural: a type parameter `T` satisfies a required bound `J` when its declared bound `I` is the same interface with equal type arguments or when `I` has every field of `J` at a fitting type after substituting type arguments (interface-to-interface fit); a type parameter with no bound or an insufficient bound fails. A generic struct instance satisfies a bound structurally when its substituted fields fit; a scalar, list, map, nullable type, function type, or union fails. If the requirement fits symbolically, the template is recorded and the corresponding concrete instantiations later check their own bounds; if it already fails symbolically, the checker reports `KRV-E358` at that use with found = the symbolic type text and needed = the bound text. Do not defer a failure that the declared bounds already decide. Place: the callee name span for a call or the generic function-name span for a value.
  - **Concrete closure and cap:** for every concrete root use (a non-generic function body, `main`, a test, or a concrete function value), the checker collects the transitive instantiation closure, detects cycles that repeat the same tuple without emitting a second instance, and applies the 64-instance cap per generic type and generic function declaration. `main` stays non-generic; a generic `main` declaration reports `KRV-E331` (template `main must take no type parameters, parameters, or result`, found→needed `main header` → `fn main()`, state unchanged), and `main` is not instantiated.

### 5. Evaluation, monomorphization, and runtime rules

- **Evaluation order:** type arguments are compile-time only. A direct generic call evaluates its arguments left to right once, like a named call. A generic function value call evaluates the callee expression once first, then its arguments left to right, like any function-value call. Generic struct literals evaluate field expressions once in written order (the existing struct-literal order); generic union payload expressions evaluate once in the existing variant order; pattern matching runs in arm order and tests the same union variant. Creating a generic function value has no side effect. `fail` and runtime failures propagate exactly as in the monomorphized concrete code.
- **Codegen:** for every concrete type instance, emit one C struct or union definition with substituted field and variant payload types; for every concrete function instance, emit one C function with substituted parameter, result, local, field, and lambda types. Use deterministic names derived from the declaration and concrete type arguments (module-qualified, stable across runs and file order; no collisions with user names). Emit each instance once across all modules. Generic alias names and interface bounds emit no code. Generic struct/union values use the existing ref-counted heap ABI; generic function values use the existing function-value ABI; no runtime type information, vtable, boxing for generics, or dynamic dispatch is added.
- **Runtime:** no new runtime value kind is needed. `kriv/runtime` changes only if a shared helper signature needs a concrete-type adjustment while implementing the set; no interface value, generic tag, or type descriptor is added.
- **Needs and roots:** instantiated generic functions have the declaration's capabilities; capability checking and fixes remain on declarations, so all copies share one declaration and one fix. No capability is needed to instantiate a type or function, to create a generic value, or to check a bound.

### 6. Formatter, keywords, catalog, reference, and budget changes

- **Formatter:** print generic parameter lists as `<T, U: I>` with no spaces inside `<`/`>`, comma plus space between parameters, and `: ` before a bound; print type arguments as `Name<A, B>` with no spaces inside the brackets; print generic struct literals as `Box<Int> { value: 1 }`; print generic variant literals as `Maybe<Int>.Some(1)` and `Maybe<Int>.None`; print patterns without type arguments as `Maybe.Some(v)`. Print alias declarations as `type Name<T> = Type` on one line; print struct and union declarations with optional type parameters on one line; print interface declarations on one line as `interface Name<T> { f: T, g: fn(Int) -> Int }`. Keep existing spacing, comments, blank-line, trailing-comma, and no-wrap rules. Do not expand or rename aliases. Formatting twice is identical.
- **Keyword list:** add `interface` to the v1 keyword list only, after `type`. The v1 lexer treats `interface` as a keyword only when v1 mode is enabled; v0 keeps `interface` as an ordinary identifier. No other keyword or token changes; `<`, `>`, `:`, and `|` already exist in the v1 lexer.
- **Reference and budget:** the v1 reference replacement is the full draft at the end of this plan ("Reference draft (full v1 reference with G3)"). It changes the keyword line; the Types section (generic parameters, aliases, interfaces, arity and type-parameter errors); the declarations paragraph (generic literals and patterns, alias expansion, memoized instantiation, 64-instance cap); Memory (monomorphization and no runtime form for aliases/bounds); Functions and needs (generic functions, inference, bounds, opaque type parameters, generic values); and Formatter (generic lists and pattern type arguments). Measured including the final newline: **9,168 characters, 1,413 words, estimated 2,697 tokens** by `ceil(chars / 3.4)`; the kept G2 reference measures 7,643 characters, 1,183 words, estimated 2,248 tokens. Delta: **+1,525 characters, +230 words, +449 estimated tokens**. Current v1 reference size and gate headroom are in [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md).
- **Token gate change (v1 only):** raise the v1 reference budget from 2,250 to **2,700 estimated tokens** (maximum 9,180 characters); keep the 1,500-word limit. The draft fits with 12 characters and 3 estimated tokens to spare. Reason: the set needs 1,525 more characters to state three related forms and their exact limits; fitting the old 2,250 budget would need cutting about 1,518 characters (about 16.6%) from the draft, which would drop or blur rules. The cap is a v1-only constant; the v0 gate stays at 2,000. Phase 1 changes `V1_TOKEN_BUDGET = 2700` in [kriv/spec/v1/spec_sources.mjs](../../../kriv/spec/v1/spec_sources.mjs), the `v1 reference budget` check and label in [kriv/spec/v1/verify.mjs](../../../kriv/spec/v1/verify.mjs), the ledger display in `displayV1Ledger`, and the v1 budget sentence in [kriv/spec/v1/README.md](../../../kriv/spec/v1/README.md); v0 `spec_sources.mjs`, `verify.mjs`, and README do not change. If set 3 is rejected, Phase 2 reverts the budget constant, check, and label to 2,250 with the rest of the set.
- **Stdlib:** no change. [kriv/spec/v1/stdlib.md](../../../kriv/spec/v1/stdlib.md) stays the G2 v1 stdlib with its title and four helper lines; v0 stdlib stays frozen. The stdlib check in `kriv/spec/v1/verify.mjs` does not change.
- **Error catalog:** [kriv/spec/v1/errors.md](../../../kriv/spec/v1/errors.md) gets seven no-fix rows after `KRV-E354` (no number reuse; `KRV-E343`-`KRV-E348` stay absent):
  - `KRV-E355`: message `cannot compare {found}; it contains a type parameter`; found: operand type; needed: `a type without type parameters`; place: the `==`/`!=` expression; state `no-fix`; reason: equality needs a concrete type without type parameters; only `null` checks are allowed on a nullable type parameter; instantiate for other comparisons.
  - `KRV-E356`: message `{found} is an interface, not a type`; found: the interface name with any written type arguments at the error place (`I`, or `I<Int>` for a written interface type; inside `Box<I>` the error place is the argument `I`); needed: `a type`; place: that interface type form, or the struct-literal type name for `I { ... }`; state `no-fix`; reason: interfaces are field contracts usable only as generic function type-parameter bounds, not values or runtime types.
  - `KRV-E357`: message `type alias cycle: {chain}`; found: cycle chain `<module>.<name> -> ... -> <module>.<name>`; needed: `acyclic aliases`; place: the alias declaration name; state `no-fix`; reason: alias expansion must end at a concrete type; break the cycle.
  - `KRV-E358`: message `type {found} does not implement {needed}`; found: the concrete type at a concrete use, or the symbolic type text containing caller type parameters at a generic-body check; needed: interface bound text (`I` or `I<Args>`); place: the callee name span for a generic call, or the generic function-name span for a generic value; state `no-fix`; reason: a bound requires a struct with every interface field at a fitting type; add missing fields or fix field types; at a symbolic check, a type parameter satisfies the bound only through a same-or-fitting declared interface bound, or a substituted generic struct field set.
  - `KRV-E359`: message `cannot infer type parameter {name}`; found: type parameter name; needed: `a typed argument or expected function type`; place: the call expression for a call, or the function-name span for a value; state `no-fix`; reason: no argument or expected type fixes this parameter, and explicit type arguments do not exist in this set.
  - `KRV-E360`: message `generic instantiation limit exceeded for {name}`; found: declaration name; needed: `at most 64 distinct instantiations`; place: the declaration name of the over-limit generic type or function; state `no-fix`; reason: each distinct generic type or function instance expands at codegen; generic type and function declarations may have at most 64 concrete instances; aliases and interface bounds emit no code and are not counted; remove polymorphic recursion or use a non-generic helper.
  - `KRV-E361`: message `bound must be an interface, found {found}`; found: bound name; needed: `declared interface`; place: the bound name; state `no-fix`; reason: only interface names can constrain a generic function type parameter; use an interface declaration.
  - `KRV-E112` (row update): the template `{type} takes {n} type argument(s)` stays; `{type}` is the named declaration, built-in, or type parameter without arguments; `{n}` is the required count (`1` for `Map<V>`, `0` for non-generic names and type parameters); found is the whole written type form; needed is the declared arity form (`Map<V>`, `Box<T>`, `Pair<A, B>`) or the plain name for a zero-parameter or non-generic name (`Point`, `T`); place is the whole written type form. Covers `Map<V>`, user generic types, aliases, interfaces, generic parameters, missing or extra arguments, arguments on non-generic names, and arguments on type parameters.
  - `KRV-E326` (row update): template and state stay; found is the whole assignment target (`x.f`); needed becomes `assignable name, field or list element`; the reason notes String is immutable and a field read through an interface bound is read-only (direct assignment `x.f = value` is `KRV-E326`; mutating through the read value follows the value's rules).
  - `KRV-E331` (row update): template becomes `main must take no type parameters, parameters, or result`; found→needed stays `main header` → `fn main()`; state stays `no-fix`; the reason notes the entry point takes no type parameters, parameters, or result.
  - Row text updates (templates and states unchanged except where named above): `KRV-E103` covers aliases and interfaces in the imported-name list; `KRV-E107` notes type parameters may not use reserved built-in names and interfaces follow top-level reserved-name rules; `KRV-E108` covers duplicate type parameters; `KRV-E110` notes type parameters are scoped to their declaration and unknown bound names are `KRV-E110` while non-interface bound names are `KRV-E361`; `KRV-E113` covers interface fields; `KRV-E307` notes an unbounded type parameter has no members and a bound exposes only its interface fields; `KRV-E315` notes generic union pattern type names resolve from the scrutinee and type arguments in patterns are `KRV-E007`; `KRV-E317` covers operators on bare or parameter-containing types; `KRV-E319` applies before `KRV-E354`/`KRV-E355` for mismatched operand types; `KRV-E321`, `KRV-E327`, and `KRV-E330` note bare type parameters and bare interface/type names in value positions; `KRV-E334` notes alias expansion in struct-literal type names and that an interface name as a struct-literal type is `KRV-E356` rather than `KRV-E334`; `KRV-E353` covers calls on bare type parameters and nullable function fields; `KRV-E354` applies only when no type parameter remains.
  - No new fix class, no repair fixture, and no retired code reuse. `gen_tables_v1.mjs` writes the generated v1 files; `kriv/spec/v1/verify.mjs` passes.
- **Generated files and sync:** `gen_tables_v1.mjs` writes `catalog_v1.rs`, `stdlib_v1.rs` (rewritten with unchanged content; no new stdlib), `kriv/spec/v1/no-fix.md`, and `kriv/spec/v1/counts.md`. `bench/reference/kriv-v1.md` is synced to the v1 reference plus the v1 stdlib. v0 generated files (`catalog.rs`, `stdlib.rs`, v0 no-fix list and counts ledger) do not change.
- **Scope limits inside the delta:** no explicit type arguments at calls, no generic methods or user methods, no interface values, dynamic dispatch, trait objects, or `implements` clauses, no interface inheritance or default fields, no interface as a type, one interface bound per generic function type parameter, no bounds on generic type/alias/interface parameters, no generic `main`, no higher-kinded types, associated types, or partial alias application, no variance or implicit conversion, no anonymous struct types, no stdlib changes, no `as` casts, and no v0 edits. The set keeps explicit Bool conditions, explicit `T | Null`, exhaustive `match`, `needs` effects, deterministic tests, structured errors, and one formatter.

## Reference draft (full v1 reference with G3)

Phase 1 writes this text to `kriv/spec/v1/reference.md`. It measures 9,168 characters, 1,413 words, and 2,697 estimated tokens (including the final newline).

```markdown
# Kriv v1 reference

Kriv compiles to C and a native binary. Pure unless `needs`. Stdlib: `spec/stdlib.md`.

## Lexical

UTF-8, LF; comments `#` to line end. Names `[A-Za-z_][A-Za-z0-9_]*` (`_` wildcard). Keywords are reserved except `from`: field, parameter or local name (not top-level). Int literals decimal digits. Strings: double quotes, escapes `\" \\ \n \t \r`; single quotes not strings (KRV-E002). No semicolons (KRV-E006); one statement per line.

Keywords: `fn` `type` `interface` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in` `break` `continue` `return` `fail` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`

## Types

`Int` (64-bit signed, wrapping; `/` truncates to zero, `%` keeps dividend sign; `/0`/`%0` fail), `Bool`, `String` (immutable Unicode scalars, scalar order), `Null` (`null`), `[T]` mutable list, `Map<V>` (String keys, insertion order), structs, tagged unions, `T | Null` (nullable; only union), function types `fn(T, ...) -> R` (omit `-> R` for no result; optional `needs { caps }`, pure if omitted; a value fits an expected function type when its needs are a subset; `(fn(T) -> R) | Null` and `fn(T) | Null` are nullable). Generic types (`type Box<T> = { value: T }`), `interface I<T> { f: T }`, and type arguments `Box<Int>` are nominal; bare `T` is a type parameter. Alias `type A = T` is transparent (printed expanded; cycles KRV-E357); a `type` RHS of form `T | Null` is an alias, any other `|` a union. Interface `I` is a field set usable only as a generic function type-parameter bound `T: I` (as a type KRV-E356); a struct fits `I` when all `I` fields fit. Duplicate/reserved type parameters: KRV-E108/KRV-E107; wrong arity: KRV-E112.

Built in: `Json = Null | Bool(Bool) | Int(Int) | Str(String) | Arr([Json]) | Obj(Map<Json>)`. Stdlib types: `HttpRequest`, `HttpResponse`, opaque `Tcp`. `Json.Null` is JSON null; `null` has type `Null`.

Exported top-level `type`/`interface`/`fn` may refer to each other in any order. Struct `type P = { x: Int, y: Int }`: `P { x: 1, y: 2 }`. Union `type Side = White | Black` or `type Res = Ok { value: Json } | Err(String)`: qualified variants `Side.White`, `Res.Ok { value: v }`, `Res.Err("bad")`. Generic literals take type arguments (`Box<Int> { value: 1 }`, `Maybe<Int>.Some(x)`); patterns omit them (`Maybe.Some(x)`), by the scrutinee. Aliases expand in types, literals, patterns. Generic types and functions memoize; max 64 per declaration (KRV-E360).

## Memory

Int/Bool/Null/String are immutable. List/Map/struct/union and closures are ref-counted heap values; assignment/argument passing copy the handle; mutations are shared; closures capture by reference; each `let` execution and `for` iteration is a fresh binding; cycles allowed and not freed. Generic code monomorphizes; aliases/bounds have no runtime form. `==` and `!=` compare structurally (maps: same keys, any order; unions: same variant and payloads; never function-containing types, KRV-E354); on a cycle `==` fails (KRV-R009). `< <= > >=` take Int or String only; `==` needs matching types (or `T | Null` against `Null`).

## Expressions

Precedence low→high: `?:` (right); `??` (right); `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` `not`; postfix `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, `?.[i]`; primary. `+` adds Ints or joins Strings, never mixed. `and`/`or` short-circuit. Conditions are Bool; no truthiness.

`a?.f`, `a?.[i]`, `a?.m(args)`: nullable `a` evaluated once; if `null`, skip index/args and rest of chain, yield `null`; else `U | Null`. `a ?? b`: `a` (`T | Null`/`Null`) once; if not `null` return `a`, else evaluate `b` (`T`/`T | Null`/`Null`, same `T`); type `T` if `b` is `T`, else `T | Null` for nullable `a`, else `b`'s type. `cond ? x : y`: Bool `cond`; one branch runs; one type (same, `T | Null` for a `Null`/`T | Null` branch, or expected); no conversion.

Literals: `42`, `"hi"`, `true`, `false`, `null`, `[1, 2]`, `{ "a": 1 }` (Map, string-literal keys), struct/variant forms above. Elements/arguments/map values use context type; `[]`/`{}` need an expected type; one element type per literal (KRV-E336).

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

One file, one module. Imports first: `import { a, B } from "./util.kriv"`; path relative, `.kriv`, imported once; formatter sorts names; acyclic. Reserved: built-in type names, `min`, `max`, stdlib namespaces `console fs http json net random str time fake`; `main` is the entry name.

## Tests

A test is a root: `test "name" { ... }` holds setup, `expect expr` (Bool; `actual == expected` failures report test name, line, expected, actual, first difference path (KRV-T001, no fix)), `expect_fail expr, "message"` (exact message). Setup (test blocks only): `fake.clock(ms)` (`time.sleep` advances it), `fake.seed(n)`, `fake.file`, `fake.http` routes, `fake.output`, `fake.requests`, `fake.sleeps`, `fake.random` script. Isolation: clock 0, seed 0, empty temp fs, no routes, empty console/call logs. `net` has no fake; a test needing `net` fails to compile (KRV-E401). `kriv test` runs the entry file's tests and imports, twice, in reverse order; results must match.

## Errors as data

Compile errors: `code`, `file`, `line`, `column`, `state` (`fix`/`no-fix`), `message` (one template per code), `found`, `needed`, plus one patch of exact edits for `fix` (same JSON field names). All independent errors appear in one run. Every `no-fix` has a reason; a guess is `no-fix`. Runtime `KRV-Rxxx`, tests `KRV-Txxx`; catalog `spec/errors.md`.

## Formatter

`kriv fmt`: 2-space indent; one statement per line; `{` ends line; `} else {`; `while cond {`; match arms one per line, trailing comma; bare statement arms become blocks; single spaces around binary operators, `??`, `?`/`:` in `?:`, after `,`/`:`; none in `?.`, `?.[i]`; parameter/argument/list/map/struct/needs lists never wrap; type declarations one line; no column alignment; one blank line between top-level items, none in blocks; LF, final newline; statement order kept. Anonymous function bodies format as blocks; function types print canonically, with parentheses around a nullable function with a result. Generic parameter/argument lists, interfaces, and aliases stay on one line; patterns omit type arguments. Formatting twice is identical.
```

## Tests

New tests live in `kriv/compiler/tests/v1_generics.rs` (new file). Update `kriv/compiler/tests/v1.rs`: its baseline test must assert the G1 plus G2 plus G3 v1 state (v1 reference has `interface`, generic types and functions, aliases, and opaque type parameters; v1 keyword list has `interface`; v1 catalog has `KRV-E355`-`KRV-E361`; v1 stdlib is unchanged); the v1 token budget is checked by `kriv/spec/v1/verify.mjs` and the generated v1 counts ledger. Tests assert exact error sets (code, state, found, needed, message, no-fix reason, and fix patch where present), runtime evaluation order, formatter output and idempotence, and v1 task validation. The planned list is about 48 focused tests:

- **Parser, keyword, formatter, and spec baseline (7 tests):** v1 `interface` is a keyword and v0 keeps it as an ordinary identifier; parse generic parameter lists and nested type arguments (`Box<Map<[Int]>>`, `Box<Box<Int>>`); parse alias versus union declarations with every disambiguation example in section 1; parse generic struct literals, variant literals, aliases as literal qualifiers, and patterns without type arguments, while `a < b` and `a < b > c` stay comparisons; malformed generic syntax (`T<Int>` in a pattern, `T: A + B`, empty interface, empty parameter list, and `:` bounds in generic `type`, alias, or interface parameter lists) reports `KRV-E007`; formatter canonical output and idempotence for generics, bounds, interfaces, aliases, generic literals, and patterns; v1 spec/catalog/keyword baseline (`interface`, `KRV-E355`-`KRV-E361`, unchanged v1 stdlib, v0 unchanged).
- **Type aliases (5 tests):** transparent alias fitting and operations (`type UserId = Int`, alias to list/map/function/nullable, alias chain); complex and generic aliases (`type Table<T> = Map<[T]>`, `type FormatterFn = fn(Int) -> String needs { console }`, `type Maybe<T> = T | Null`) with alias expansion in diagnostics and alias spelling kept by formatter; aliases to structs, unions, and generic instances in types, struct literals, variant literals, and patterns; alias cycles (direct, mutual, across modules, and through type arguments) as exact `KRV-E357` errors and legal recursive structs; alias arity (`KRV-E112`) and import/duplicate-name behavior (`KRV-E102`, `KRV-E103` fix, `KRV-E105`, `KRV-E108`).
- **Generic types and declarations (8 tests):** generic struct instantiations, field types, literals, nominal identity, and no variance (`Box<Int>` versus `Box<String>` and `Box<Int | Null>`); generic union variants and exhaustive `match`, payload patterns resolved from the scrutinee, wrong variants (`KRV-E312`), missing arms (`KRV-E313`), and mismatched pattern types (`KRV-E315`); recursive generic `Node<T>` instances, memoization, and type equality; polymorphic type recursion over the 64-instance cap as exact `KRV-E360`, with generic alias and interface bound uses not counted and alias cycles reported as `KRV-E357`; nested generic types, lists, maps, nullable types, function types, and canonical type text; generic literal field and payload checks (`KRV-E310`, `KRV-E311`, normal type mismatch codes); duplicate/reserved type parameters (`KRV-E108`/`KRV-E107`), exact `KRV-E112` outputs for missing arguments, extra arguments, arguments on non-generic names, and arguments on type parameters (message, found, needed, place), unknown type names (`KRV-E110`), duplicate interface fields (`KRV-E113`), duplicate variants (`KRV-E114`); concrete generic equality, nullable generic equality, and `KRV-E354` for an instantiated generic type containing a function, plus generic type imports across modules.
- **Generic functions and inference (11 tests):** basic generic calls and inference through direct, nested (`[T]`, `Map<T>`, `Box<T>`), nullable, and function parameter types, including a bare `T` argument of `null` binding `T = Null`; multiple type parameters, generic results with generic types, and transitive generic calls inside generic bodies (`outer<T>` instantiates `wrap<T>` for each concrete `T`); inference order with `pair(1, "x")` reporting `KRV-E323` at argument 2, `f(null, 1)` not binding `T` from `null` for `T | Null` and binding it from argument 2, `f(null)` leaving `T` unbound as `KRV-E359`, callback/lambda inference, `apply_twice(id, 1)` reporting `KRV-E359` at `id`, and empty list/map literals using already-bound expected types or `KRV-E328`; interface-bound generic calls and function-field calls with inferred type arguments; unresolved parameters (`KRV-E359`) for calls, generic values without expected type, and parameters that appear only in a bound or result; generic function values with expected function types (including nested function types), symbolic expected function types inside generic bodies (`let f: fn(T) -> T = id` recording `id<T>`), bound checks, normal type mismatch codes, and needs carried by the concrete value; allowed type-preserving uses of unbounded `T` (bindings, parameters, returns, lists/maps, user generic types, known struct fields, binding/wildcard match, `fail`, fitting calls); forbidden equality on `T` and types containing `T` as exact `KRV-E355` at the `==`/`!=` expression, with `KRV-E319` first for mismatched operands, `KRV-E355` precedence over `KRV-E354`, concrete equality allowed after instantiation, and `x == null`/`x != null` on `T | Null` allowed and narrowing; forbidden operations on bare `T` (`KRV-E307` member, `KRV-E321` index, `KRV-E327` iteration, `KRV-E353` call, `KRV-E305` condition, `KRV-E317` operators, `KRV-E315` literal/variant pattern); recursive generic functions that repeat an instance and generic runtime behavior (evaluation order, closures capturing `T` values, distinct monomorphized instances, `fail` propagation); `main` with type parameters reporting exact `KRV-E331` (template `main must take no type parameters, parameters, or result`, found→needed `main header` → `fn main()`) and no generic runtime type information.
- **Interfaces, bounds, and modules (8 tests):** non-generic and generic interface declarations with data and function fields, `from` as an interface field name, duplicate interface fields (`KRV-E113`), empty interface (`KRV-E007`), and parameter errors; interface only as a bound: `KRV-E356` in every type position with exact found/place (including `Box<I>`), `KRV-E330` as a bare value or callee, `KRV-E356` as a struct-literal type, `KRV-E361` for a non-interface bound, `KRV-E110` for an undeclared bound, `KRV-E112` for bound arity, and `KRV-E007` for multiple bounds; structural conformance with extra fields, field order differences, alias field types, generic struct instances, built-in struct types, and function-field needs subset (pure field fitting a needs interface field); conformance failures as exact `KRV-E358` (missing field, wrong field type, function needs not a subset, non-struct types) at calls and generic function values, with exact callee/function-name place; bound propagation and symbolic checks (`describe<T: Formatter>` calling `render<T>`, interface-to-interface weaker bound fit, symbolic generic struct `Box<T>` conformance, and symbolic `KRV-E358` at the call with found `T` when `T` has no or an insufficient bound); bound field reads and function-field calls (argument checks `KRV-E322`, `KRV-E323`, `KRV-E339`; non-function field `KRV-E353`; nullable function field call `KRV-E353` with direct local narrowing before a call; unknown field `KRV-E307`; direct bound field assignment `x.f = value` as exact `KRV-E326` with needed `assignable name, field or list element`; nested mutation through the read value `x.f.g = value` and `x.f[0] = value` allowed); generic interface bounds with type arguments using in-scope type parameters (inferred from a separate argument or an expected function type) and substitution in field types; module boundary: interface defined in one module and imported for a bound in another, calling a generic function whose bound names an unimported interface, and `KRV-E103` fix for a missing interface import; generic function needs through bound fields, `KRV-E204` chain and fix, `KRV-E401` in a test, and `KRV-E205` unused-capability removal.
- **Needs, exact errors, example, and validation (9 tests):** direct and transitive needs on generic functions, generic function values, and calls inside generic bodies; all seven new catalog rows (`KRV-E355`-`KRV-E361`) checked for exact message, found, needed, state, and no-fix reason; updated row texts and exact error sets for the touched codes, with independent errors reported in one run and no cascades; evaluation order and runtime checks for generic calls, generic function values, generic literals, generic patterns, and failure propagation; formatter edge cases including nested generic arguments, bounds, interface `from`, aliases, comments, trailing commas, and idempotence; v0 gating and unchanged v0 spec/catalog/default binary; the example program test below (all files pass twice in normal and reverse order and are formatter-canonical and idempotent); task validation (`validate-dev-kriv-v1`, heldout and heldout-v2 Kriv v1 validation, plus v0 and TypeScript validation); generated-table check (`gen_tables_v1.mjs` leaves all v1 generated files matching and `kriv/spec/v1/verify.mjs` passes); extra boundary cases for alias/interface imports, generic type reuse across modules, and unresolved/over-limit instantiation error placement.

Checks for the implemented set: `node check.mjs v1-feature` (whitespace, Rust tests, release build, v0 spec, v1 spec, dev validation in Kriv v1 mode), then full `node check.mjs` before the dev measurement. `node kriv/compiler/tools/gen_tables_v1.mjs` must leave the generated v1 files matching the v1 sources; `node kriv/spec/verify.mjs` must still pass unchanged; no v0 spec, catalog, fixture, v0 test, task, note, or report file may change.

## Example program

Location (added in Phase 1): `kriv/examples/v1-generics/contracts.kriv`, `kriv/examples/v1-generics/ops.kriv`, and `kriv/examples/v1-generics/app.kriv`. It is a small program that shows the module boundary: `contracts.kriv` declares the interfaces, generic `Box<T>` and `Maybe<T>` union, and alias `MaybeInt`; `ops.kriv` imports them, defines concrete structs that structurally satisfy the interfaces, and defines generic functions and aliases; `app.kriv` imports the interface names to write bounds, imports the generic functions, and runs three tests. It uses all set forms: generic structs (`Box<T>`, recursive `Node<T>`), generic unions (`Maybe<T>`, `Maybe.Some`/`Maybe.None` patterns), generic functions (`render`, `key_of`, `emit`, `first`, `wrap`, `pair_box`, `apply_twice`), type inference from arguments and from an expected function type (`apply_twice` as a value), generic interfaces (`Keyed<K>`) and non-generic interfaces (`Formatter`, `Logger`), interface bounds with data and function fields (`format`, `log` with `needs { console }`), transparent aliases (`MaybeInt`, `Scores`, `FormatterFn`, `IntBox`), alias literals (`MaybeInt.Some`, `IntBox { ... }`), and module imports of interfaces and aliases. The three tests pass with `kriv-v1 test` (twice, in normal and reverse order), and all three files are formatter-canonical and idempotent. The example test works on temp copies so it never rewrites the repository example.

`contracts.kriv`:

```kriv
interface Formatter { format: fn(Int) -> String }

interface Keyed<K> { key: K }

interface Logger { log: fn(String) needs { console } }

type Maybe<T> = Some(T) | None

type Box<T> = { value: T }

type MaybeInt = Maybe<Int>
```

`ops.kriv`:

```kriv
import { Box, Formatter, Keyed, Logger, Maybe } from "./contracts.kriv"

type Scores = Map<[Int]>

type FormatterFn = fn(Int) -> String

type IntBox = Box<Int>

type Node<T> = { value: T, next: Node<T> | Null }

type PrefixFormatter = { prefix: String, format: FormatterFn }

type ConsoleLogger = { log: fn(String) needs { console } }

type Row = { key: String, value: Int, label: String }

fn render<T: Formatter>(f: T, n: Int) -> String {
  return f.format(n)
}

fn key_of<T: Keyed<String>>(item: T) -> String {
  return item.key
}

fn emit<T: Logger>(logger: T, message: String) needs { console } {
  logger.log(message)
}

fn first<T>(items: [T]) -> Maybe<T> {
  if items.len == 0 {
    return Maybe<T>.None
  }
  return Maybe<T>.Some(items[0])
}

fn wrap<T>(value: T) -> Box<T> {
  return Box<T> { value: value }
}

fn pair_box<T>(a: T, b: T) -> Box<[T]> {
  return Box<[T]> { value: [a, b] }
}

fn apply_twice<T>(f: fn(T) -> T, x: T) -> T {
  return f(f(x))
}

fn inc(n: Int) -> Int {
  return n + 1
}

fn prefix_formatter(prefix: String) -> PrefixFormatter {
  let format = fn(n: Int) -> String {
    return prefix + ":" + str.from_int(n)
  }
  return PrefixFormatter { prefix: prefix, format: format }
}

fn print_log(message: String) needs { console } {
  console.print(message)
}
```

`app.kriv`:

```kriv
import { Box, Formatter, Keyed, Maybe, MaybeInt } from "./contracts.kriv"
import { ConsoleLogger, IntBox, Node, PrefixFormatter, Row, Scores, apply_twice, emit, first, inc, key_of, pair_box, prefix_formatter, print_log, render, wrap } from "./ops.kriv"

fn describe<T: Formatter>(f: T, n: Int) -> String {
  return render(f, n)
}

fn label_of<T: Keyed<String>>(item: T) -> String {
  return key_of(item)
}

fn main() {
  let _ = describe(prefix_formatter("v"), 1)
}

test "generic types and aliases" {
  let scores: Scores = { "a": [1, 2] }
  let row = scores.get("a")
  if row == null {
    fail "missing row"
  }
  expect row == [1, 2]
  let present: MaybeInt = MaybeInt.Some(7)
  let chosen = match present {
    Maybe.Some(v) => v,
    Maybe.None => 0,
  }
  expect chosen == 7
  let absent: MaybeInt = MaybeInt.None
  let fallback = match absent {
    Maybe.Some(v) => v,
    Maybe.None => 0,
  }
  expect fallback == 0
  let boxed: Box<Box<String>> = wrap(wrap("ok"))
  expect boxed.value.value == "ok"
  let int_box: IntBox = IntBox { value: 4 }
  expect int_box.value == 4
  let both = pair_box(1, 2)
  expect both.value == [1, 2]
  let node: Node<Int> = Node<Int> { value: 1, next: Node<Int> { value: 2, next: null } }
  let next = node.next
  if next == null {
    fail "missing node"
  }
  expect next.value == 2
}

test "interfaces and bounds" {
  let formatter = prefix_formatter("v")
  expect render(formatter, 3) == "v:3"
  expect describe(formatter, 4) == "v:4"
  let row = Row { key: "a", value: 1, label: "extra" }
  expect key_of(row) == "a"
  expect label_of(row) == "a"
  let apply: fn(fn(Int) -> Int, Int) -> Int = apply_twice
  expect apply(inc, 2) == 4
}

test "first and needs" {
  let found = match first([3, 4]) {
    Maybe.Some(v) => v,
    Maybe.None => 0,
  }
  expect found == 3
  let empty: [Int] = []
  let none = first(empty)
  let value = match none {
    Maybe.Some(v) => v,
    Maybe.None => 0,
  }
  expect value == 0
  let logger = ConsoleLogger { log: print_log }
  emit(logger, "hello")
  expect fake.output() == ["hello"]
}
```

## Cost checks (growth gate)

1. **Exact spec delta:** written above; Phase 1 follows it without rule changes. The reference replacement is the full draft above.
2. **Tests pass (Phase 1 done 2027-01-01):** 48 focused tests in `kriv/compiler/tests/v1_generics.rs` plus the updated `kriv/compiler/tests/v1.rs` baseline test pass; the example test and the route checks pass (`node check.mjs v1-feature`, full `node check.mjs`, v1 task validation for all three suites).
3. **Example program (Phase 1 done 2027-01-01):** `kriv/examples/v1-generics/contracts.kriv`, `ops.kriv`, and `app.kriv` pass all three tests with `kriv-v1 test` (twice, normal and reverse order), all three files format canonically, and formatting twice changes nothing; the example test in `v1_generics.rs` keeps it covered by the route check.
4. **Cost fits:**
   - **Reference tokens (measured Phase 1, 2027-01-01):** the set's reference text measures 9,168 characters, 1,413 words, and 2,697 estimated tokens by `ceil(chars / 3.4)`; the kept G2 reference measures 7,643 characters, 1,183 words, and 2,248 estimated tokens. The set adds 1,525 characters, 230 words, and 449 estimated tokens. The v1-only budget is 2,700 estimated tokens (maximum 9,180 characters) with the 1,500-word limit unchanged, so the draft fits with 12 characters and 3 estimated tokens to spare. Measured tokenizer counts: 2,659 `cl100k_base` and 2,666 `o200k_base` (both within the 2,700 budget). Current v1 reference size and gate headroom are in [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md). Check: `node kriv/spec/v1/verify.mjs` token gate; re-measure `cl100k_base` and `o200k_base` into `kriv/spec/v1/reference-tokens.json` and regenerate the v1 counts. The budget rationale and the v1-only constant changes are in section 6; a rejected set reverts the budget to 2,250.
   - **Stdlib cost:** none. No stdlib lines are added; [kriv/spec/v1/stdlib.md](../../../kriv/spec/v1/stdlib.md) stays at the G2 v1 stdlib and its table is unchanged.
   - **Compiler code (named, estimated size):** `kriv/compiler/src/lexer.rs` (v1-only `interface` keyword); `kriv/compiler/src/ast.rs` (type parameters and bounds, generic type arguments, alias and interface declarations, generic type/function IDs); `kriv/compiler/src/parser.rs` (parameter and argument lists, interface declarations, alias-versus-union disambiguation, generic struct and variant literals, patterns without type arguments); `kriv/compiler/src/checker/types.rs` (type parameter scopes, alias expansion and cycles, generic type instantiation, nominal identity, canonical type display, `KRV-E110`/`E112`/`E356`/`E357`/`E360`); `kriv/compiler/src/checker/model.rs`, `mod.rs`, `context.rs`, and `decls.rs` (top-level collection and imports for aliases and interfaces, generic type definitions and function signatures, bounds, instantiation graph and cap); `kriv/compiler/src/checker/exprs.rs`, `calls.rs`, `stmts.rs`, and `cond.rs` (generic literals, alias qualifiers, pattern resolution, inference, generic calls and values, bound field reads and calls, updated type-operation errors, `KRV-E355`/`E358`/`E359`/`E361`); `kriv/compiler/src/checker/needs.rs` (generic call edges, bound-field function needs, fixes on generic declarations); `kriv/compiler/src/formatter.rs` (generic parameter/argument lists, bounds, interfaces, aliases, generic literals, patterns); `kriv/compiler/src/codegen.rs` (memoized concrete type and function emission, deterministic mangling, transitive instantiation expansion, generic literals and patterns; no runtime representation for aliases or bounds); `kriv/compiler/src/driver.rs` and the generated `catalog_v1.rs` and `stdlib_v1.rs` (unchanged content) as needed; `kriv/spec/v1/spec_sources.mjs`, `verify.mjs`, and `README.md` (v1 budget 2,700, keyword list, new catalog rows); plus `kriv/spec/v1/reference.md`, `reference-tokens.json`, `errors.md`, `counts.md` (generated), `kriv/compiler/tests/v1_generics.rs`, `kriv/compiler/tests/v1.rs`, and the three example files. About 1,800–2,800 lines, including focused tests and the new v1 example; the upper end is likely because inference, interface conformance, alias cycles, and monomorphization all touch the checker and codegen. Phase 1 records the measured changed-line count. No runtime value or ABI change is expected; `kriv/runtime` changes only if a shared helper needs a concrete-type adjustment.
   - **New error rows:** seven no-fix rows `KRV-E355`-`KRV-E361`, plus the row text updates named in section 6 (`KRV-E103`, `E107`, `E108`, `E110`, `E112`, `E113`, `E307`, `E315`, `E317`, `E319`, `E321`, `E326`, `E327`, `E330`, `E331`, `E334`, `E353`, `E354`). No new fix class, no repair fixture, and no retired code reuse. `gen_tables_v1.mjs` writes the generated v1 files; `kriv/spec/v1/verify.mjs` passes.
5. **Design review:** before the dev measurement, a reviewer reads the delta, implementation, tests, example, and cost numbers and confirms the set keeps the Kriv strengths (explicit Bool conditions, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, structured errors, one formatter) and adds no form without a job. The review also confirms the v1-only budget change to 2,700 estimated tokens (or sends the draft back to trim wording without dropping rules). Record the confirmation in this plan and the progress log; fix any gap before the run.
6. **No clear regression (dev measurement):**
   - **Run plan:** fixed setting only: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, `fix` patches offered; same 25 dev tasks, no task or note edits; Kriv v1 mode (`--kriv-v1`, `bench/reference/kriv-v1.md`, the `kriv-v1` binary) with kept G1 plus kept G2 plus the full G3 set active. Three repeat runs, like the G1 and G2 baselines: reports `g3-generics-repeat1-kriv-hy4-flash-nothinking` through `g3-generics-repeat3-kriv-hy4-flash-nothinking`; work dirs `bench/runs/<report-name>`; run IDs `kriv-dev-g3-generics-repeat<N>-hy4-flash-nothinking`; results folder `bench/results/g3/` (add it to [bench/results/README.md](../../../bench/results/README.md#folder-layout) when the reports land). Raw runs stay in `bench/runs/`; full reports go to the `bench-runs` release through `run`. Task notes stay as written: existing notes may still say Kriv has no first-class functions or closures, that `from` is reserved, or that interface parameters use `needs`; record these caveats with the reports. Held-out v2 is not edited and stays locked.
   - **Baseline:** the kept G2 Phase 2 three dev repeats in [dev-results.md](../../progress/dev-results.md#g2-functions-and-closures-phase-2-2027-01-01): mean final pass 80.0% (range 76.0-84.0%), mean one-try 66.7%, mean first draft 53.3%, mean fix rounds 1.23, fix success 39.1%. The stable-pass set stays the 21 dev tasks used by the G1 and G2 baselines (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`); a stable-pass failure is a failure on one of these tasks in any G3 repeat, even if the task also failed in the G2 repeats.
   - **Pass bar:** mean final pass over the three runs is at or above the low end of the G2 baseline range, 76.0% (19/25): in the baseline range or better. Every stable-pass task on the 21-task set that fails in any run has a found cause and a fix recorded before the keep decision, even if it also failed in the G2 repeats. Audit every new failure and recovered task from the report JSON. A flat one-try rate does not block a keep.
   - **Clear regression and revert:** mean final pass below 76.0%, or any stable-pass failure on the 21-task set without a found cause and a fix. Fix the cause and rerun with new report names, or revert the whole set. The set is all forms and the v1-only budget change: on a reject, revert every G3 delta from the v1 files (the `interface` keyword and gating, generic parameters and arguments, generic types and functions, aliases, interfaces and bounds, inference, monomorphization, the reference, catalog rows `KRV-E355`-`KRV-E361` and row updates, the budget constant and label back to 2,250, tests, and example), regenerate the v1 generated files, sync `bench/reference/kriv-v1.md`, rebuild, run the full checks, record the reports and reason, and set the set's status in [language-target.md](../../progress/language-target.md#target-features-in-order). Do not keep a clear regression, do not split the set, and do not retry a rejected set without a new plan.
   - **Held-out v2:** stays locked and is not run by this plan; do not tune to it or to dev task names.

## Phases

- **Phase 0 — scope, spec delta, tests, example, and cost (done 2027-01-01):** this document. Docs-only; no code, spec, test, example, or run changes. Set 3 moves to `in plan` in [language-target.md](../../progress/language-target.md#target-features-in-order) with the measured draft cost.
- **Phase 1 — implement the set in v1 files (done 2027-01-01):** updated the v1 verifier, budget constant, keyword list, and ledger display; wrote the v1 reference, catalog rows, and row text updates; regenerated the v1 tables and synced the benchmark reference; implemented the lexer, AST, parser, checker, formatter, and codegen changes; added `kriv/compiler/tests/v1_generics.rs` (48 tests) and updated `kriv/compiler/tests/v1.rs`; added the three example files and linked the example from root [README.md](../../../README.md); updated [kriv/spec/v1/README.md](../../../kriv/spec/v1/README.md), [docs/progress/README.md](../../progress/README.md), [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md) (generated), and the progress records. Measured Phase 1: reference 9,168 characters, 1,413 words, 2,697 estimated tokens, 2,659 `cl100k_base`, 2,666 `o200k_base`; 6,621 hand-written lines added or changed, including 48 focused tests and the example, generated files excluded; example 3/3 tests pass twice in normal and reverse order and all three files are formatter-canonical. Ran `node check.mjs v1-feature` and full `node check.mjs`; both passed. v0 stays frozen.
- **Phase 2 — design review, dev measurement, and decision (after Phase 1):** run the design review, then the three pre-registered repeats at the fixed setting; record the runs in [dev-results.md](../../progress/dev-results.md), the reports in `bench/results/g3/`, and the folder and report rows in [bench/results/README.md](../../../bench/results/README.md); apply the growth gate and no-regression bar. On a keep, set the set to `kept` in [language-target.md](../../progress/language-target.md#target-features-in-order); refresh the current dev baseline when the kept score differs from the G2 baseline by recording the kept G3 three repeats as the new current dev baseline in [dev-results.md](../../progress/dev-results.md) and [bench/results/README.md](../../../bench/results/README.md) and updating the baseline pointers, or keep the G2 baseline and say so when the score is unchanged; update the records and archive this plan. On a reject, revert the whole set including the v1-only budget change, record the reason, set the set to `rejected`, and archive this plan with the reports.
- **Archive history:** the kept G1 plan is archived at [2027-01-01-g1-core-syntax-set.md](2027-01-01-g1-core-syntax-set.md), the kept G2 plan is archived at [2027-01-01-g2-functions-and-closures.md](2027-01-01-g2-functions-and-closures.md), and the completed v1 plan is archived at [2027-01-01-v1-syntax-familiarity.md](2027-01-01-v1-syntax-familiarity.md).

## Stage goal and gates

This section owns the active stage's bars. For this growth plan: accept set 3 only when the growth gate in [language-target.md](../../progress/language-target.md#growth-gate) passes in full (exact spec delta, tests, example program, cost fits, design review, no clear regression as defined above), with the v1 reference gate set to the v1 budget named in section 6. The standing performance keep rule and its bars stay as recorded in the archived v1 plan ([Stage goal and gates](2027-01-01-v1-syntax-familiarity.md#stage-goal-and-gates)); this plan schedules no performance experiments. The growth gate and the numeric run bar for this set are above; a flat one-try rate does not block a growth keep.

## Scope limits

- v0 stays frozen: do not edit v0 spec, reference, catalog, fixtures, v0 tests, task files, `bench/reference/kriv.md`, or kept reports.
- The set lands only in the v1 files named in [v1-scope.md](../../progress/v1-scope.md#v1-file-layout-locked), plus the new v1 example and test file; no new version scaffold is added. The v1 files hold the kept G1 and G2 sets before Phase 1; v0 stays frozen.
- Do not split the set, add forms outside the delta, add alias layers, or add diagnostics/docs as a substitute. Do not reopen kept set 1 or set 2, or retry rejected M6 work or rejected v0 fixes.
- Do not edit dev tasks, task notes, or locked held-out v2. Held-out v2 is not run by this plan.
- Fixed setting only; keep secrets out of files and raw runs out of git; link current counts to the ledgers instead of copying them.

## Next work block

1. **Phase 2 design review (next).** A reviewer reads the delta, implementation, tests, example, and cost numbers against the growth gate, then records the confirmation in this plan and the progress log.
2. **Then Phase 2 dev measurement and decision.** Run the three pre-registered dev repeats, record the runs in [dev-results.md](../../progress/dev-results.md), the reports in `bench/results/g3/`, and the folder and report rows in [bench/results/README.md](../../../bench/results/README.md); apply the growth gate and no-regression bar.
3. **Held-out v2 stays locked and is not run.** Do not tune to it.
