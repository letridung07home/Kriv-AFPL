# G4 — numbers and text (archived)

- **Status:** archived
- **Archived:** 2027-01-01
- **Outcome:** done (set kept)
- **Replaced by:** None
- **Original location:** `docs/progress/patch-plan.md`

## Phase 2 result (2027-01-01)

The design review confirmed the set before the measurement: it found the implementation follows the locked spec delta for all forms, keeps the Kriv strengths (explicit Bool conditions with no truthiness, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, structured errors, one formatter), adds no form without a job, confirms the v1-only budget change to 2,850 estimated tokens (v0 stays at 2,000) and the v1 reference fits, and confirms the `Json.Float` breaking-change decision and the finite-only `Float` choice (no NaN or Infinity; `/0` is `KRV-R002`, domain errors `KRV-R004`, overflow and range `KRV-R010`). It found no blocking gap; at review time no v0 file had changed versus pre-G4 commit `f5441a1` except the two recorded validation-only hidden reference solutions, and the Phase 2 records later updated only the v0 spec README pointer sentence. Non-blocking notes: the Phase 1 measured breakdown lists 101 spec and verifier lines while the current diff across the five hand-written v1 spec/verify files shows 166 changed lines (140 added, 26 deleted); the canonical Float formatter is duplicated in the compiler and runtime by the Phase 1 locality choice (drift risk only); stale Phase 2 wording in `kriv/spec/v1/README.md` was fixed in the Phase 2 records; the `errors.md` `KRV-E332` needed column uses shorthand while the checker emits the backticked list. Cost facts confirmed: reference 9,682 characters, 1,482 words, 2,848 estimated tokens of the 2,850 v1 budget (max 9,690 characters and 1,500 words; measured `cl100k_base` 2,818 and `o200k_base` 2,827); stdlib 78 signature lines (20 new, 3 updated); 58 focused tests in `v1_numbers_text.rs` plus the updated `v1.rs` baseline test; the 3-test example passes twice, is canonical, and is idempotent; `KRV-E362`, `KRV-R010`, and the row updates; no v0 rule or compiler file changed.

The three pre-registered dev repeats then ran at the fixed setting in Kriv v1 mode with the kept G1, G2, and G3 sets plus the full G4 set active, with report names `g4-numbers-text-repeat1-kriv-hy4-flash-nothinking` through `g4-numbers-text-repeat3-kriv-hy4-flash-nothinking` in `bench/results/g4/`.

