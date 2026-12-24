# M4 decisions (fix coverage)

*Historical record. Current state and numbers: [docs/progress/README.md](../progress/README.md) and [context.md](../progress/context.md).*

Status: M4 complete (2026-12-22). Scope: raise fix coverage for the error classes that cost the most rounds, give every `fix` class a repair test, make one patch span files as the spec says, and publish a short, visible list of the remaining no-fix classes with their reasons. The frozen reference ([kriv/spec/reference.md](../../kriv/spec/reference.md)) did not change: 1,882 `cl100k_base` tokens.

## Error classes from M0 and real runs

The M0 error table in [kriv/spec/m0-errors.md](../../kriv/spec/m0-errors.md) now tracks the kept TypeScript baseline (`bench/results/m5/baseline-typescript-hy4-flash-nothinking.json`: `test:assertion` 7.0 and `TS2554` 1.0). M1 was frozen against an earlier M0 run that exposed more classes; those reports were removed from `bench/results/` on 2026-12-22 and stay in git history. An earlier exploratory TypeScript run (also removed on 2026-12-22; it stays in git history) adds two more TypeScript-only classes:

| Real-run class | Runs | Kriv treatment | State |
| --- | --- | --- | --- |
| `TS7022` (implicit `any`) | earlier exploratory run (2 rounds) | **Gone.** Kriv has no `any` and no implicit type; `let` infers from the initializer and an unknown name is `KRV-E101`. | — |
| `TS1294` (`erasableSyntaxOnly`) | earlier exploratory run (1 round) | **Gone.** Kriv has no enums, namespaces, or parameter properties. | — |

At M4, Kriv bench task files did not exist yet (M2/M3 debt), so there was no Kriv model run; M5 adds them and measures the first one. The Kriv classes below answer the classes from the earlier M0 and exploratory runs and from the kept baseline, one row per cause family:

