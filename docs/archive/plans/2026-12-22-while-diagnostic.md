# while diagnostic plan (archived)

- **Status:** archived
- **Archived:** 2026-12-22
- **Outcome:** done
- **Replaced by:** [active patch plan](../../progress/patch-plan.md)
- **Original location:** `docs/progress/patch-plan.md` (section 1)

## `while` diagnostic: `KRV-E344` (kept, no-fix)

`KRV-E344` reports `Kriv uses for loops, not while` at the `while` token (`found` = `while`, `needed` = `for`, state `no-fix`). The parser scans the loop header (including wrapped condition lines) and skips the balanced body block so later statements parse without `KRV-E101` or an E007 cascade. It adds no fix class and no fixture. A test in [m4.rs](../../../kriv/compiler/tests/m4.rs) covers nested loops, a parenthesized condition, wrapped condition lines, top-level `while`, and later functions.

Dev run: one-try 60.0% (15/25), final pass 96.0% (24/25), first draft 32.0% (8/25), mean fix rounds 1.36, fix success 55.9% (19/34). No check had `while is not declared` (baseline: 33 errors across 11 checks in 7 tasks); 9 tasks hit `KRV-E344` in check 1 and none in later checks; E344 errors were 30 across those 9 checks. E007 cost fell 5.5 to 4.7 and E101 cost fell 4.1 to 1.6. `http-create-order` and `json-patch-apply` recovered; `eval-expr` is a new failure with E324/E305 type errors. Keep the diagnostic; no held-out run. Full details: [dev-results.md](../../progress/dev-results.md).
