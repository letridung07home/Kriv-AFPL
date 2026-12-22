# M0 error classes and their Kriv treatment

Source: `bench/results/baseline-typescript-fresh.json` (hosted `nvidia/nemotron-3.5-lightning:free`, fresh context per task, 25 dev tasks, 4 fix rounds). The table lists every error class that occurred, in cost order (rounds shared cost). "Kriv class" names the v0 error class in `kriv/spec/errors.md`; "gone" means the class cannot occur by design.

| M0 error class | Rounds cost | Primary rounds | Kriv class or treatment | State |
| --- | ---: | ---: | --- | --- |
| `test:assertion` | 10.5 | 10 | `KRV-T001` assertion failure: test name, line, expected, actual, first difference path. Reduced by explicit `==`, exhaustive `match`, deterministic stdlib, and test isolation. | no-fix |
| `TS2345` | 1.7 | 1 | `KRV-E323` argument type mismatch (non-null mismatch) and `KRV-E324` nullable argument where a non-null type is needed. Nullable values must be narrowed first. | no-fix |
| `runtime:Error` | 1.5 | 2 | `KRV-R001` for program `fail`; stdlib failures use `KRV-R002`..`KRV-R009`. `expect_fail expr, "msg"` tests required failures; unexpected failures are `KRV-T004`. | no-fix |
| `TS2303` | 1.3 | 3 | `KRV-E106` import cycle. Kriv has one import form, no type-only imports, and no self-import (a self-import is a cycle). | no-fix |
| `TS2459` | 1.3 | 0 | **Gone.** Every top-level `type` and `fn` is exported; there is no `export` keyword to forget. | — |
| `TS2451` | 1.0 | 1 | **Gone.** `let` may shadow an earlier name in block scope; there is no redeclaration error. | — |
| `TS2538` | 1.0 | 1 | `KRV-E320` (index must be Int) and `KRV-E324` (nullable value where Int is needed); `Map.get` returns `V \| Null`, so a missing-key index cannot silently become `undefined`. | no-fix |
| `TS2322` | 1.0 | 3 | `KRV-E301` (`let` initializer), `KRV-E302` (return value), `KRV-E325` (assignment). Union values are built with qualified variants, not string literals, so literals cannot be silently assigned to a union type. | no-fix |
| `TS18047` | 0.9 | 1 | `KRV-E324` nullable value where non-null is needed; `KRV-E306` nullable condition with a fix (`expr != null`); narrowing in `if`, `and`/`or` and early-exit blocks. | no-fix / fix |
| `TS2588` | 0.9 | 1 | **Gone.** `let` bindings are mutable; there is no `const` to trip over. | — |
| `TS18048` | 0.9 | 1 | `KRV-E324` (same as `TS18047`); Kriv has one absence value (`null`), not `null` and `undefined`. | no-fix |
| `TS2365` | 0.9 | 0 | `KRV-E317` operator operand mismatch; `KRV-E318` for `String + Int` with a fix that wraps the Int in `str.from_int(...)`. | no-fix / fix |
| `TS2552` | 0.5 | 1 | `KRV-E101` unknown name; `KRV-E103` unimported name that exists in an imported module, with a fix that adds it to the import. | no-fix / fix |
| `TS2305` | 0.5 | 0 | `KRV-E105` imported name not declared in the module; `KRV-E103` when only the import list is missing the name. | no-fix / fix |
| `TS2367` | 0.4 | 0 | `KRV-E319` equality on unrelated types. Unions are nominal and compared with `match`; a string literal cannot equal a union value. | no-fix |
| `TS2339` | 0.3 | 0 | `KRV-E307` unknown member; `Json` fields are reached by `match`, so `.length` on a JSON value is a clear member error. | no-fix |
| `TS2353` | 0.2 | 0 | `KRV-E309` unknown field in a struct or variant literal; `KRV-E312` unknown variant. | no-fix |
| `TS2532` | 0.2 | 0 | `KRV-E324` nullable value where non-null is needed (same family as `TS18047`). | no-fix |
| `TS7053` | 0.2 | 0 | `KRV-E320` index must be Int; `Map` has no `[]` operator, only `.get`/`.set`. | no-fix |
| `TS2304` | 0.0 | 0 | `KRV-E101` unknown name; `KRV-E103` when the name exists in an already imported module. Occurrence only (no round cost). | no-fix / fix |

## What the fixes add over the baseline

- **Classes that cannot occur (3):** missing `export` (`TS2459`), `const` reassignment (`TS2588`), block redeclaration (`TS2451`). Cost in M0: 3.2 shared rounds (1.3 + 0.9 + 1.0). `TS7053` (indexing a map with `[]`) also has no Kriv form because `Map` only has `.get`/`.set`; its nullable-index cousin remains as `KRV-E324`.
- **New safe fixes for habitual errors from TypeScript (4):** `.length` → `.len` (`KRV-E308`; no baseline code maps directly), missing import name (`KRV-E103`, covers `TS2552`/`TS2305`/`TS2304` partly), `String + Int` (`KRV-E318`, covers `TS2365` partly), and nullable condition (`KRV-E306`, covers `TS18047` partly).
- **The main cost is semantic (`test:assertion`, 10.5 of 25 rounds = 42%).** The v0 answer is not a patch: it is structured test feedback (expected, actual, first difference path), exhaustive matches, and deterministic stdlib behavior (insertion-ordered maps, fixed RNG, fake clock). M4 will measure whether test-error classes drop.

## Coverage check

Every error class that occurred in M0 maps to at least one Kriv class or is marked gone. The full Kriv catalog (including classes the TypeScript baseline could not show, such as capabilities and tests) is `kriv/spec/errors.md`.