| Real-run class | Kriv class | State after M4 |
| --- | --- | --- |
| `test:assertion` (7.0 in the kept baseline) | `KRV-T001` | no-fix: structured feedback (test name, line, expected, actual, first difference path) |
| `TS2554` (1.0 in the kept baseline) | `KRV-E322` argument count mismatch | no-fix: the message names the function and both counts |
| `TS2345` | `KRV-E323` argument type, `KRV-E324` nullable argument, `KRV-E339` Int for String | E339 fix; E323 and E324 no-fix (need the author's value or check) |
| `runtime:Error` | `KRV-R001`..`KRV-R009`, `KRV-T004` | no-fix: a runtime cause needs a change in logic |
| `TS2303` | `KRV-E106` import cycle | no-fix: restructure imports |
| `TS2538`, `TS7053` | `KRV-E320` index must be Int, `KRV-E324` | no-fix: bounds or check needs the author |
| `TS2322` | `KRV-E301`, `KRV-E302`, `KRV-E325` | no-fix: value and type disagree; no safe conversion |
| `TS18047`, `TS18048`, `TS2532` | `KRV-E324`, `KRV-E306` | E306 fix (nullable condition); E324 no-fix |
| `TS2365` | `KRV-E317`, `KRV-E318` | E318 fix (String + Int); E317 no-fix |
| `TS2552`, `TS2305`, `TS2304` | `KRV-E101`, `KRV-E103`, `KRV-E105` | E103 fix (add the import name); E101 and E105 no-fix |
| `TS2367` | `KRV-E319` | no-fix: types do not match; compare unions with `match` |
| `TS2339` | `KRV-E307`, `KRV-E308`, `KRV-E337` | E308 and E337 fix; other E307 no-fix |
| `TS2353` | `KRV-E309`, `KRV-E310`, `KRV-E312`, `KRV-E340` | E340 fix (nullable field); other E309/E310 and E312 no-fix |

## New safe fixes (M4)

Six new fix classes cover habitual errors from the TypeScript baseline and common Kriv drafts. Each patch is exact: it removes the error and adds no new error. Repair fixtures confirm a clean check after the patch. Each class has at least one fixture in [kriv/spec/repairs/](../../kriv/spec/repairs/README.md).

| Code | What it fixes | Patch | Why safe |
| --- | --- | --- | --- |
| `KRV-E337` | TypeScript member names with one Kriv equivalent: `String` `toUpperCase`/`toLowerCase`/`startsWith`/`endsWith`/`indexOf`/`includes` → `to_upper`/`to_lower`/`starts_with`/`ends_with`/`index_of`/`contains`; `Map` `size`/`size()` → `len`, `delete` → `remove`; `console.log` → `console.print` | replace the member name (and delete an empty `()` after `size`) | one-to-one name map; other unknown members stay `KRV-E307`; a renamed call records needs and checks arguments like the Kriv member or `console.print` it becomes (an Int argument gets `KRV-E339`) |
| `KRV-E338` | `.len()` called with `()` | `.len()` → `.len` | `.len` is a property on `String`, `[T]` and `Map`; with arguments it stays `KRV-E307` |
| `KRV-E339` | an `Int` argument where the parameter is `String` | wrap the argument with `str.from_int(...)` | `str.from_int` is the only Int-to-String conversion; other mismatches stay `KRV-E323` |
| `KRV-E340` | a missing literal field whose type is `T \| Null` | insert `{field}: null` after the last field value (a trailing comma stays before it, and comments and line breaks stay as written) | `null` is the absent value pinned by the M1 mapping; other missing fields, and a literal span that does not close with `}`, stay `KRV-E310` no-fix |
| `KRV-E341` | TypeScript base type names: `number`, `string`, `boolean` | `Int`, `String`, `Bool` | fixed one-to-one map; other unknown types stay `KRV-E110` |
| `KRV-E342` | an import path that only misses `./` or `.kriv` and names an existing file | add the missing form | the corrected file is checked to exist next to the importer; other bad paths stay `KRV-E104` |

The catalog is now 88 codes: 73 compile (17 `fix`, 56 `no-fix` with reasons), 9 runtime, 6 test. Fix share of compile classes: 11/66 = 16.7% at M1 → 17/73 = 23.3%. (At M4 close, before `KRV-E344`, the catalog had 87 codes: 72 compile, 55 `no-fix`, and 17/72 = 23.6%.)

## One patch across files

The M1 rule for `KRV-E204` says one patch adds `needs { cap }` on every function of a call chain to each root, and that one patch may span files. The checker built such multi-file patches, but the fixer accepted only edits in one file. M4 fixes the fixer: one patch can hold edits in several files, and it counts as applied only when every touched file is written. Fixture `19-missing-capability-cross-file` tests `main` in `app.kriv` calling `stamp` in `util.kriv`; one `kriv fix` patch edits both files.

## Fix tests and coverage

- Every `fix` class in the catalog has at least one repair fixture: 17 classes, 19 fixtures in `kriv/spec/repairs/` (E204 has three: single file, chain in one file, chain across files). Fixtures 11-19 are new in M4: duplicate capability (E202), duplicate import (E109), the six new classes, and the cross-file chain (E204).
- `kriv/compiler/tests/m2.rs` runs all 19 fixtures through `kriv check --json` (exact `error.json`), `kriv fix` (files equal `fixed/`) and a final check (`[]`).
- `kriv/compiler/tests/m4.rs` adds 13 integration tests (14 after `KRV-E344`): every fix class has a fixture; a TypeScript-style draft (`.toUpperCase()`, `.len()`, `console.log`, `number`/`string`, an import without `.kriv`, String+Int, a missing `needs`) is cleared by one `kriv fix` run; TS member renames and unmapped members (with argument checks); `.len()` vs `.len(1)`; Int-to-String arguments; nullable vs non-nullable missing fields (trailing comma, a comment before `}`, a multi-line literal, and a broken literal that stays no-fix); TS type names; four import path forms (`./`, plain, `.kriv` only, `../` in a subfolder) plus two bad paths; cross-file E204 as one patch with two edits; `console.log` records the `console` need and checks its argument (alone and through a helper); `kriv spec` no-fix list matching the generated doc; zero-argument calls (`take()`, `console.print()`, `xs.push()`) report `KRV-E322` at the call site.
- `kriv/compiler/tests/m3.rs`, the sample and the world example are unchanged and still pass.

## Visible no-fix list

- [kriv/spec/no-fix.md](../../kriv/spec/no-fix.md) is generated from `errors.md` by `kriv/compiler/tools/gen_tables.mjs`: 56 rows, each with the code, the message template and the stored reason. `node kriv/spec/verify.mjs` fails if it drifts from the catalog.
- `kriv spec` now prints a `# No-fix compile codes (generated from compiler tables)` section with the same 56 codes and reasons, after the catalog list.
- The remaining high-cost classes are all no-fix on purpose, roughly in expected cost order: `KRV-E324` and `KRV-E323` (nullable and mismatched values), `KRV-E301`, `KRV-E302` and `KRV-E325` (wrong value type), `KRV-E106` (import cycle), `KRV-E320` (index must be Int), `KRV-E101` and `KRV-E105` (unknown name), `KRV-E317` and `KRV-E319` (operator or comparison operand), `KRV-E307`, `KRV-E309`, `KRV-E312` and `KRV-E313` (members, fields, variants, match arms), `KRV-E305` (condition must be Bool), and test feedback `KRV-T001` plus runtime failures. None has a single exact, safe patch: each needs the author to choose a value, a branch, or a check. Guessing would break the "no guess" rule (plan decision 4). M4 keeps them visible with reasons instead of hiding them.
- Test failures (`KRV-Txxx`) and runtime failures (`KRV-Rxxx`) carry no patch: they are feedback, and a wrong value or environment state needs a semantic edit.

## Checks

- `node kriv/spec/verify.mjs`: all 22 checks pass (21 at M4 close; the fixture check expects 19 numbered `01..19`, and the `kriv spec` and no-fix list checks require the generated no-fix rows).
- `cargo test --workspace --manifest-path kriv/Cargo.toml`: m2 (14), m3 (13), m4 (14), runtime tests, and `kriv spec` table checks pass (m2 and m4 each had 13 at M4 close; later tests added one in each).
- `node kriv/compiler/tools/gen_tables.mjs` regenerates `catalog.rs`, `stdlib.rs` and `spec/no-fix.md`.

## Not done or limited

- At M4, no Kriv model run existed yet (no Kriv bench task files), so the "real runs" data came from TypeScript reports that were later removed from `bench/results/` on 2026-12-22 (they stay in git history). M5 adds the Kriv task files, keeps one model (`hy4-flash`, no thinking), and measures Kriv itself.
- `KRV-E324` (nullable value where a non-null value is needed) remains the largest expected Kriv compile class and has no safe patch; the fix is the author's null check or fallback.
- Test failures and runtime failures remain no-fix by design.