| Run | One-try | Final pass | First draft | Mean fix rounds | Fix rounds | Fix success | Report |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Repeat 1 | 64.0% (16/25) | 84.0% (21/25) | 44.0% (11/25) | 1.32 | 33 | 48.5% (16/33) | [repeat 1](../../../bench/results/g4/g4-numbers-text-repeat1-kriv-hy4-flash-nothinking.md) |
| Repeat 2 | 68.0% (17/25) | 80.0% (20/25) | 44.0% (11/25) | 1.24 | 31 | 32.3% (10/31) | [repeat 2](../../../bench/results/g4/g4-numbers-text-repeat2-kriv-hy4-flash-nothinking.md) |
| Repeat 3 | 68.0% (17/25) | 80.0% (20/25) | 48.0% (12/25) | 1.24 | 31 | 38.7% (12/31) | [repeat 3](../../../bench/results/g4/g4-numbers-text-repeat3-kriv-hy4-flash-nothinking.md) |
| **Mean** | **66.7% (16.67/25)** | **81.3% (20.33/25)** | **45.3% (11.33/25)** | **1.27** | **31.7** | **40.0% (38/95)** | |
| Baseline (kept G3 Phase 2 mean) | 69.3% (17.33/25) | 85.3% (21.33/25) | 53.3% (13.33/25) | 1.19 | 29.7 | 42.7% (38/89) | [G3 Phase 2](../../progress/dev-results.md#g3-generics-interfaces-and-type-aliases-phase-2-2027-01-01) |
| Bar | — | mean ≥ 76.0% (19/25); each stable-pass failure needs a found cause and a fix | — | — | — | — | |

- **Growth gate:** exact spec delta (Phase 1); tests pass (58 focused tests plus the updated `v1.rs`; `node check.mjs` passed all 16 checks before the runs and after the records); example program (3 tests, canonical, idempotent); cost fits (reference inside the 2,850-token v1 budget; 3,505 hand-written changed lines; `KRV-E362` and `KRV-R010` plus the row updates); design review confirmed; and no clear regression (mean final pass 81.3% is inside the G3 baseline range 76.0-92.0% and meets the pass bar; every stable-pass failure has a found cause and a verified fix in [dev-results.md](../../progress/dev-results.md#g4-numbers-and-text-phase-2-2027-01-01)). All nine stable-pass failure occurrences (`chess-move-validator`, `cron-next`, and `next-birthday` in all three repeats) were solution-side bugs with verified fixes; no set or compiler change. The other failures (`json-patch-apply` in all three repeats, `eval-expr` and `mini-interpreter` in repeat 2/3) are on the four non-stable dev tasks.
- **Risk note:** `KRV-E350` is the top class cost (mean 8.54; 8.71 / 7.33 / 9.58). The new G4 codes `KRV-E362` and `KRV-R010` did not appear in any run. No final solution declared `Float`, used Float literals, `math.*`, or the `str` Float conversions; the character helpers (`is_digit`, `is_alpha`, `is_alphanumeric`, `is_space`) and scalar code points (`code_point`, `from_code_point`) appeared in final solutions in all three runs, including stable tasks. The mean final pass 81.3% is below the G3 mean 85.3% but inside the G3 baseline range; the repeat final passes are 84.0%, 80.0%, and 80.0%.
- **Decision:** keep the set. All forms stay in the v1 files with the 2,850-token v1 reference budget and `Json.Float`; set 4 is `kept` in [language-target.md](../../progress/language-target.md#target-features-in-order); the kept G4 Phase 2 mean is the current dev baseline (mean final pass 81.3%, mean one-try 66.7%, mean first draft 45.3%, mean fix rounds 1.27, fix success 40.0%), and the G3 Phase 2 mean is the prior baseline; held-out v2 was not run and stays locked.
- **Records:** [dev-results.md](../../progress/dev-results.md#g4-numbers-and-text-phase-2-2027-01-01), [bench/results/README.md](../../../bench/results/README.md), [progress-log.md](../../progress/progress-log.md), [language-target.md](../../progress/language-target.md#target-features-in-order).

## Original plan text

Status: Phase 1 done (2027-01-01); the set is implemented in the v1 files; Phase 2 (design review, dev measurement, and decision) next. Growth track, set 4 in [language-target.md](../../progress/language-target.md#target-features-in-order): decimal numbers (`Float`), math helpers, character and text helpers. This plan starts from the kept G1 core syntax set, the kept G2 functions and closures set, and the kept G3 generics, interfaces, and type aliases set in the next-version (v1) files and does not reopen them. All set work lands in the v1 files (`kriv/spec/v1/`, the `kriv-v1` binary, `bench/reference/kriv-v1.md`, new v1 tests and example); v0 stays frozen, and no task, note, or run file changes in Phase 0 or Phase 1 apart from the hidden-reference-solution compatibility fixes recorded in the Phase 1 record. Phase 0 is docs-only.

## Why this set

- **Set 4 of the growth order.** `Int` is the only number type. Decimal points are syntax errors; task notes say there is no `Float`, `NaN`, or `Infinity`. Text helpers do not cover character classes or scalar code points. Data and validation programs need decimals and basic text checks. Sets 1-3 are kept, so no dependency blocks this set.
- **One coherent design, not three unrelated additions.** `Float` is a finite IEEE 754 binary64 number with explicit conversions; math helpers cover common operations and handle range and domain failures with structured runtime errors; text helpers test ASCII character classes on one-scalar strings and convert between strings and Unicode scalar values. `Json` gains `Float(Float)` so decimal JSON values survive parse and stringify, and `List.sort` accepts `[Float]`.
- **Explicit numeric types, finite values only.** `Int` and `Float` never convert implicitly. `Float` has no `NaN` or `Infinity` values and no literals for them: division by zero fails `KRV-R002`, domain errors fail `KRV-R004`, and overflow or an out-of-range conversion fails `KRV-R010`. This matches the task notes' statement that `NaN` and `Infinity` do not exist and keeps equality and ordering total.
- **Text scope is exact and deterministic.** Character classes are ASCII (`0`-`9`, `A`-`Z`, `a`-`z`, ASCII whitespace) and return `false` for strings whose length is not one scalar. Scalar code-point helpers use Unicode scalar values and reject surrogates. There is no Unicode category table, regular expression engine, or locale rule.
- **Risks to close.** Binary64 rounding and formatting need one canonical rule; mixed numeric operations need clear errors; adding `Json.Float` changes exhaustive matches on `Json`; and the v1 reference is at 2,697 of 2,700 estimated tokens, so the plan measures the draft and sets a new v1-only budget before code.

## Set forms

1. **Decimal numbers (`Float`):** finite IEEE 754 binary64 values; `Float` literals with a fraction and/or exponent; `Float` type, arithmetic, ordering, equality, patterns, formatting, rendering, and `Json.Float`; conversions `math.to_float` and `math.to_int`; text conversions `str.from_float` and `str.parse_float`; `[Float]` in `List.sort`.
2. **Math helpers:** pure `math` namespace functions `abs`, `floor`, `ceil`, `round`, `sqrt`, `pow`, `min`, `max`, `to_float`, and `to_int` over `Float` (with `Int` input only for `to_float`).
3. **Character and text helpers:** ASCII character-class methods `String.is_digit`, `is_alpha`, `is_alphanumeric`, `is_space`, `is_upper`, and `is_lower`; scalar code-point methods and functions `String.code_point` and `str.from_code_point`.

The set is scoped, tested, and judged as one unit. Do not split it into single forms.

## Spec delta

The rules below are the exact delta on top of the kept G1 plus G2 plus G3 v1 spec. They use the current v1 reference, catalog, and stdlib as the base. A rule change needs an update to this plan before code.

### 1. `Float` type, literals, and numeric typing

- **Type:** `Float` is a built-in scalar type. Its values are finite IEEE 754 binary64 numbers. `NaN` and ±Infinity are not `Float` values and have no literals. `Float` is immutable like `Int`; it fits all normal type positions: annotations, parameters, results, struct and interface fields, lists, maps, nullable types, unions, generics, aliases, function types, and `Json.Float`.
- **Literal grammar:** a Float literal is one of:
  - digits `.` digits, with an optional exponent;
  - digits, with an exponent;
  - where exponent is `e` or `E`, an optional `+` or `-`, and one or more digits.
  A `.` or exponent is required, so `42` stays `Int`; `.5`, `1.`, `1e`, and `1e+` are not Float literals. `1..2` keeps its range lexing: `.` starts a fraction only when a digit follows it. No hex, binary, octal, underscores, or `Infinity`/`NaN` words are numeric literals.
- **Literal value and errors:** the lexer converts the literal to the nearest binary64 value, ties to even. A literal that rounds to a non-finite value reports `KRV-E362` at the literal (found = literal text, needed = `a finite Float literal`); a literal that rounds to zero (underflow) is allowed. `-1.5` is unary minus on `1.5`; `-0.0` is unary minus on `0.0` and has the negative-zero bit pattern. There is no unary plus.
- **Expressions and patterns:** Float literals are primary expressions and literal patterns. Unary `-` accepts `Int` or `Float`. `+`, `-`, `*`, and `/` accept two `Ints` or two `Floats`; `+` also joins two `String`s. `%` accepts two `Ints` only. `Int` and `Float` do not mix: `Int + Float`, `Float - Int`, comparisons, and arguments do not convert implicitly. Use `math.to_float` or `math.to_int`.
- **Ordering and equality:** `<`, `<=`, `>`, and `>=` accept two `Ints`, two `Floats`, or two `Strings`. Float ordering is numeric IEEE comparison; `-0.0` and `0.0` compare equal. `==` and `!=` accept matching types; `Float == Float` compares numeric values, so `-0.0 == 0.0` is true. `Int == Float` and `Float == Int` report `KRV-E319`. Lists, maps, structs, unions, and nullable types containing `Float` follow the normal structural equality rules; no Float value contains a function.
- **Ranges and indices:** `for i in a..b` bounds stay `Int`; a Float bound reports `KRV-E317` with operator `..` and needed `Int`. List and String indices stay `Int`; a Float index reports `KRV-E320`. `List.len`, `Map.len`, and `String.len` stay `Int`.
- **Evaluation order:** operands of every binary and unary numeric operator evaluate left to right once, exactly as for Int. A Float literal has no side effect. A pattern match evaluates the scrutinee once and tests Float literal patterns by numeric equality; literal matches still need `_` or a binding.
- **Runtime failures:**
  - Float `/` with a zero divisor (`0.0` or `-0.0`) reports `KRV-R002` (`division by zero`), like Int `/0` and `%0`. `0.0 / 0.0` reports `KRV-R002`.
  - A finite Float operation (`+`, `-`, `*`, `/`) whose result would be ±Infinity or NaN reports `KRV-R010` (`number out of range`) at that expression. Underflow to zero and subnormal results are allowed.
  - Negative zero is preserved by literals, unary minus, and IEEE arithmetic. It compares equal to `0.0`; rendering keeps its sign (`-0.0`).
- **Canonical Float text:** one format is shared by `str.from_float`, Float rendering in test failures, and `Json.Float` in `json.stringify`:
  - Use the shortest decimal digits that round-trip to the same binary64 value.
  - Use plain decimal for `0` and for magnitudes with `1e-4 <= |x| < 1e15`, and scientific notation otherwise. Plain form has at least one digit before `.` and at least one digit after `.` (`1.5`, `1000.0`, `0.0001`). Scientific form is `d.dddde±n` with at least one digit after `.`, a lowercase `e`, an explicit `+` or `-`, and no leading zeros in the exponent (`1.0e+15`, `1.5e-5`).
  - Prefix `-` when the sign is negative, including `-0.0`; `0.0` and `-0.0` are the zero cases.
  - The text always contains `.` or `e`, is accepted by `str.parse_float`, and formatting twice is identical.
- **Formatter:** Float literals and Float literal patterns print in the canonical Float text above (`1.50` becomes `1.5`, `1e3` becomes `1000.0`, `1e20` becomes `1.0e+20`). Unary minus stays a unary operator, so `-0.0` prints `-0.0`. All other formatting rules, spacing, indentation, and blank lines stay unchanged; formatting twice is identical.
- **Conversions:**
  - `math.to_float(n: Int) -> Float` converts to the nearest binary64 value, ties to even; it never fails and may lose precision above 2^53.
  - `math.to_int(x: Float) -> Int` truncates toward zero (`3.9` to `3`, `-3.9` to `-3`). If the truncated value is outside the 64-bit signed Int range, it fails with `KRV-R010`. `-9223372036854775808.0` is in range; `9223372036854775808.0` is not.
- **Text conversion:** `str.from_float` implements the canonical text above. `str.parse_float(s: String) -> Float | Null` accepts optional leading `-`, one or more digits, optional `.` and one or more digits, and optional exponent (`e`/`E`, optional sign, one or more digits); it accepts integer-looking text such as `"42"` as a Float. It rejects spaces, a leading `+`, `_`, `NaN`, `Infinity`, `1.`, and `.5`, and returns `null` for malformed text or a value that rounds to a non-finite value. Negative zero text preserves the sign.
- **`Json` change:** the built-in union becomes `Json = Null | Bool(Bool) | Int(Int) | Float(Float) | Str(String) | Arr([Json]) | Obj(Map<Json>)`. `Json.Float(x)` is a normal built-in union variant and pattern. This is an intentional breaking change in v1: exhaustive matches on `Json` must add a `Json.Float` arm. Existing `Json.Int` construction and tests stay valid.
  - `json.parse`: strict RFC 8259. A number token with no fraction and no exponent is `Json.Int` when in Int range; an integer token outside Int range returns `null` (unchanged rule). A number token with a fraction or exponent is `Json.Float` when finite; a non-finite result returns `null`. Duplicate object keys, whitespace, strings, and all other existing rules stay unchanged.
  - `json.stringify`: `Json.Float(x)` writes the canonical `str.from_float(x)` text, which is valid JSON and always finite. `Json.Int` still writes a decimal integer, so `Json.Float(1.0)` writes `1.0`, not `1`. Indentation, order, escaping, and `indent < 0` (`KRV-R004`) stay unchanged.
- **List sort:** `List.sort()` accepts `[Int]`, `[Float]`, and `[String]`: ascending numeric order for Int and Float, scalar order for String; stable as before. Other element types report `KRV-E332` with needed `` `[Int]`, `[Float]`, or `[String]` ``. `List.sort_by`, `map`, `filter`, and `fold` are unchanged.

### 2. Math helpers

All math helpers are pure functions in the reserved `math` namespace and add no `needs` capabilities. All take and return `Float` unless noted.

- `math.abs(x)` — absolute value; `abs(-0.0)` is `0.0`. Never fails.
- `math.floor(x)` — largest integral Float `<= x`. Never fails.
- `math.ceil(x)` — smallest integral Float `>= x`. Never fails.
- `math.round(x)` — nearest integral Float; ties go away from zero (`2.5` to `3.0`, `-2.5` to `-3.0`). Never fails.
- `math.sqrt(x)` — non-negative square root; `x < 0` fails with `KRV-R004` (`invalid argument to math.sqrt: negative input`). `sqrt(-0.0)` is `-0.0`.
- `math.pow(x, y)` — `x` raised to `y`; `0.0^0.0` is `1.0`, and a negative base with an integral Float exponent uses the normal sign rule. A negative base with a non-integral exponent or a zero base with a negative exponent fails with `KRV-R004` (`invalid argument to math.pow: domain error`). A finite-domain result that overflows to a non-finite value fails with `KRV-R010`.
- `math.min(a, b)` — the smaller argument; when equal, return `a`. `math.max(a, b)` — the larger argument; when equal, return `a`. Both never fail. `-0.0` and `0.0` are equal, so the tie rule decides the returned sign.
- `math.to_float(n: Int)` and `math.to_int(x)` follow section 1. `to_int` range failure is `KRV-R010`.

`min` and `max` remain the top-level Int functions; there is no overloading or implicit conversion. Use `math.min` and `math.max` for Float.

### 3. Character and text helpers

All helpers are pure and add no capabilities. Character classes are ASCII and act on exactly one Unicode scalar: for an empty or multi-scalar String, every class helper returns `false` without failing.

- `String.is_digit() -> Bool` — true when `s` is one ASCII digit `0`-`9`.
- `String.is_alpha() -> Bool` — true when `s` is one ASCII letter `A`-`Z` or `a`-`z`.
- `String.is_alphanumeric() -> Bool` — true when `s` is one ASCII letter or digit.
- `String.is_space() -> Bool` — true when `s` is one ASCII whitespace scalar: U+0009 through U+000D (tab, LF, VT, FF, CR) or U+0020 (space). This is ASCII whitespace; `String.trim` keeps its existing Unicode White_Space rule.
- `String.is_upper() -> Bool` — true when `s` is one ASCII uppercase letter `A`-`Z`.
- `String.is_lower() -> Bool` — true when `s` is one ASCII lowercase letter `a`-`z`.
- `String.code_point(i: Int) -> Int` — the Unicode scalar value at scalar index `i`; the same bounds as `s[i]`, with out of range reporting `KRV-R003` (`index out of range: {i} for length {n}`).
- `str.from_code_point(code: Int) -> String` — a one-scalar String for a Unicode scalar value. Valid values are `0` through `0x10FFFF`, excluding the surrogate range `0xD800` through `0xDFFF`; any other value fails with `KRV-R004` (`invalid argument to str.from_code_point: invalid scalar`). `"é".code_point(0) == 233` and `str.from_code_point(233) == "é"`.

Existing String helpers (`len`, indexing, `contains`, `starts_with`, `ends_with`, `index_of`, `slice`, `split`, `trim`, `to_lower`, `to_upper`) are unchanged. Case class helpers are ASCII even though `to_lower` and `to_upper` keep their Unicode rule.

### 4. Formatter, keywords, catalog, reference, and budget changes

- **Formatter:** see section 1. No whitespace or layout rule changes beyond canonical Float literals and Float literal patterns. All helper calls format as ordinary member or namespace calls with the existing spacing.
- **Keyword list:** unchanged. `Float` is a built-in type name; `math` is a reserved stdlib namespace, not a keyword. `NaN` and `Infinity` are not keywords or literals.
- **Reserved names:** `Float` joins the built-in type names and `math` joins the stdlib namespaces in the reference Modules line. Declaring `math` as a top-level name continues to report `KRV-E107`.
- **Reference and budget:** the v1 reference replacement is the full draft at the end of this plan ("Reference draft (full v1 reference with G4)"). It changes the Lexical Float literal sentence; the Types `Float` entry and `Json` union; Memory immutability, Float ordering/equality/rendering; Expressions operators and Float literal example; the Formatter Float rule; and the Modules reserved namespace list. Measured including the final newline: **9,682 characters, 1,482 words, estimated 2,848 tokens** by `ceil(chars / 3.4)`; the kept G3 reference measures 9,168 characters, 1,413 words, estimated 2,697 tokens. Delta: **+514 characters, +69 words, +151 estimated tokens**. Current v1 reference size and gate headroom are in [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md).
- **Token gate change (v1 only):** raise the v1 reference budget from 2,700 to **2,850 estimated tokens** (maximum 9,690 characters); keep the 1,500-word limit. The draft fits with 8 characters, 18 words, and 2 estimated tokens to spare. Reason: the set needs 514 more characters for `Float` rules, `Json.Float`, and exact numeric and formatter limits; fitting the old 2,700 budget would require cutting 502 characters (about 148 estimated tokens) from the draft and would drop or blur rules. The cap is v1-only; the v0 gate stays at 2,000. Phase 1 changes `V1_TOKEN_BUDGET = 2850` in [kriv/spec/v1/spec_sources.mjs](../../../kriv/spec/v1/spec_sources.mjs), the v1 reference budget check and label in [kriv/spec/v1/verify.mjs](../../../kriv/spec/v1/verify.mjs), the ledger display and v1 README budget sentence, and the current v1 README text; v0 files do not change. Phase 1 also re-measures `cl100k_base` and `o200k_base` into `kriv/spec/v1/reference-tokens.json`. If set 4 is rejected, Phase 2 reverts the budget and labels to 2,700.
- **Stdlib:** [kriv/spec/v1/stdlib.md](../../../kriv/spec/v1/stdlib.md) gets **20 new signature lines** and **3 updated lines**:
  - Pure functions: add `str.from_float(x: Float) -> String`, `str.parse_float(s: String) -> Float | Null`, and `str.from_code_point(code: Int) -> String` after `str.parse_int`.
  - New `## Math` section after Pure functions: add `math.abs`, `math.floor`, `math.ceil`, `math.round`, `math.sqrt`, `math.pow`, `math.min`, `math.max`, `math.to_float`, and `math.to_int` (10 lines).
  - String section: add `String.is_digit`, `is_alpha`, `is_alphanumeric`, `is_space`, `is_upper`, `is_lower`, and `code_point` after `String.to_upper` (7 lines).
  - Update `json.parse` and `json.stringify` lines for `Json.Float`; update `List.sort` for `[Float]` and the `KRV-E332` needed text.
  - Exact lines and rules are below in "Stdlib additions". Phase 1 rewrites `kriv/spec/v1/stdlib.md`, updates the v1 stdlib check in `kriv/spec/v1/verify.mjs` to expect the v0 stdlib plus the G2 four helpers plus these G4 lines, and regenerates `kriv/compiler/src/stdlib_v1.rs`. Stdlib size grows from 8,984 to 11,216 characters (+2,232) and from 58 to 78 signature lines; v0 stdlib stays frozen.
- **Error catalog:** [kriv/spec/v1/errors.md](../../../kriv/spec/v1/errors.md) gets one new compile no-fix row and one new runtime row after `KRV-E361` and `KRV-R009` (no number reuse; `KRV-E343`-`KRV-E348` stay absent):
  - `KRV-E362`: message `number literal out of range`; found: the Float literal text; needed: `a finite Float literal`; place: the literal; state `no-fix`; reason: Float is finite IEEE 754 binary64, so a literal that rounds to a non-finite value is not valid; use a smaller literal. No fix class, no repair fixture.
  - `KRV-R010`: message `number out of range`; raised by: Float `+`/`-`/`*`/`/` overflow, `math.*` non-finite results, and `math.to_int` outside Int range; state `no-fix`; reason: the value is outside the finite Float or Int range; check the operand or use a smaller value.
  - Row updates (templates and states unchanged unless named):
    - `KRV-R002`: raised-by list adds Float `/` with a zero divisor (`0.0` or `-0.0`); message and reason stay.
    - `KRV-R003`: raised-by list adds `String.code_point`; detail stays `{i} for length {n}`.
    - `KRV-R004`: raised-by list adds `math.sqrt`, `math.pow`, and `str.from_code_point`; details are the exact messages in sections 2 and 3.
    - `KRV-E317`: rule notes mixed Int/Float operands and Float range bounds; needed text is `two Ints, two Floats, or two Strings` for `+` and comparisons, `two Ints or two Floats` for `-`, `*`, `/`, `two Ints` for `%`, `Int or Float` for unary `-`, and `Int` for `..`. The `KRV-E318` template still describes its String+Int fix case; Float cases use `KRV-E317`.
    - `KRV-E318`: template, found→needed, state, and fix behavior stay unchanged. Its rule notes that the message names Int and String because the fix applies to `String + Int` / `Int + String`; `+` also accepts two Floats, while mixed Int/Float and Float/String expressions report `KRV-E317`. The frozen v0 repair fixture stays exact for the v1 catalog; no new fix class or fixture.
    - `KRV-E319`: rule notes that Int and Float are distinct types and matches must agree; no conversion is added.
    - `KRV-E332`: needed text for `sort` becomes `` `[Int]`, `[Float]`, or `[String]` ``; `join` stays `` `[String]` ``.
    - `KRV-E107`: reason notes `math` is a reserved stdlib namespace and `Float` is a built-in type name.
    - `KRV-E341`: rule notes that `number` still fixes to `Int`; `Float` has no TypeScript name mapping.
  - No new fix class, no repair fixture, and no retired code reuse. `gen_tables_v1.mjs` writes the generated v1 files; `kriv/spec/v1/verify.mjs` passes.
- **Generated files and sync:** `gen_tables_v1.mjs` writes `catalog_v1.rs`, `stdlib_v1.rs`, `kriv/spec/v1/no-fix.md`, and `kriv/spec/v1/counts.md`. `bench/reference/kriv-v1.md` is synced to the v1 reference plus the v1 stdlib. v0 generated files (`catalog.rs`, `stdlib.rs`, v0 no-fix list and counts ledger) do not change.
- **Scope limits inside the delta:** no `NaN` or Infinity values, literals, or helpers; no implicit Int/Float conversion; no arbitrary-precision decimal or money type; no hex/binary/octal/underscores/leading-dot/trailing-dot Float literals; no `%` on Float; no Float ranges or indices; no `as` casts; no unary plus; no octal escapes; no `Float` methods beyond the named `math` and `str` helpers; no trig, log, exp, or random Float helper; no overloaded top-level `min`/`max`; no Unicode character classes (ASCII only); no regex, `replace`, padding, slicing by code point beyond `code_point`, or locale rules; no changes to `String.trim`/`to_lower`/`to_upper`; no new keywords; no `Json` number stringification of non-finite values; no v0 edits; and no task, note, or held-out edits, except the hidden-reference-solution compatibility fixes recorded in the Phase 1 record.

## Stdlib additions

These are the exact new and changed v1 stdlib lines (20 new signature lines, 3 updated lines). Insert the three pure functions after `str.parse_int`; insert the `## Math` section between Pure functions and String; insert the seven String methods after `String.to_upper`.

```markdown
- `str.from_float(x: Float) -> String` — canonical finite decimal text: shortest round-trip digits; plain decimal for `0` and `1e-4 <= |x| < 1e15`, else lowercase `e` with explicit sign; always includes `.` or `e`; `-0.0` prints `-0.0`.
- `str.parse_float(s: String) -> Float | Null` — optional leading `-`, digits, optional `.` and digits, optional exponent (`e`/`E`, optional sign, digits); no spaces, leading `+`, `_`, `NaN`, or `Infinity`; `null` if malformed or not finite.
- `str.from_code_point(code: Int) -> String` — one-scalar String for Unicode scalar value `code` (`0` to `0x10FFFF`, excluding `0xD800` to `0xDFFF`); invalid: KRV-R004.
```

```markdown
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
```

```markdown
- `String.is_digit() -> Bool` — true when `s` is one ASCII digit `0`-`9`.
- `String.is_alpha() -> Bool` — true when `s` is one ASCII letter `A`-`Z` or `a`-`z`.
- `String.is_alphanumeric() -> Bool` — true when `s` is one ASCII letter or digit.
- `String.is_space() -> Bool` — true when `s` is one ASCII whitespace scalar (U+0009 to U+000D, U+0020).
- `String.is_upper() -> Bool` — true when `s` is one ASCII uppercase letter `A`-`Z`.
- `String.is_lower() -> Bool` — true when `s` is one ASCII lowercase letter `a`-`z`.
- `String.code_point(i: Int) -> Int` — Unicode scalar value at scalar index `i`; out of range: KRV-R003.
```

Updated existing lines:

```markdown
- `json.parse(text: String) -> Json | Null` — strict RFC 8259 JSON. Returns `null` when the text is not valid JSON, an integer token is outside Int range, or a number token is not finite. Integer tokens in Int range are `Json.Int`; tokens with a fraction or exponent are `Json.Float`. Text `null` returns `Json.Null`. Duplicate object keys: the last value wins and the key keeps its first position.
- `json.stringify(v: Json, indent: Int) -> String` — valid JSON text, no trailing newline. `Json.Float(x)` writes `str.from_float(x)`. `indent == 0`: compact, no spaces (`{"a":1}`). `indent > 0`: newlines and exactly `indent` spaces per level; each object member is on its own line as `"key": value`, separated by `,` at the end of the line; the closing `}` is indented like the line that holds the opening `{`; arrays put one element per line the same way; `{}` and `[]` stay on one line. Map keys keep insertion order. Strings escape `\" \\ \b \f \n \r \t` and other scalars below U+0020 as `\u00xx` (lowercase hex). `indent < 0` fails with KRV-R004.
- `List.sort()` — in place, stable, ascending (Int and Float numeric, String by scalar order). Only `[Int]`, `[Float]`, and `[String]`; other element types: KRV-E332.
```

## Reference draft (full v1 reference with G4)

Phase 1 writes this text to `kriv/spec/v1/reference.md`. It measures 9,682 characters, 1,482 words, and 2,848 estimated tokens (including the final newline).

```markdown
# Kriv v1 reference

Kriv compiles to C and a native binary. Pure unless `needs`. Stdlib: `spec/stdlib.md`.

## Lexical

UTF-8, LF; comments `#` to line end. Names `[A-Za-z_][A-Za-z0-9_]*` (`_` wildcard). Keywords are reserved except `from`: field, parameter or local name (not top-level). Int literals decimal digits; Float literals: digits, optional `.` fraction, optional `e`/`E` exponent, at least one (`1.5`, `1e3`; no `1.`/`.5`); non-finite KRV-E362. Strings: double quotes, escapes `\" \\ \n \t \r`; single quotes not strings (KRV-E002). No semicolons (KRV-E006); one statement per line.

Keywords: `fn` `type` `interface` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in` `break` `continue` `return` `fail` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`

## Types

`Int` (64-bit signed, wrapping; `/` truncates to zero, `%` keeps dividend sign; `/0`/`%0` fail), `Float` (finite IEEE binary64; no NaN/Infinity; `/0` KRV-R002; overflow KRV-R010), `Bool`, `String` (immutable Unicode scalars, scalar order), `Null` (`null`), `[T]` mutable list, `Map<V>` (String keys, insertion order), structs, tagged unions, `T | Null` (nullable; only union), function types `fn(T, ...) -> R` (omit `-> R` for no result; optional `needs { caps }`, pure if omitted; a value fits an expected function type when its needs are a subset; `(fn(T) -> R) | Null` and `fn(T) | Null` are nullable). Generic types (`type Box<T> = { value: T }`), `interface I<T> { f: T }`, and type arguments `Box<Int>` are nominal; bare `T` is a type parameter. Alias `type A = T` is transparent (printed expanded; cycles KRV-E357); a `type` RHS of form `T | Null` is an alias, any other `|` a union. Interface `I` is a field set usable only as a generic function type-parameter bound `T: I` (as a type KRV-E356); a struct fits `I` when all `I` fields fit. Duplicate/reserved type parameters: KRV-E108/KRV-E107; wrong arity: KRV-E112.

Built in: `Json = Null | Bool(Bool) | Int(Int) | Float(Float) | Str(String) | Arr([Json]) | Obj(Map<Json>)`. Stdlib types: `HttpRequest`, `HttpResponse`, opaque `Tcp`. `Json.Null` is JSON null; `null` has type `Null`.

Exported top-level `type`/`interface`/`fn` may refer to each other in any order. Struct `type P = { x: Int, y: Int }`: `P { x: 1, y: 2 }`. Union `type Side = White | Black` or `type Res = Ok { value: Json } | Err(String)`: qualified variants `Side.White`, `Res.Ok { value: v }`, `Res.Err("bad")`. Generic literals take type arguments (`Box<Int> { value: 1 }`, `Maybe<Int>.Some(x)`); patterns omit them (`Maybe.Some(x)`), by the scrutinee. Aliases expand in types, literals, patterns. Generic types and functions memoize; max 64 per declaration (KRV-E360).

## Memory

Int/Float/Bool/Null/String are immutable. List/Map/struct/union and closures are ref-counted heap values; assignment/argument passing copy the handle; mutations are shared; closures capture by reference; each `let` execution and `for` iteration is a fresh binding; cycles allowed and not freed. Generic code monomorphizes; aliases/bounds have no runtime form. `==` and `!=` compare structurally (maps: same keys, any order; unions: same variant and payloads; never function-containing types, KRV-E354); on a cycle `==` fails (KRV-R009). `< <= > >=` take two Ints, two Floats, or two Strings; `==` needs matching types (or `T | Null` against `Null`); Float `==` is numeric and renders via `str.from_float`.

## Expressions

Precedence low→high: `?:` (right); `??` (right); `or`; `and`; `== !=`; `< <= > >=`; `+ -`; `* / %`; unary `-` `not`; postfix `.name`, `?.name`, `(args)`, `?.name(args)`, `[i]`, `?.[i]`; primary. `+ - * /` take matching Ints or Floats (`+` joins Strings too); `%` is Int only; unary `-` takes Int or Float; no implicit conversion (`math.to_float`, `math.to_int`). `and`/`or` short-circuit. Conditions are Bool; no truthiness.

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

`kriv fmt`: 2-space indent; one statement per line; `{` ends line; `} else {`; `while cond {`; match arms one per line, trailing comma; bare statement arms become blocks; single spaces around binary operators, `??`, `?`/`:` in `?:`, after `,`/`:`; none in `?.`, `?.[i]`; parameter/argument/list/map/struct/needs lists never wrap; type declarations one line; no column alignment; one blank line between top-level items, none in blocks; LF, final newline; statement order kept. Anonymous function bodies format as blocks; function types print canonically, with parentheses around a nullable function with a result. Generic parameter/argument lists, interfaces, and aliases stay on one line; patterns omit type arguments. Float literals/patterns print canonically as `str.from_float`. Formatting twice is identical.
```

## Tests

New tests live in `kriv/compiler/tests/v1_numbers_text.rs` (new file). Update `kriv/compiler/tests/v1.rs`: its baseline test must assert the G1 plus G2 plus G3 plus G4 v1 state (v1 reference has `Float`, Float literals, `Json.Float`, and the `math` namespace; the v1 keyword list is unchanged; the v1 catalog has `KRV-E362` and `KRV-R010`; the v1 stdlib has 78 signature lines); the v1 token budget is checked by `kriv/spec/v1/verify.mjs` and the generated v1 counts ledger. Tests assert exact error sets (code, state, found, needed, message, no-fix reason, and fix patch where present), runtime evaluation order, formatter output and idempotence, and v1 task validation. The planned list is 58 focused tests:

- **Lexer, literals, formatter, and spec baseline (8 tests):** Float literal forms (`1.5`, `1e3`, `1E3`, `1.5e-2`, `0.0`, `1e-400` as zero), no Float for `1..2` range, no `1.`/`.5`, malformed `1e`/`1e+` as syntax errors, and out-of-range literal `1e400` as exact `KRV-E362` (found, needed, place, reason); `-0.0` and unary minus; Float literal patterns and canonical formatting (`1.50` to `1.5`, `1e3` to `1000.0`, `1e20` to `1.0e+20`, `-0.0`), formatter idempotence; spec/catalog/keyword/stdlib/budget baseline and unchanged v0 (v0 still rejects Float syntax and has no Float type or `Json.Float`).
- **Numeric typing and errors (10 tests):** Int and Float are distinct (`let x: Float = 1`, `let n: Int = 1.5`, `Int == Float`, Float arguments for Int parameters, Int arguments for Float parameters); mixed `+ - * /` and comparisons report exact `KRV-E317` found/needed; Float `%` report `KRV-E317`; unary minus on Float works and on String reports `KRV-E317`; Float range bounds and list/String indices report `KRV-E317`/`KRV-E320`; String+Float is `KRV-E317` while String+Int remains `KRV-E318` with its existing template and fix patch; Float in annotations, parameters, results, structs, interfaces, lists, maps, unions, nullable types, aliases, and generics; Float literal pattern exhaustiveness; `List.sort` on `[Float]`, `[Int]`, `[String]`, and `[Bool]` (`KRV-E332` with updated needed); no implicit conversion codes.
- **Runtime arithmetic, equality, and order (9 tests):** left-to-right operand evaluation once for Float `+ - * /`, comparisons, unary minus, and mixed errors; Float `/` by `0.0` and `-0.0` as exact `KRV-R002`; overflow (`1e308 * 10.0`) as exact `KRV-R010`; underflow to zero and subnormal results; negative zero sign, equality `-0.0 == 0.0`, list/struct/union equality with Float, ordering `-0.0` vs `0.0`; test failure rendering uses `str.from_float` and diff paths still work; `math.to_float` rounding of large Ints; `math.to_int` truncation and exact range boundaries (`-9223372036854775808.0` allowed, `9223372036854775808.0` and huge values `KRV-R010`); literal, arithmetic, and conversion failures at correct lines.
- **Math helpers (8 tests):** `abs`, `floor`, `ceil`, `round` (ties away from zero, negative values, `-0.0`), `min`/`max` (including equal values returning `a` and zero signs); `sqrt` normal, `sqrt(-0.0)`, and negative input exact `KRV-R004`; `pow` normal, `0.0^0.0 == 1.0`, negative base integer exponent, negative base fractional exponent exact `KRV-R004`, zero base negative exponent exact `KRV-R004`, overflow exact `KRV-R010`; `math.to_float` and `math.to_int` behavior and failures; all math calls pure and usable in tests and functions; `min`/`max` top-level Int functions unchanged.
- **Float text and JSON (8 tests):** `str.from_float` canonical output at plain/scientific thresholds (`0.0`, `-0.0`, `1.5`, `1000.0`, `0.0001`, `1.0e+15`, `1.5e-5`), round-trip with `str.parse_float`; `str.parse_float` valid/invalid table (leading `-`, integer-looking, fraction, exponent, leading zeros, spaces, leading `+`, `_`, `NaN`, `Infinity`, `1.`, `.5`, overflow null, underflow zero, negative zero); `Json.Float` construction, pattern, equality, and `Json.Float(1.0) != Json.Int(1)`; `json.parse` rules for integer tokens in range, decimals, exponent tokens, out-of-range integer null, non-finite null, top-level `null`; `json.stringify` for `Json.Float` canonical text, integers, indentation, escaping, and `indent < 0`; parse/stringify round-trips for nested objects and arrays; `read_config`-style decimal rejected as `Json.Int` but accepted as `Json.Float` when the code asks for it; exact `Json` exhaustiveness error `KRV-E313` when the `Json.Float` arm is missing.
- **Character and text helpers (8 tests):** each of `is_digit`, `is_alpha`, `is_alphanumeric`, `is_space`, `is_upper`, `is_lower` for true cases, false cases, empty and multi-scalar strings, and non-ASCII digits/letters/spaces returning false; ASCII whitespace set U+0009-U+000D and U+0020; `String.code_point` at first, middle, last, and out-of-range exact `KRV-R003`; `str.from_code_point` for ASCII, `é`, U+0000, U+10FFFF, and invalid negative, surrogate, and above-maximum values as exact `KRV-R004`; code-point round-trip and `s[i]` equivalence; existing String methods and Unicode `trim`/`to_lower`/`to_upper` unchanged; helper purity and errors not cascading.
- **Catalog, errors, example, and validation (7 tests):** exact new rows `KRV-E362` and `KRV-R010` (message, found/needed where present, state, reason); updated rows `R002`, `R003`, `R004`, `E317`, `E318`, `E319`, `E332`, `E107`, `E341`; independent errors reported together and no cascades on mixed Int/Float expressions; formatter edge cases with Float literals, patterns, comments, and idempotence; v0 gating and unchanged v0 spec/catalog/default binary; the example program test below (all files pass twice in normal and reverse order and are formatter-canonical and idempotent); task validation (`validate-dev-kriv-v1`, heldout and heldout-v2 Kriv v1 validation, plus v0 and TypeScript validation) and generated-table check (`gen_tables_v1.mjs` leaves all v1 generated files matching and `kriv/spec/v1/verify.mjs` passes).

Checks for the implemented set: `node check.mjs v1-feature` (whitespace, Rust tests, release build, v0 spec, v1 spec, dev validation in Kriv v1 mode), then full `node check.mjs` before the dev measurement. `node kriv/compiler/tools/gen_tables_v1.mjs` must leave the generated v1 files matching the v1 sources; `node kriv/spec/verify.mjs` must still pass unchanged; no v0 spec, catalog, fixture, v0 test, task, note, or report file may change.

## Example program

Location (added in Phase 1): `kriv/examples/v1-numbers-text/metrics.kriv` and `kriv/examples/v1-numbers-text/app.kriv`. It is a small program that uses the set together: Float arithmetic and math helpers, Float text conversion and parsing, ASCII character classes, Unicode scalar code points, `Json.Float` parse/stringify, and `[Float]` sorting. The three tests pass with `kriv-v1 test` (twice, in normal and reverse order), and both files are formatter-canonical and idempotent. The example test works on temp copies so it never rewrites the repository example.

`metrics.kriv`:

```kriv
fn round2(x: Float) -> Float {
  return math.round(x * 100.0) / 100.0
}

fn format_rate(x: Float) -> String {
  return str.from_float(round2(x)) + "%"
}

fn parse_rate(text: String) -> Float | Null {
  let trimmed = text.trim()
  if trimmed.len == 0 {
    return null
  }
  let value = str.parse_float(trimmed)
  if value == null {
    return null
  }
  if value < 0.0 or value > 1.0 {
    return null
  }
  return value
}

fn digits_only(text: String) -> Bool {
  if text.len == 0 {
    return false
  }
  for i in 0..text.len {
    if not text[i].is_digit() {
      return false
    }
  }
  return true
}

fn shift_code(text: String, delta: Int) -> String {
  let code = text.code_point(0) + delta
  return str.from_code_point(code)
}
```

`app.kriv`:

```kriv
import { digits_only, format_rate, parse_rate, round2, shift_code } from "./metrics.kriv"

fn main() {
  let _ = format_rate(0.125)
}

test "float numbers and math" {
  expect 1.5 + 2.25 == 3.75
  expect 1.0e+15 > 999999999999999.0
  expect 2.0 * 3.5 == 7.0
  expect 7.0 / 2.0 == 3.5
  expect -1.5 == 0.0 - 1.5
  expect -0.0 == 0.0
  expect math.abs(-4.5) == 4.5
  expect math.floor(2.7) == 2.0
  expect math.ceil(2.1) == 3.0
  expect math.round(-2.5) == -3.0
  expect math.sqrt(9.0) == 3.0
  expect math.pow(2.0, 3.0) == 8.0
  expect math.min(1.5, 2.5) == 1.5
  expect math.max(1.5, 2.5) == 2.5
  expect math.to_float(3) == 3.0
  expect math.to_int(3.9) == 3
  expect math.to_int(-3.9) == -3
  expect str.from_float(round2(1.236)) == "1.24"
}

test "text helpers and code points" {
  expect "5".is_digit()
  expect not "x".is_digit()
  expect not "12".is_alpha()
  expect "Z".is_upper()
  expect "z".is_lower()
  expect "a".is_alphanumeric()
  expect "\t".is_space()
  expect digits_only("2048")
  expect not digits_only("20.48")
  expect "é".code_point(0) == 233
  expect str.from_code_point(233) == "é"
  expect shift_code("A", 1) == "B"
  expect str.from_float(1.5) == "1.5"
  expect str.parse_float("2.5") == 2.5
  let bad = str.parse_float("2.5 ")
  expect bad == null
  let rate = parse_rate(" 0.075 ")
  if rate == null {
    fail "invalid rate"
  }
  expect rate == 0.075
  expect format_rate(1.236) == "1.24%"
}

test "float JSON and sorting" {
  let parsed = json.parse("{\"rate\":0.075,\"label\":\"tax\"}")
  if parsed == null {
    fail "invalid json"
  }
  let rate = 0.0
  let label = ""
  match parsed {
    Json.Obj(obj) => {
      let r = obj.get("rate")
      if r == null {
        fail "missing rate"
      }
      match r {
        Json.Float(value) => {
          rate = value
        },
        _ => {
          fail "rate is not Float"
        },
      }
      let l = obj.get("label")
      if l == null {
        fail "missing label"
      }
      match l {
        Json.Str(text) => {
          label = text
        },
        _ => {
          fail "label is not Str"
        },
      }
    },
    _ => {
      fail "not an object"
    },
  }
  expect rate == 0.075
  expect label == "tax"
  expect json.stringify(Json.Float(1.5), 0) == "1.5"
  let parsed_float = json.parse("80.5")
  if parsed_float == null {
    fail "invalid float json"
  }
  match parsed_float {
    Json.Float(value) => {
      expect value == 80.5
    },
    _ => {
      fail "not a Float"
    },
  }
  let values: [Float] = [2.5, 1.0, 2.5, -3.5]
  values.sort()
  expect values == [-3.5, 1.0, 2.5, 2.5]
}
```

## Cost checks (growth gate)

1. **Exact spec delta:** written above; Phase 1 follows it without rule changes. The reference replacement is the full draft above.
2. **Tests pass (Phase 1 done 2027-01-01; validation compatibility fixes 2027-01-01):** 58 focused tests in `kriv/compiler/tests/v1_numbers_text.rs` plus the updated `kriv/compiler/tests/v1.rs` baseline test pass; the example test passes. The `json-patch-apply` dev hidden reference solution first failed `validate-dev-kriv-v1` with `KRV-E313` (exhaustive `Json` match without a `Float` arm), and the `json-schema-validate` held-out v2 hidden reference solution failed `validate-heldout-v2-kriv-v1` with `KRV-E313` in CI. After the compatibility fixes in the Phase 1 record, both hidden reference solutions pass their tests under both v0 and v1 (11 and 10 tests), while task specs, starter code, tests, and notes stay frozen. `node check.mjs v1-feature` passes all 6 checks, including `validate-dev-kriv-v1` (25/25); the dev Kriv v0 validation passes (25/25), held-out Kriv v1 validation passes (25/25), held-out v2 Kriv v1 validation passes (12/12), and the full 16-check `node check.mjs` set passes (including held-out v2 Kriv v0 and TypeScript validation, 12/12 each). Held-out v2 task inputs stay frozen and it is not benchmark-run.
3. **Example program (Phase 1 done 2027-01-01):** `kriv/examples/v1-numbers-text/metrics.kriv` and `app.kriv` pass all three tests with `kriv-v1 test` (twice, normal and reverse order), both files format canonically, and formatting twice changes nothing; the example test in `v1_numbers_text.rs` keeps it covered by the route check. Two draft lines changed to fit kept G1/G2 rules without rule changes (see the Phase 1 record).
4. **Cost fits:**
   - **Reference tokens (measured in Phase 0):** the set's reference text measures 9,682 characters, 1,482 words, and 2,848 estimated tokens by `ceil(chars / 3.4)`; the kept G3 reference measures 9,168 characters, 1,413 words, and 2,697 estimated tokens. The set adds 514 characters, 69 words, and 151 estimated tokens. The v1-only budget is 2,850 estimated tokens (maximum 9,690 characters) with the 1,500-word limit unchanged, so the draft fits with 8 characters, 18 words, and 2 estimated tokens to spare. Current v1 reference size and gate headroom are in [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md). Check: `node kriv/spec/v1/verify.mjs` token gate; Phase 1 re-measures `cl100k_base` and `o200k_base` into `kriv/spec/v1/reference-tokens.json` and regenerates the v1 counts. The budget rationale and the v1-only constant changes are in section 4; a rejected set reverts the budget to 2,700.
   - **Stdlib cost:** 20 new signature lines and 3 updated lines; 8,984 to 11,216 characters (+2,232) and 58 to 78 signature lines. Exact lines are in "Stdlib additions". No capability or fake changes.
   - **Compiler code (named, estimated size):** about 1,500-2,500 hand-written lines added or changed, including 58 focused tests and the example, generated files excluded. Files: `kriv/compiler/src/lexer.rs` (v1 Float literal token and lookahead so `..` stays a range); `kriv/compiler/src/ast.rs` (Float type, literal expression and pattern, `Json.Float`); `kriv/compiler/src/parser.rs` (Float literals and patterns, `KRV-E362`); `kriv/compiler/src/checker/types.rs`, `model.rs`, `context.rs`, `decls.rs`, `exprs.rs`, `calls.rs`, and `stmts.rs` (Float typing, operators, comparisons, patterns, `Json.Float`, `math` namespace, `str` helpers, String methods, `[Float]` sort, range/index errors); `kriv/compiler/src/checker/needs.rs` (no new capabilities; helper purity); `kriv/compiler/src/formatter.rs` (canonical Float literals and patterns); `kriv/compiler/src/codegen.rs` (K_FLOAT literals, ops, comparisons, equality, patterns, Json variant, sort tag, runtime helper calls); `kriv/runtime/src/float.rs` (new numeric ops, conversions, math, canonical formatting and parsing), `value.rs` (`K_FLOAT` tag and bit payload), `render.rs`, `equality.rs`, `json.rs`, `string.rs`, `lib.rs`, and `kriv_runtime.h`; `kriv/spec/v1/spec_sources.mjs`, `verify.mjs`, and `README.md` (budget 2,850, stdlib expectations, new rows); plus `kriv/spec/v1/reference.md`, `stdlib.md`, `errors.md`, `reference-tokens.json`, generated `counts.md`, `no-fix.md`, `catalog_v1.rs`, `stdlib_v1.rs`, `kriv/compiler/tests/v1_numbers_text.rs`, `kriv/compiler/tests/v1.rs`, and the two example files. The estimate is higher than the planning range of 700-1,300 because it includes 58 focused tests, the example, and a new runtime module. Phase 1 measured 3,505 hand-written lines added or changed (code 1,013, tests 2,237, example 154, spec and verifier 101), generated files and progress docs excluded.
   - **New error rows:** one compile no-fix row `KRV-E362` and one runtime row `KRV-R010`; row updates `R002`, `R003`, `R004`, `E317`, `E318`, `E319`, `E332`, `E107`, and `E341` (rule text; no template change). No new fix class, no repair fixture, and no retired code reuse. `gen_tables_v1.mjs` writes the generated v1 files; `kriv/spec/v1/verify.mjs` passes.
5. **Design review:** before the dev measurement, a reviewer reads the delta, implementation, tests, example, and cost numbers and confirms the set keeps the Kriv strengths (explicit Bool conditions, explicit `T | Null`, exhaustive `match`, `needs`, deterministic tests, structured errors, one formatter) and adds no form without a job. The review also confirms the v1-only budget change to 2,850 estimated tokens, the `Json.Float` breaking-change decision, and the finite-only Float choice (or sends the draft back to trim wording without dropping rules). Record the confirmation in this plan and the progress log; fix any gap before the run.
6. **No clear regression (dev measurement):**
   - **Run plan:** fixed setting only: hosted `hy4-flash`, `KRIV_BENCH_REASONING_EFFORT=none`, concurrency 4, fresh chat per task, 4 fix rounds, `fix` patches offered; same 25 dev tasks, no task or note edits; Kriv v1 mode (`--kriv-v1`, `bench/reference/kriv-v1.md`, the `kriv-v1` binary) with kept G1 plus kept G2 plus kept G3 plus the full G4 set active. Three repeat runs, like the G1, G2, and G3 baselines: reports `g4-numbers-text-repeat1-kriv-hy4-flash-nothinking` through `g4-numbers-text-repeat3-kriv-hy4-flash-nothinking`; work dirs `bench/runs/<report-name>`; run IDs `kriv-dev-g4-numbers-text-repeat<N>-hy4-flash-nothinking`; results folder `bench/results/g4/` (add it to [bench/results/README.md](../../../bench/results/README.md#folder-layout) when the reports land). Raw runs stay in `bench/runs/`; full reports go to the `bench-runs` release through `run`. Task notes stay as written: existing notes may still say Kriv has no `Float`, `NaN`, or `Infinity`, or that decimal JSON makes `json.parse` return `null` (for example `read-config` and `eval-expr`); record these caveats with the reports. Held-out v2 task inputs are not edited and stay locked; the validation-only hidden reference compatibility fix is recorded in the Phase 1 record.
   - **Baseline:** the kept G3 Phase 2 three dev repeats in [dev-results.md](../../progress/dev-results.md#g3-generics-interfaces-and-type-aliases-phase-2-2027-01-01): mean final pass 85.3% (range 76.0-92.0%), mean one-try 69.3%, mean first draft 53.3%, mean fix rounds 1.19, fix success 42.7%. The stable-pass set stays the 21 dev tasks used by the G1, G2, and G3 baselines (every dev task except `json-patch-apply`, `mini-interpreter`, `sql-select`, and `eval-expr`); a stable-pass failure is a failure on one of these tasks in any G4 repeat, even if the task also failed in the G3 repeats.
   - **Pass bar:** mean final pass over the three runs is at or above the low end of the G3 baseline range, 76.0% (19/25): in the baseline range or better. Every stable-pass task on the 21-task set that fails in any run has a found cause and a fix recorded before the keep decision, even if it also failed in the G3 repeats. Audit every new failure and recovered task from the report JSON. A flat one-try rate does not block a keep.
   - **Clear regression and revert:** mean final pass below 76.0%, or any stable-pass failure on the 21-task set without a found cause and a fix. Fix the cause and rerun with new report names, or revert the whole set. The set is all forms, the `Json.Float` variant, and the v1-only budget change: on a reject, revert every G4 delta from the v1 files (Float type, literals, operators, `Json.Float`, math and text helpers, the reference, catalog rows `KRV-E362` and `KRV-R010` and row updates, the stdlib lines, the budget constant and label back to 2,700, tests, and example), regenerate the v1 generated files, sync `bench/reference/kriv-v1.md`, rebuild, run the full checks, record the reports and reason, and set the set's status in [language-target.md](../../progress/language-target.md#target-features-in-order). Do not keep a clear regression, do not split the set, and do not retry a rejected set without a new plan.
   - **Held-out v2:** task inputs stay locked and it is not benchmark-run by this plan; validation runs only through the full check set. Do not tune to it or to dev task names.

## Phases

- **Phase 0 — scope, spec delta, tests, example, and cost (done 2027-01-01):** this document. Docs-only; no code, spec, test, example, or run changes. Set 4 moves to `in plan` in [language-target.md](../../progress/language-target.md#target-features-in-order) with the measured draft cost.
- **Phase 1 — implement the set in v1 files (done 2027-01-01):** update the v1 verifier, budget constant, stdlib expectations, and ledger display; write the v1 reference, stdlib, catalog rows, and row text updates; regenerate the v1 tables and sync the benchmark reference; implement the lexer, AST, parser, checker, formatter, codegen, and runtime changes; add `kriv/compiler/tests/v1_numbers_text.rs` (58 tests) and update `kriv/compiler/tests/v1.rs`; audit the kept v1 examples and tests for exhaustive `Json` matches and add a `Json.Float` arm or `_` where needed (record if none are found), and confirm the fixed dev task tests compile under v1 without task edits; add the two example files and link the example from root [README.md](../../../README.md); update [kriv/spec/v1/README.md](../../../kriv/spec/v1/README.md), [docs/progress/README.md](../../progress/README.md), [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md) (generated), and the progress records. Measure the Phase 1 reference (characters, words, estimated tokens, `cl100k_base`, `o200k_base`), hand-written lines, example results, and checks in this plan.
- **Phase 2 — design review, dev measurement, and decision (next):** run the design review, then the three pre-registered repeats at the fixed setting; record the runs in [dev-results.md](../../progress/dev-results.md), the reports in `bench/results/g4/`, and the folder and report rows in [bench/results/README.md](../../../bench/results/README.md); apply the growth gate and no-regression bar. On a keep, set the set to `kept` in [language-target.md](../../progress/language-target.md#target-features-in-order); refresh the current dev baseline when the kept score differs from the G3 baseline by recording the kept G4 three repeats as the new current dev baseline in [dev-results.md](../../progress/dev-results.md) and [bench/results/README.md](../../../bench/results/README.md) and updating the baseline pointers, or keep the G3 baseline and say so when the score is unchanged; update the records and archive this plan. On a reject, revert the whole set including the `Json.Float` variant and the v1-only budget change, record the reason, set the set to `rejected`, and archive this plan with the reports.
- **Archive history:** the kept G3 plan is archived at [2027-01-01-g3-generics-interfaces-and-aliases.md](2027-01-01-g3-generics-interfaces-and-aliases.md), the kept G2 plan is archived at [2027-01-01-g2-functions-and-closures.md](2027-01-01-g2-functions-and-closures.md), the kept G1 plan is archived at [2027-01-01-g1-core-syntax-set.md](2027-01-01-g1-core-syntax-set.md), and the completed v1 plan is archived at [2027-01-01-v1-syntax-familiarity.md](2027-01-01-v1-syntax-familiarity.md).

## Stage goal and gates

This section owns the active stage's bars. For this growth plan: accept set 4 only when the growth gate in [language-target.md](../../progress/language-target.md#growth-gate) passes in full (exact spec delta, tests, example program, cost fits, design review, no clear regression as defined above), with the v1 reference gate set to the v1 budget named in section 4. The standing performance keep rule and its bars stay as recorded in the archived v1 plan ([Stage goal and gates](2027-01-01-v1-syntax-familiarity.md#stage-goal-and-gates)); this plan schedules no performance experiments. The growth gate and the numeric run bar for this set are above; a flat one-try rate does not block a growth keep.

## Scope limits

- v0 stays frozen: do not edit v0 spec, reference, catalog, fixtures, v0 tests, task files, `bench/reference/kriv.md`, or kept reports, except the hidden-reference-solution compatibility fixes recorded in the Phase 1 record (validation-only files, not task inputs or benchmark measurements).
- The set lands only in the v1 files named in [v1-scope.md](../../progress/v1-scope.md#v1-file-layout-locked), plus the new v1 example and test file; no new version scaffold is added. The v1 files hold the kept G1, G2, and G3 sets plus the G4 set after Phase 1; v0 stays frozen.
- Do not split the set, add forms outside the delta, add alias layers, or add diagnostics/docs as a substitute. Do not reopen kept set 1, set 2, or set 3, or retry rejected M6 work or rejected v0 fixes.
- Do not edit dev tasks, task notes, or locked held-out v2 task inputs. Held-out v2 is not benchmark-run by this plan. Exceptions recorded 2027-01-01: the hidden `json-patch-apply` dev Kriv reference solution (a validation-only file, not a task input or benchmark measurement) may use `_ => value` for immutable scalar `Json` variants so it compiles and passes its tests under both v0 and v1; and the hidden `json-schema-validate` held-out v2 Kriv reference solution (also validation-only, not a task input or benchmark measurement) may use `_` wildcard arms so it compiles and passes its tests under both v0 and v1. Task specs, starter code, tests, notes, and all other task files stay frozen. The Phase 1 record below owns these exceptions.
- Fixed setting only; keep secrets out of files and raw runs out of git; link current counts to the ledgers instead of copying them.

## Phase 1 record (2027-01-01)

- **Done:** implemented the full G4 delta in the v1 files only (v0 unchanged). Spec: [kriv/spec/v1/reference.md](../../../kriv/spec/v1/reference.md) (measured 9,682 characters, 1,482 words, and 2,848 estimated tokens under the v1-only budget raised to 2,850; measured `cl100k_base` 2,818 and `o200k_base` 2,827 in [kriv/spec/v1/reference-tokens.json](../../../kriv/spec/v1/reference-tokens.json)), [stdlib.md](../../../kriv/spec/v1/stdlib.md) (20 new and 3 updated lines; 11,216 characters and 78 signature lines), [errors.md](../../../kriv/spec/v1/errors.md) (`KRV-E362`, `KRV-R010`, and the row updates), [spec_sources.mjs](../../../kriv/spec/v1/spec_sources.mjs), [verify.mjs](../../../kriv/spec/v1/verify.mjs), regenerated v1 tables (catalog, stdlib, no-fix list, and counts ledger; totals are in [kriv/spec/v1/counts.md](../../../kriv/spec/v1/counts.md)), and `bench/reference/kriv-v1.md` synced. Compiler: Float in the lexer, AST, parser, formatter, checker, and codegen, plus new `kriv/compiler/src/float_fmt.rs`. Runtime: new `kriv/runtime/src/float.rs`; `value.rs`, `render.rs`, `equality.rs`, `json.rs` (v1 `Json` variant layout and `kriv_json_parse_v1`; v0 layout unchanged), `collections.rs` (`[Float]` sort), `string.rs` (new helpers), `lib.rs`, and `kriv_runtime.h`.
- **Tests and example:** 58 focused tests in `kriv/compiler/tests/v1_numbers_text.rs` and the updated `kriv/compiler/tests/v1.rs` G1-G4 baseline test pass. `kriv/examples/v1-numbers-text/metrics.kriv` and `app.kriv` pass 3 tests in normal and reverse order, are formatter-canonical, and format idempotently; root [README.md](../../../README.md) links the example.
- **Audit fixes (2027-01-01, after the independent audit):** invalid Float literals now tokenize as `Tok::FloatBad` and parse as `ExprKind::Error` (expressions) or `PatKind::Wildcard` (patterns), so a single `KRV-E362` literal does not cascade into `KRV-E301`, `KRV-E323`, `KRV-E317`, `KRV-E320`, or `KRV-E313`; typed-context and pattern regression checks were added to `out_of_range_literal_e362_exact`. `write_json` now rejects a variant with no payload before reading `fields[0]`. Stale draft wording for G4 was corrected in [kriv/spec/v1/README.md](../../../kriv/spec/v1/README.md) (including budget, reference, stdlib, and errors rows), [GLOSSARY.md](../../../GLOSSARY.md), [docs/progress/context.md](../../progress/context.md), root [README.md](../../../README.md), [docs/progress/README.md](../../progress/README.md), and [language-target.md](../../progress/language-target.md). The audit's refactor suggestions (sharing canonical Float formatting or codegen dispatch tables) were not applied to keep the change local and the spec delta unchanged.
- **Example deviations (no rule changes):** two lines of the draft example changed to fit the kept G1/G2 rules: `expect str.parse_float("2.5") == 2.5` became `let parsed_two = str.parse_float("2.5")`, a `null` check with `fail` (`"invalid parse_float"`), and `expect parsed_two == 2.5`; and `expect value == 80.5` inside a `match` arm became `got = value` with `expect got == 80.5` at test root (`expect` is allowed only at test root).
- **Audit:** kept v1 examples and tests have no exhaustive `Json` matches (the only `Json` uses in `v1_core_syntax.rs` are `??` fallback tests; no `Json.Float` arm or `_` was needed), and the kept G1, G2, and G3 examples each still pass 3/3 with `kriv-v1 test`. No task, note, or held-out input changed. The dev task Kriv test files contain no `match` on `Json`, and `node cli.ts validate --suite dev --lang kriv --kriv-v1` gives 24/25 tasks valid: the `json-patch-apply` reference solution fails compile with `KRV-E313` (exhaustive `Json` match without a `Float` arm), so no tests ran for that task. This was the expected `Json.Float` breaking change; no task inputs were edited in Phase 1 (see the task compatibility fix below).
- **Measured cost:** 3,505 hand-written lines added or changed (code 1,013, tests 2,237, example 154, spec and verifier 101), generated files and progress docs excluded; reference and stdlib as above.
- **Checks:** `node kriv/compiler/tools/gen_tables_v1.mjs` left the v1 generated files matching; `node kriv/spec/verify.mjs` passed; `node kriv/spec/v1/verify.mjs` passed 27/27; `cargo test --workspace --manifest-path kriv/Cargo.toml --offline` passed; `node check.mjs v1-feature` passed checks 1-5 (whitespace, Rust workspace tests, release build, spec, spec-v1) and failed check 6 (`validate-dev-kriv-v1`) only on `json-patch-apply` (`KRV-E313`, 24/25 valid); full `node check.mjs` passed checks 1-9 (including harness tests, harness type check, dev TypeScript validation 25/25, and dev Kriv validation 25/25) and stopped at check 10/16 (`validate-dev-kriv-v1`) on the same `json-patch-apply` `KRV-E313`, so checks 11-16 (held-out and held-out v2 validations) were not reached; `git diff --check` clean. Held-out v2 stays locked and was not run. After the validation compatibility fixes (below): `node check.mjs v1-feature` passes all 6 checks, `validate-dev-kriv-v1` passes 25/25, dev Kriv v0 validation passes 25/25, held-out Kriv v1 validation passes 25/25, held-out v2 Kriv v1 validation passes 12/12, `node kriv/spec/verify.mjs` and `node kriv/spec/v1/verify.mjs` pass, the full 16-check `node check.mjs` set passes, and `git diff --check` is clean. Held-out v2 task inputs stay frozen; it is not benchmark-run.
- **Task compatibility fix (2027-01-01, after the Phase 1 audit):** kept the `Json.Float` design and all task inputs frozen (specs, starter code, tests, notes). The only exhaustive `Json` match in the `json-patch-apply` Kriv reference solution was `deep_copy`; it failed `validate-dev-kriv-v1` with `KRV-E313` (missing `Float`), while adding a `Json.Float` arm broke v0 (`KRV-E315`/`KRV-E312`/`KRV-E101`). Pairing its `Json.Arr` and `Json.Obj` arms with `_ => value` keeps deep-copy behavior identical (scalars are immutable) and passes the task's 11 tests under both v0 and v1; a temporary v1 test confirmed `copy` and `move` of a `Json.Float` document. Changed only the hidden validation reference solution `bench/tasks/dev/json-patch-apply/kriv/solution/src/solution.kriv` (used only by task validation, not a task input or benchmark measurement); [bench/translation.md](../../../bench/translation.md) records the compatibility edit, the scope limits above and [v1-scope.md](../../progress/v1-scope.md#v1-file-layout-locked) point to this exception, and the task's `kriv/spec.md` still lists six `Json` variants (v0 wording), so record that caveat with the reports.
- **Held-out v2 validation compatibility fix (2027-01-01, after PR #54 CI failed):** CI failed at `validate-heldout-v2-kriv-v1` with `json-schema-validate` failing compile with `KRV-E313` (11/12 valid). The task's hidden Kriv reference solution had two exhaustive `Json` matches over the six v0 variants: `matches_type` and `validate_node`. `matches_type` keeps its `Json.Int` arm and adds `_ => name == "number"`, so a v1 `Json.Float` matches `number` while v0 behavior is unchanged; `validate_node` replaces the `Json.Null` and `Json.Bool` no-op arms with `_ => {}`, so a v1 `Json.Float` skips kind-specific checks. Changed only the hidden validation reference solution `bench/tasks/heldout-v2/json-schema-validate/kriv/solution/src/solution.kriv` (used only by task validation, not a task input or benchmark measurement); task specs, starter code, tests, notes, and all other held-out v2 files stay frozen. The scope limits above and [v1-scope.md](../../progress/v1-scope.md#v1-file-layout-locked) record this second narrow exception, and [bench/translation.md](../../../bench/translation.md) records the compatibility note.

## Next work block

1. **Phase 2 design review, dev measurement, and decision (next).** Run the design review, then the three pre-registered dev repeats, record the runs in [dev-results.md](../../progress/dev-results.md), the reports in `bench/results/g4/`, and the folder and report rows in [bench/results/README.md](../../../bench/results/README.md); apply the growth gate and no-regression bar.
2. **Held-out v2 task inputs stay locked and it is not benchmark-run.** Do not tune to it; validation runs only through the full check set.
