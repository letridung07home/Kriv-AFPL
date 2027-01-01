# G1 — core syntax set (archived)

- **Status:** archived
- **Archived:** 2027-01-01
- **Outcome:** done (set kept)
- **Replaced by:** None
- **Original location:** `docs/progress/patch-plan.md`

## Phase 2 result (2027-01-01)

The design review confirmed the set before the measurement: it found the implementation follows the locked spec delta for all four forms, keeps the Kriv strengths (explicit Bool conditions, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, structured errors, one formatter), and adds no form without a job. It found no blocking gap. The three pre-registered dev repeats then ran at the fixed setting in Kriv v1 mode with the report names `g1-core-syntax-repeat1-kriv-hy4-flash-nothinking` through `g1-core-syntax-repeat3-kriv-hy4-flash-nothinking` in `bench/results/g1/`.

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 76.0% (19/25) | 92.0% (23/25) | 52.0% (13/25) | 1.00 | 25 | 44.0% (11/25) | [repeat 1](../../../bench/results/g1/g1-core-syntax-repeat1-kriv-hy4-flash-nothinking.md) |
| Repeat 2 | 80.0% (20/25) | 96.0% (24/25) | 52.0% (13/25) | 0.88 | 22 | 54.5% (12/22) | [repeat 2](../../../bench/results/g1/g1-core-syntax-repeat2-kriv-hy4-flash-nothinking.md) |
| Repeat 3 | 72.0% (18/25) | 80.0% (20/25) | 48.0% (12/25) | 1.24 | 31 | 45.2% (14/31) | [repeat 3](../../../bench/results/g1/g1-core-syntax-repeat3-kriv-hy4-flash-nothinking.md) |
| **Mean** | **76.0% (19.0/25)** | **89.3% (22.33/25)** | **50.7% (12.67/25)** | **1.04** | **26.0** | **47.4% (37/78)** | |
| Baseline (M6 Phase 0 mean) | 61.3% (15.33/25) | 90.7% (22.67/25) | 37.3% (9.33/25) | 1.40 | 35.0 | 48.6% (51/105) | [M6 baseline](../../progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23) |
| Bar | — | mean ≥ 88.0% (22/25); each stable-pass failure needs a found cause and a fix | — | — | — | — | |

