# TypeScript baseline error classes and their Kriv treatment (M0 table)

Source: `bench/results/m5/baseline-typescript-hy4-flash-nothinking.json` (hosted `hy4-flash`, `reasoning_effort=none`, fresh context per task, 25 dev tasks, 4 fix rounds). This is the M0 error-class table re-based on the kept TypeScript baseline. M1 was frozen against an earlier M0 run from another model (20 classes; its report was removed from `bench/results/` on 2026-12-22 and stays in git history). The table lists every error class in the kept baseline, in cost order (rounds shared cost). "Kriv class" names the v0 error class in `kriv/spec/errors.md`; "gone" means the class cannot occur by design.

| TypeScript baseline class | Rounds cost | Primary rounds | Kriv class or treatment | State |
| --- | ---: | ---: | --- | --- |
| `test:assertion` | 7.0 | 7 | `KRV-T001` assertion failure: test name, line, expected, actual, first difference path. Reduced by explicit `==`, exhaustive `match`, deterministic stdlib, and test isolation. | no-fix |
| `TS2554` | 1.0 | 1 | `KRV-E322` function call argument count mismatch; the message names the function, the needed count and the found count. Add or remove arguments. | no-fix |

## What the fixes add over the baseline

- **The main cost is semantic (`test:assertion`, 7.0 of 8 fix rounds = 87.5%, in 4 of 25 tasks).** The v0 answer is not a patch: it is structured test feedback (expected, actual, first difference path), exhaustive matches, and deterministic stdlib behavior (insertion-ordered maps, fixed RNG, fake clock).
- **The one compile class in this run is an argument-count mismatch (`TS2554`, 1.0 round).** Kriv reports it as `KRV-E322` with no fix; the message gives the function, the needed count and the found count.
- **Design coverage beyond this run.** Three TypeScript classes cannot occur in Kriv by design: missing `export` (`TS2459`), `const` reassignment (`TS2588`), and block redeclaration (`TS2451`). New safe fixes cover habitual TypeScript errors: `.length` → `.len` (`KRV-E308`), missing import name (`KRV-E103`), `String + Int` (`KRV-E318`), and nullable condition (`KRV-E306`). See [m4-decisions.md](../../docs/archive/m4-decisions.md) for the full mapping.

## Coverage check

Every error class in the kept TypeScript baseline maps to at least one Kriv class or is marked gone. The full Kriv catalog (including classes the TypeScript baseline could not show, such as capabilities and tests) is `kriv/spec/errors.md`.