- **Growth gate:** the exact spec delta, tests, example program, cost fits, and design review pass (Phase 1 and Phase 2). No clear regression: mean final pass 89.3% is in the baseline range 88.0–92.0%. The four stable-pass failure occurrences (`chess-move-validator` in repeats 1 and 3; `cron-next` in repeats 1 and 3) have found causes and verified fixes recorded in [dev-results.md](../../progress/dev-results.md#g1-core-syntax-set-phase-2-2027-01-01); all fixes are solution-side, with no set or compiler change. The other failures (`json-patch-apply` in repeats 2 and 3; `mini-interpreter` and `sql-select` in repeat 3) are on the four non-stable dev tasks.
- **Risk note:** `KRV-E350` (`??` on a non-nullable left, including after narrowing) is the top class cost (mean 8.69) and appears in the rounds before each stable-pass failure. The rule is unchanged; exact error tests and the no-regression gate hold.
- **Decision:** keep the set. All four forms stay in the v1 files; set 1 is `kept` in [language-target.md](../../progress/language-target.md#target-features-in-order); held-out v2 was not run and stays locked.
- **Records:** [dev-results.md](../../progress/dev-results.md#g1-core-syntax-set-phase-2-2027-01-01), [bench/results/README.md](../../../bench/results/README.md), [progress-log.md](../../progress/progress-log.md), [language-target.md](../../progress/language-target.md#target-features-in-order).

## Original plan text

# Active plan: G1 — core syntax set (growth, draft)

Status: draft (2027-01-01), reviewed 2027-01-01; Phase 1 implemented 2027-01-01; Phase 2 (design review, dev measurement, decision) pending. Growth track, set 1 in [language-target.md](../../progress/language-target.md#target-features-in-order): the core syntax set (`while`; bare statement `match` arms; `from` as a name; `?.`, `??`, `?:`). This plan replaces the completed v1 plan, archived at [2027-01-01-v1-syntax-familiarity.md](2027-01-01-v1-syntax-familiarity.md). Phase 1 added the spec delta, compiler changes, tests, and example in the existing next-version (v1) files (`kriv/spec/v1/`, the `kriv-v1` binary, `bench/reference/kriv-v1.md`); v0 stays frozen, and no task or run file changed.

## Why this set

- **Set 1 of the growth order.** The four forms are the top first-draft blockers in the dev reports: `while` (`KRV-E344`), `?` (`KRV-E001`, then `?.`/`??`/`?:`), `from` names, statement `match` arm keywords (`return`/`fail`/`if`), and nullable checks (`KRV-E324`). Evidence is in [v1-evidence.md](../../progress/v1-evidence.md#why-v1-the-m6-phase-3-decision) and [dev-results.md](../../progress/dev-results.md#v1-phase-3-adaptation-audit-2026-12-25).
- **One set, not four single forms.** Each form was tested alone as a performance change and rejected under the keep rule on 2026-12-25; the growth track judges a set as one unit, and a flat one-try rate does not block a keep ([language-target.md](../../progress/language-target.md#growth-gate)). This plan is the new plan those rejects require before the forms return.
- **Risks to close.** The single-form runs showed stable-pass failures and a large `KRV-E350` cost from `??` on non-nullable lefts. This plan closes them with exact error tests, a design review, and the no-regression gate below.

## Set forms

1. `while` loops: `while <expr> <block>`, with `break` and `continue` as in `for`.
2. Bare statement `match` arms: in statement `match`, an arm may start with one `return`, `fail`, or `if` statement.
3. `from` as a name: `from` is allowed as a struct or variant field, struct-literal or variant-literal field name (`from: value`), pattern field name (`from: pat` or shorthand `from`), field access `.from`, function parameter, local `let` name, `for` loop variable, match binding, and assignments to those locals.
4. `?.`, `??`, `?:`: safe access `a?.f`/`a?.[i]`/`a?.m(args)`, null coalescing `a ?? b`, and conditional expression `cond ? x : y`.

The set is scoped, tested, and judged as one unit. Do not split it into single forms.

## Spec delta

The exact spec delta for the set is the union of the locked v1 scope pages: `while` in [v1-scope.md](../../progress/v1-scope.md#v1-spec-delta), features 2-4 in [v1-later-features.md](../../progress/v1-later-features.md#v1-spec-delta), the reference text in [v1-reference-draft.md](../../progress/v1-reference-draft.md), and the v1 file layout in [v1-scope.md](../../progress/v1-scope.md#v1-file-layout-locked). The combined rules are restated here; a rule change needs an update to this plan before code.

### 1. `while` loops

- **Grammar:** add `while` to the v1 keyword list. Statement form: `while <expr> <block>`, with the same block grammar as `if` and `for`. In the header, `{` starts the block; parenthesize a struct literal condition as in the other headers. No `do ... while`, no C-style `for`, no loop `else`. `while` is reserved and is not an identifier.
- **Types and return paths:** the condition must have type `Bool`; nullable condition gets `KRV-E306` with the fix `expr != null`, and any other type gets `KRV-E305`. No truthiness. `break` and `continue` name the nearest enclosing loop (`for` or `while`); outside a loop they keep `KRV-E333`. Return paths follow the `for` rule: the loop may run zero times, so the function must still return (`KRV-E303`) on paths that can finish after the loop; there is no special `while true` rule.
- **Evaluation order and `needs`:** evaluate the condition once before the first iteration and after each `continue` or completed body; enter the body when true and exit when false. `break` exits the loop; `continue` goes to the condition; `return` and `fail` leave immediately. Collect `needs` from the condition and body exactly as for a `for` loop, including code after `break`, `return`, or `fail`, and apply the same `KRV-E204`/`KRV-E205`/`KRV-E203`/`KRV-E202` rules.
- **Formatter:** print `while cond {` on one line with one space before the condition, indent the body two spaces, and align the closing `}` with `while`; use the normal block comment and blank-line rules. Formatting twice gives the same text.
- **Error-code changes:** remove `KRV-E344` from the v1 catalog; its number is not reused. Reuse `KRV-E305`/`KRV-E306` for conditions. Update the `KRV-E333` found→needed cell from "inside `for`" to "inside `for` or `while`"; its message template (`{keyword} is only allowed inside a loop`) and reason ("There is no loop to break or continue.") stay unchanged. `KRV-E327` stays a `for` iterable error. No new code.

### 2. Bare statement `match` arms

- **Grammar:** in statement position, after `pat =>`, a `return`, `fail`, or `if` token starts a single statement arm. Parse that one statement (for `if`, the full `if`/`else if`/`else` chain) as a block arm containing the statement. A `return`/`fail` statement ends at its normal line end; allow an optional trailing comma after the statement arm. Block arms and expression arms keep v0 grammar, and a statement `match` may mix arm forms. Later arms and following declarations must parse normally. Value-position `match` arms stay expressions only; a block arm stays `KRV-E316`, and a bare `return`/`fail`/`if` in value position stays a syntax error (`KRV-E007`).
- **Types:** a bare statement arm is checked as a one-statement block arm in statement position; its statement has no value. Return-path analysis sees `return`/`fail` as exiting and an `if` arm as its normal statement paths. Exhaustiveness and the type rules for existing expression arms do not change; no new common-type rule applies to statement arms.
- **Evaluation order:** evaluate the scrutinee once, test patterns in order as in v0, and run only the chosen arm. A `return` returns from the enclosing function, `fail` raises, and an `if` runs its chosen branch or does nothing. The optional comma has no runtime effect.
- **Formatter:** in statement matches, print every bare statement arm as a block arm on several lines (`pat => {`, the statement indented two spaces, `},`); print existing block arms the same way, and expression arms as `pat => expr,`. One arm per line, trailing comma on every arm. Value-position matches keep v0 formatting. Formatting twice gives the same text.
- **Error-code changes:** no new code; `KRV-E348` stays retired and is not reused. Value-position block arms keep `KRV-E316`; other invalid arm syntax keeps `KRV-E007`.

### 3. `from` as a field, parameter, or local name

- **Grammar and names:** `from` remains a keyword token, and import clauses keep `import { ... } from "..."`. Accept `from` as an identifier in these positions: struct and variant field declarations; struct-literal and variant-literal field names (`from: value`); pattern field names, both `from: pat` and shorthand `from` (which binds `from`); field access `.from`; function parameter names; local names in `let`, `for` loop variables, and `match` bindings; and assignments to those locals. The variant-literal and pattern field-name positions extend the locked wording's "struct-literal field names" to every literal and pattern field that shares the struct-literal field grammar. Name resolution treats it as an ordinary local or field, including normal `let` shadowing. Top-level declaration names stay reserved (`fn from` and `type from` keep the existing reserved/syntax error; no top-level `from` is added). Imports, union variant names, and type positions do not gain `from`.
- **Types:** no type-system change; `from` has the declared or inferred type of the field, parameter, or local it names.
- **Evaluation order:** none; this is a name-resolution and grammar change only. Import resolution and evaluation are unchanged.
- **Formatter:** print `from` as written in fields, parameters, locals, patterns, and `.from` access; print `from:` in struct and variant literals and pattern fields normally; imports keep their existing formatting and sort order. Do not rename any identifier.
- **Error-code changes:** no new code. Update the `KRV-E107` rule text: "Reserved keywords (`from` is allowed as a field, parameter, local, binding, or literal or pattern field name), built-in type names, `min`, `max`, and stdlib namespaces cannot be declared; `main` is reserved for the entry function." Malformed imports keep their existing `KRV-E007`/`KRV-E104` errors.

### 4. `?.`, `??`, and `?:`

- **Tokens and grammar:** tokenize `?`, `?.`, and `??`; `?.` and `??` use longest match and have no internal whitespace. `??=` is not an operator (`??` followed by `=` is a syntax error); `?:` is `?` then `:` with optional whitespace. `?` is never reported as `KRV-E001`; malformed `?` forms report `KRV-E007` with the normal syntax state. Add postfix forms `base?.name`, `base?.[index]`, and `base?.name(args)`, plus the conditional expression `cond ? then_expr : else_expr`. Nothing is optional-call syntax, and nothing allows assignment through a safe form (`KRV-E326` for a safe access used as an assignment target).
- **Precedence:** low to high: `?:` (right-associative); `??` (right-associative); `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` and `not`; postfix `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, `?.[i]`; primary. Grammar: use `cond := coalesce ( "?" expr ":" cond )?` so the then branch is a full expression and the else branch is a conditional. `a ? b ? c : d : e` groups the inner conditional as the then branch; `a ? b : c ? d : e` groups as `a ? b : (c ? d : e)`.
- **`?.` types and evaluation:** the base must be nullable, `T | Null`; a non-nullable base, including plain `Null`, is `KRV-E349`. The underlying `T` must support the access: struct field or built-in property (for example `.len` on String/List/Map), list or String index, or built-in stdlib method (including opaque `Tcp` methods). Reuse the existing member, index, argument, and capability diagnostics on `T` (`KRV-E307`, `KRV-E320`, `KRV-E321`, `KRV-E322`, `KRV-E323`, `KRV-E332`, and related checks); no new safe-access fixes. The result is the normal access result `U` made nullable as `U | Null` (flattened when `U` is already nullable). As in v0, a no-result method call has type `Null`; a safe call to one has type `Null` and may be used wherever `Null` is allowed, including expression statements. (Plan wording change 2027-01-01: this replaces "A no-result method is allowed only as an expression statement."; no new error code, matching v0's `Null` typing.) Evaluate the base once. If it is `null`, do not evaluate the index expression or arguments, skip the rest of the chain, and yield `null`. Otherwise evaluate the index or arguments once in normal order and run the access or call. A null property/field/method result lets the next `?.` step skip. A plain `.`, `[]`, or non-safe call after a nullable result follows the normal `KRV-E324` rule until narrowing. Safe access is not defined on `Json` or its variants; underlying `Json` uses the normal member/index errors. Collect `needs` from the base, the index, the arguments, and later chain steps even when a null base skips them, as for short-circuit operands.
- **`??` types and evaluation:** the left must be `T | Null` or `Null`; any other left type, including `Json`, is `KRV-E350`. A right that does not fit `T | Null` is `KRV-E351`; a right of type `T`, `T | Null`, or `Null` is allowed. If the left is `Null`, any right type `R` is allowed and the result is `R`. If the left is `T | Null`, the result is `T` when the right is `T`, and `T | Null` when the right is `T | Null` or `Null`; no implicit conversion. Evaluate the left once; if it is not `null`, return it without evaluating the right; if it is `null`, evaluate the right once and return it. `Json.Null` is a value: `Json | Null ?? fallback` returns `Json.Null` unchanged and does not evaluate the fallback. Collect `needs` from both sides, including the right when the left is not null and the right is skipped.
- **`?:` types and evaluation:** the condition must be Bool (`KRV-E305`; nullable gets `KRV-E306` with the fix `expr != null`); no truthiness. Evaluate the condition once and only the chosen branch. With an expected type, both branches must fit it with no conversion. Without an expected type: equal branch types give that type; any mix of `Null`, `T`, and `T | Null` on the two branches gives `T | Null` (both `Null` gives `Null`); all other mixes, including two unrelated types or `T` with a different nullable type, are `KRV-E352`. An empty list or map literal still needs an expected type (`KRV-E328`). No conversion. Collect `needs` from the condition and both branches, including the branch not taken.
- **Formatter and error-code changes:** format `cond ? x : y` and `a ?? b` with single spaces around the operator, and print `?.` and `?.[i]` with no spaces. Keep these expressions on one line; parenthesize a nested conditional in the then branch (`a ? (b ? c : d) : e`) and keep a right-associative else chain without extra parentheses (`a ? b : c ? d : e`); add parentheses elsewhere only to preserve grouping. Add four no-fix rows to the v1 catalog, each with filled found/needed fields and a reason:
  - `KRV-E349` message `?. needs a nullable base, found {found}` (found: base type; needed: `T | Null` for a non-nullable base `T` such as `Int` giving `Int | Null`, and `` `T | Null` (where `T` is a value type) `` for a plain `Null` base; reason: safe access needs a nullable base with an underlying value type).
  - `KRV-E350` message `?? needs a nullable left, found {found}` (found: left type; needed: `T | Null` or `Null`; reason: coalescing is only for nullable values).
  - `KRV-E351` message `?? right has type {found}, expected {needed}` (found: right type; needed: `T | Null`; reason: the right must fit `T | Null`, with no conversion).
  - `KRV-E352` message `?: branch has type {found}, expected {needed}` (found: the failing branch type; needed: the context expected type when present, otherwise the then-branch type; reason: the branches need one type, with no conversion).
  Keep `KRV-E001` for other invalid characters, but never for `?`; `KRV-E305`/`KRV-E306` cover conditions; `KRV-E324` still covers plain access to nullable values; `KRV-E319` is unchanged. No new fix classes, no `??=`, no optional calls, and no null-safe `Json` variant access. Formatting twice gives the same text.

### Combined reference, catalog, and scope changes

- **Reference text:** the set's reference is the locked draft in [v1-reference-draft.md](../../progress/v1-reference-draft.md). It measures 6,790 characters and 1,042 words, estimated 1,998 tokens by the CI gate `ceil(chars / 3.4)`; the gate allows up to 6,800 characters, 2,000 estimated tokens, and 1,500 words. It stays inside with 10 characters and 2 estimated tokens to spare, with the wording cuts listed in the draft and no v0 rule dropped. Phase 1 writes `kriv/spec/v1/reference.md` from the draft, re-measures `cl100k_base` and `o200k_base` into `kriv/spec/v1/reference-tokens.json`, regenerates the v1 `no-fix.md` and `counts.md`, and syncs `bench/reference/kriv-v1.md`. Any wording change must keep the gate and be recorded in this plan before implementation.
- **Keyword list:** add `while` to the v1 reference keyword line and the expected keyword list in `kriv/spec/v1/verify.mjs`. `from` stays in the keyword list; the reference gives its field/parameter/local exception, and `KRV-E107`'s rule text is updated as in feature 3.
- **Error catalog (`kriv/spec/v1/errors.md`, generated by `node kriv/compiler/tools/gen_tables_v1.mjs`):** remove `KRV-E344` (not reused); update `KRV-E333`'s needed cell to "inside `for` or `while`" (template and reason unchanged); update `KRV-E107`'s rule text; add the four no-fix rows `KRV-E349`-`KRV-E352`. No other catalog row changes. Retired codes `KRV-E343` and `KRV-E345`-`KRV-E348` stay unused and absent. Update `kriv/spec/v1/verify.mjs` checks for the new keyword and catalog: `KRV-E344` is absent, `KRV-E349`-`KRV-E352` are present, generated v1 files match, token gate passes. No new fix class, no repair fixture, and no stdlib change (the v1 stdlib copy stays exact). The frozen v0 spec, catalog, fixtures, and tests do not change.
- **Scope limits:** no `do ... while`, no C-style `for`, no loop `else`, no truthiness; no statement arms in value position; no `??=`, no optional calls, no assignment through safe forms, no null-safe `Json` or variant access; no top-level `from`, and no `from` in imports, variant names, or type positions; no new fix classes; no v0 edits. The set keeps explicit `Bool` conditions, explicit `T | Null`, exhaustive `match`, `needs` effects, deterministic tests, structured errors, and one formatter.

## Tests

New tests live in `kriv/compiler/tests/v1_core_syntax.rs` (the four single-form test files were reverted; this one module covers the whole set). Update `kriv/compiler/tests/v1.rs`: its baseline test currently asserts that v1 rejects `while` with `KRV-E344` and that the v1 reference has no `while`; it must assert the accepted set instead. Tests assert exact error sets (code, state, found, needed, message, no-fix reason, and fix patch where present), runtime evaluation order, formatter output and idempotence, and v1 task validation. The planned list is about 34 focused tests, taken from the locked test lists:

- **`while` (11 tests):** true and false condition paths; non-Bool `KRV-E305` and nullable `KRV-E306` with the exact fix and error set; nested `for`/`while` with `break` and `continue`; missing and present returns (`KRV-E303`); condition evaluated once per iteration via a side effect; `needs` from condition and body, including unreachable code, and unused `KRV-E205`; mutation across iterations; formatter output and idempotence; `KRV-E344` absent; malformed `while` headers report `KRV-E007`.
- **Bare statement `match` arms (6 tests):** `return expr`, bare `return`, `fail expr`, and `if`/`else if`/`else` arms; mixed arm forms; optional trailing comma present and absent; nested blocks; later arms and top-level declarations; exhaustiveness and return paths; `KRV-E316` for a block arm in value position and `KRV-E007` for a bare keyword arm in value position; formatter canonical output and idempotence.
- **`from` names (7 tests):** `from` as a struct field and variant field, struct-literal and variant-literal `from:`, named pattern field `from: pat` and shorthand `from`, field access, parameter, local `let` with reassignment and shadowing, `for` loop variable, and `match` binding; imports still parse and missing-`from` import recovery is unchanged; `fn from`, `type from`, variant `from`, and import item `from` still fail; formatter idempotence and no renaming.
- **Null forms (10 tests):** nullable field/property/index/method access and chains; base evaluated once; skipped index/arguments and skipped tail on null; null method/field result feeding the next `?.`; no-result safe method as a statement and as a `Null` value; `KRV-E349` for non-nullable and plain `Null` bases; existing member/index/argument errors on the underlying type; `needs` from skipped index/arguments, chain steps, and untaken `??`/`?:` operands; `??` left/right type table, result types, right-association, lazy right, left evaluated once, `Json.Null` vs `null`, and `KRV-E350`/`KRV-E351`; `?:` Bool and nullable conditions, only-chosen-branch evaluation, expected-type use, `T` with `T | Null`, branch mixes and `KRV-E352`, right-association and then-branch grouping; lexer tests for `?`, `?.`, `??`, no `?` `KRV-E001`, malformed `KRV-E007`, and no `??=`; formatter precedence parentheses, spacing, and idempotence; assignment through a safe form is `KRV-E326`.
- **Example and task validation:** one test runs the example program below and checks its tests and formatter output. Route checks add `validate-dev-kriv-v1`; run heldout and heldout-v2 Kriv v1 validation too, and keep v0 and TypeScript validation passing.

Checks for the implemented set: `node check.mjs v1-feature` (whitespace, Rust tests, release build, v0 spec, v1 spec, dev validation in Kriv v1 mode), then `node check.mjs` (full set) before the dev measurement. `node kriv/compiler/tools/gen_tables_v1.mjs` must leave the generated v1 files matching the v1 sources; `node kriv/spec/verify.mjs` must still pass unchanged; no v0 spec, catalog, fixture, v0 test, task, or report file may change.

## Example program

Location (added in Phase 1): `kriv/examples/v1-core-syntax/app.kriv` with `kriv/examples/v1-core-syntax/route.kriv`. It is a small pure route-lookup program that uses all four forms: `while` (with `continue` and `break`), bare statement `match` arms (`return`, `fail`, `if`), `from` as a struct field, variant field, struct and variant literal field, field access, parameter, `let` local, `for` loop variable, and `match` binding (with the import clause still using `from`), and `?.`, `??`, `?:`. It needs no capabilities and is deterministic. The example passes `kriv-v1 test` (3 tests, run twice in normal and reverse order), and both files are formatter-canonical and idempotent. Draft fix (recorded 2027-01-01, rules unchanged): binding patterns on a nullable scrutinee do not narrow, so `require_edge` now uses `let edge` with `e => if e != null { return e },` plus a trailing `fail`, and `find_plan` uses `found != null and found.cost > 100`; the original `e => return e` and direct `found.cost` failed `KRV-E324`. The example test works on temp copies so it never rewrites the repository example: it runs `kriv-v1 test` on a copy of `app.kriv` (with `route.kriv`) and `kriv-v1 fmt` on copies of both files, checks the output is the canonical block-arm form, and checks a second format changes nothing.

`route.kriv`:

```kriv
type Edge = { from: String, to: String, cost: Int }

type Plan = Found { from: String, to: String, steps: Int } | Missing { from: String }

fn next_edge(edges: [Edge], from: String) -> Edge | Null {
  let i = 0
  while i < edges.len {
    let edge = edges[i]
    i = i + 1
    if edge.from != from {
      continue
    }
    return edge
  }
  return null
}

fn require_edge(edges: [Edge], from: String) -> Edge {
  let edge = next_edge(edges, from)
  match edge {
    null => fail "no edge from " + from,
    e => if e != null {
      return e
    },
  }
  fail "no edge from " + from
}

fn find_plan(edges: [Edge], from: String, to: String) -> Plan {
  let current = from
  let steps = 0
  while current != to {
    let edge = next_edge(edges, current)
    match edge {
      null => return Plan.Missing { from: current },
      found => if found != null and found.cost > 100 {
        return Plan.Missing { from: current }
      },
    }
    current = edge?.to ?? current
    steps = steps + 1
    if steps > edges.len {
      break
    }
  }
  if current == to {
    return Plan.Found { from: from, to: to, steps: steps }
  }
  return Plan.Missing { from: current }
}

fn plan_text(plan: Plan) -> String {
  return match plan {
    Plan.Found { from, to, steps } => from + "->" + to + " in " + str.from_int(steps),
    Plan.Missing { from } => "missing " + from,
  }
}
```

`app.kriv`:

```kriv
import { Edge, Plan, find_plan, next_edge, plan_text, require_edge } from "./route.kriv"

fn charge(edge: Edge | Null) -> Int {
  let cost = edge?.cost ?? 0
  return cost > 0 ? cost : 1
}

fn edge_label(edges: [Edge], start: String) -> String {
  let from = start
  let edge = next_edge(edges, from)
  let target = edge?.to ?? "none"
  return from + "->" + target
}

fn total_cost(edges: [Edge], names: [String]) -> Int {
  let total = 0
  for from in names {
    total = total + charge(next_edge(edges, from))
  }
  return total
}

fn main() {
  let edges = [Edge { from: "a", to: "b", cost: 5 }]
  let _ = plan_text(find_plan(edges, "a", "b"))
}

test "plan found and missing" {
  let edges = [Edge { from: "a", to: "b", cost: 5 }, Edge { from: "b", to: "c", cost: 7 }]
  expect find_plan(edges, "a", "c") == Plan.Found { from: "a", to: "c", steps: 2 }
  expect find_plan(edges, "a", "a") == Plan.Found { from: "a", to: "a", steps: 0 }
  expect find_plan(edges, "a", "z") == Plan.Missing { from: "c" }
  expect find_plan([Edge { from: "a", to: "b", cost: 101 }], "a", "b") == Plan.Missing { from: "a" }
}

test "labels, text, and totals" {
  let edges = [Edge { from: "a", to: "b", cost: 5 }, Edge { from: "b", to: "c", cost: 0 }]
  expect plan_text(find_plan(edges, "a", "c")) == "a->c in 2"
  expect plan_text(Plan.Missing { from: "q" }) == "missing q"
  expect edge_label(edges, "a") == "a->b"
  expect edge_label(edges, "z") == "z->none"
  expect total_cost(edges, ["a", "b", "z"]) == 7
}

test "missing edge fails" {
  let edges = [Edge { from: "a", to: "b", cost: 5 }]
  expect_fail require_edge(edges, "z"), "no edge from z"
}
```

## Cost checks (growth gate)

1. **Exact spec delta:** written above and locked in the v1 scope pages before code; the implementation follows it without rule changes.
2. **Tests pass (Phase 1, 2027-01-01):** 35 focused tests in `kriv/compiler/tests/v1_core_syntax.rs` plus the updated `kriv/compiler/tests/v1.rs` baseline test pass; the example test and the route checks above pass (`node check.mjs v1-feature`, full `node check.mjs`, v1 task validation for all three suites).
3. **Example program (Phase 1, 2027-01-01):** added at the planned paths; `kriv-v1 test` passes all 3 tests, both files format canonically, and formatting twice changes nothing; the example test in `v1_core_syntax.rs` keeps it covered by the route check. The draft fix is recorded above.
4. **Cost fits:**
   - **Reference tokens (measured draft):** the set's reference text measures 6,790 characters, 1,042 words, and 1,998 estimated tokens, inside the gate (max 6,800 characters, 1,500 words, 2,000 estimated tokens). Current v1 reference size and gate headroom are in [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md); the set adds 838 characters and 247 estimated tokens over the current v1 reference. Check: `node kriv/spec/v1/verify.mjs` token gate; re-measure `cl100k_base` and `o200k_base` into `kriv/spec/v1/reference-tokens.json` and regenerate the v1 counts. If a wording change overflows the gate, trim wording without dropping a rule; if the rules cannot fit, the set fails this gate. Phase 1 measured `cl100k_base` = 2,041 and `o200k_base` = 2,045 tokens in `reference-tokens.json`; the CI gate estimate remains 1,998, inside the 2,000 limit.
   - **Compiler code (named, estimated size):** `kriv/compiler/src/lexer.rs` (`while`, `?`, `?.`, `??` tokens; no `KRV-E001` for `?`); `ast.rs` (`while` statement, safe/coalesce/conditional expressions, bare statement arms stored as block arms); `parser.rs` (`while`; statement `match` arm forms; `from` in field/parameter/local/binding/struct-literal positions; `?:`/`??` precedence and safe postfix forms; no `??=`); `checker/cond.rs` (`while` and `?:` conditions, match arm checks); `checker/stmts.rs` (`while`, `break`/`continue`, return paths, `needs`); `checker/exprs.rs` and `checker/types.rs` (safe access, `??`, `?:` typing, `KRV-E349`-`KRV-E352`); `checker/decls.rs` (`from` names, `KRV-E107` rule); `formatter.rs` (`while cond {`, bare statement arms as blocks, operator spacing and parentheses, no-space `?.`/`?.[i]`); `codegen.rs` (loop output, once-only base/left/condition and skipped tail/index/args); plus `kriv/spec/v1/errors.md`, `reference.md`, `reference-tokens.json`, `verify.mjs`, generated v1 `no-fix.md`/`counts.md`/`catalog_v1.rs`, `bench/reference/kriv-v1.md`, the new tests, and the example. Phase 1 measured 873 changed lines in hand-written compiler code (820 added, 53 deleted; 880 lines including the generated `catalog_v1.rs`), and 35 focused tests plus the updated `v1.rs` baseline test (36 total); these replace the planning estimate. The post-implementation audit also fixed `?:` parsing in `if`/`for`/`while`/`match` headers, removed unlisted `?:` branch narrowing, and reused `field_on_type` for plain field access. Plan wording change (2027-01-01): the locked `?.` sentence "A no-result method is allowed only as an expression statement." is replaced by "As in v0, a no-result method call has type `Null`; a safe call to one has type `Null` and may be used wherever `Null` is allowed, including expression statements." No diagnostic or error code changed; tests cover statement and value use.
   - **New error rows:** four no-fix rows `KRV-E349`-`KRV-E352`, plus the row changes in `KRV-E107`, `KRV-E333`, and the removal of `KRV-E344`. No new fix class, no repair fixture, and no stdlib line. `gen_tables_v1.mjs` writes the generated v1 files; `kriv/spec/v1/verify.mjs` passes.
5. **Design review:** before the dev measurement, a reviewer reads the delta, implementation, tests, example, and cost numbers and confirms the set keeps the Kriv strengths (explicit Bool conditions, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, structured errors, one formatter) and adds no form without a job. Record the confirmation in this plan and the progress log; fix any gap before the run.
6. **No clear regression (dev measurement):**
   - **Run plan:** fixed setting only: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, `fix` patches offered; same 25 dev tasks, no task or note edits; Kriv v1 mode (`--kriv-v1`, `bench/reference/kriv-v1.md`, the `kriv-v1` binary) with the full set active. Three repeat runs, like the baseline: reports `g1-core-syntax-repeat1-kriv-hy4-flash-nothinking` through `g1-core-syntax-repeat3-kriv-hy4-flash-nothinking`; work dirs `bench/runs/<report-name>`; run IDs `kriv-dev-g1-core-syntax-repeat<N>-hy4-flash-nothinking`; results folder `bench/results/g1/` (add it to [bench/results/README.md](../../../bench/results/README.md#folder-layout) when the reports land). Raw runs stay in `bench/runs/`; full reports go to the `bench-runs` release through `run`. Task notes stay as written: the dev notes for `json-patch-apply` and `shortest-path` still call `from` reserved; record that caveat with the reports. The locked held-out v2 `unified-diff-apply` `while` caveat stays on record; the suite is not edited.
   - **Baseline:** the M6 Phase 0 Kriv repeats in [dev-results.md](../../progress/dev-results.md#m6-phase-0-repeat-baseline-2026-12-23): mean final pass 90.7% (range 88.0-92.0%), mean one-try 61.3%. The stable-pass set is the 21 dev tasks that passed all three Phase 0 repeats (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`).
   - **Pass bar:** mean final pass over the three runs is at or above the low end of the baseline range, 88.0% (22/25): in the baseline range or better. Every stable-pass task that fails in any run has a found cause and a fix recorded before the keep decision. Audit every new failure and recovered task from the report JSON. A flat one-try rate does not block a keep.
   - **Clear regression and revert:** mean final pass below 88.0%, or any stable-pass failure without a found cause and a fix. Fix the cause and rerun with new report names, or revert the whole set. The set is all four forms: on a reject, revert every delta from the v1 files, regenerate the v1 tables, sync `bench/reference/kriv-v1.md`, rebuild, run the full checks, record the reports and reason, and set the set's status in [language-target.md](../../progress/language-target.md#target-features-in-order). Do not keep a clear regression, do not split the set, and do not retry a rejected set without a new plan.
   - **Held-out v2:** stays locked and is not run by this plan; do not tune to it or to dev task names.

## Phases

- **Phase 0 — scope, spec delta, tests, example, and cost (draft 2027-01-01; reviewed 2027-01-01):** this document. Docs-only; no code, spec, test, example, or run changes. The 2027-01-01 growth-gate review closed these gaps before code: `from` in variant-literal and pattern field names (`from: value`, `from: pat`) and the `KRV-E107` rule wording; `needs` collection from skipped `?.`/`??`/`?:` operands; the `KRV-E349` needed wording; the example formatter check running on temp copies; task-note caveats for the dev measurement; and the record updates for Phases 1-2 (root README example link, `kriv/spec/v1/README.md`, `bench/results/README.md`).
- **Phase 1 — implement the set in v1 files (done 2027-01-01; audit fixes 2027-01-01):** wrote the v1 reference, catalog, and generated tables; implemented the compiler changes, tests, and example; updated the v1 verifier checks and `v1.rs` baseline test; linked the example from root [README.md](../../../README.md); updated [kriv/spec/v1/README.md](../../../kriv/spec/v1/README.md) and the progress records; ran `node check.mjs v1-feature` and full `node check.mjs`; recorded measured reference tokens, changed-line count, test count, and example result in this plan and the progress log. The audit pass fixed `?:` headers, removed unlisted `?:` branch narrowing, reused `field_on_type`, and added runtime checks for base-once and skipped safe-call arguments. v0 stays frozen.
- **Phase 2 — design review, dev measurement, and decision:** run the design review, then the three pre-registered repeats at the fixed setting; record the runs in [dev-results.md](../../progress/dev-results.md), the reports in `bench/results/g1/`, and the folder and report rows in [bench/results/README.md](../../../bench/results/README.md); apply the growth gate and no-regression bar. On a keep, set the set to `kept` in [language-target.md](../../progress/language-target.md#target-features-in-order), update the records, and archive this plan. On a reject, revert the whole set, record the reason, set the set to `rejected`, and archive this plan with the reports.
- **Archive history:** the completed v1 plan is archived at [2027-01-01-v1-syntax-familiarity.md](2027-01-01-v1-syntax-familiarity.md); its spec deltas and reference draft stay in the v1 scope pages for this set.

## Stage goal and gates

This section owns the active stage's bars. For this growth plan: accept set 1 only when the growth gate in [language-target.md](../../progress/language-target.md#growth-gate) passes in full (exact spec delta, tests, example program, cost fits, design review, no clear regression as defined above). The standing performance keep rule and its bars stay as recorded in the archived v1 plan ([Stage goal and gates](2027-01-01-v1-syntax-familiarity.md#stage-goal-and-gates)); this plan schedules no performance experiments. The growth gate and the numeric run bar for this set are above; a flat one-try rate does not block a growth keep.

## Scope limits

- v0 stays frozen: do not edit v0 spec, reference, catalog, fixtures, v0 tests, task files, `bench/reference/kriv.md`, or kept reports.
- The set lands only in the v1 files named in [v1-scope.md](../../progress/v1-scope.md#v1-file-layout-locked); no new version scaffold is added. The v1 files implement the G1 core syntax set (Phase 1, not yet kept); v0 stays frozen.
- Do not split the set, add forms outside the delta, add alias layers, or add diagnostics/docs as a substitute. Do not retry rejected M6 work or rejected v0 fixes.
- Do not edit dev tasks, task notes, or locked held-out v2. Held-out v2 is not run by this plan.
- Fixed setting only; keep secrets out of files and raw runs out of git; link current counts to the ledgers instead of copying them.

## Next work block

1. **Run Phase 2.** Phase 1 is implemented and checked (2027-01-01); run the design review, then the three pre-registered dev repeats at the fixed setting, and apply the growth gate and no-regression bar.
2. **v1 stays open with no accepted feature** until this growth set passes the growth gate; the v0 Phase 0 baseline stays current and v0 stays frozen.
3. **Held-out v2 stays locked and is not run.** Do not tune to it.
