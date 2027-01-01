# Kriv v1 spec

This folder holds the v1 language spec scaffold. The scope and locked rules are in [v1-scope.md](../../../docs/progress/v1-scope.md). The completed v1 plan is archived at [2027-01-01-v1-syntax-familiarity.md](../../../docs/archive/plans/2027-01-01-v1-syntax-familiarity.md); the kept G1 growth plan is archived at [2027-01-01-g1-core-syntax-set.md](../../../docs/archive/plans/2027-01-01-g1-core-syntax-set.md); the kept G2 growth plan is archived at [2027-01-01-g2-functions-and-closures.md](../../../docs/archive/plans/2027-01-01-g2-functions-and-closures.md); the kept G3 growth plan is archived at [2027-01-01-g3-generics-interfaces-and-aliases.md](../../../docs/archive/plans/2027-01-01-g3-generics-interfaces-and-aliases.md). There is no active plan ([patch-plan.md](../../../docs/progress/patch-plan.md)). v1 lives in separate files; the frozen v0 spec stays in the parent [spec folder](../README.md) and is not edited for v1.

Status (2027-01-01): the G1 core syntax set is kept in these v1 files: `while` loops, bare statement `match` arms, `from` names, and `?.`/`??`/`?:` apply in the v1 reference, catalog, generated tables, tests, example, and `kriv-v1` binary. The Phase 2 design review and three dev repeats passed the growth gate (mean final pass 89.3%, mean one-try 76.0%; [dev-results.md](../../../docs/progress/dev-results.md#g1-core-syntax-set-phase-2-2027-01-01)). The G2 functions and closures set is also kept in these v1 files: function types, lambdas, closures and capture, `needs` with function values, `KRV-E353` and `KRV-E354`, and the four `List` helpers (`sort_by`, `map`, `filter`, `fold`) are in the v1 reference, catalog, generated stdlib table, tests (`kriv/compiler/tests/v1_functions.rs`), example (`kriv/examples/v1-functions/`), and `kriv-v1` binary. The Phase 2 design review and three dev repeats passed the growth gate (mean final pass 80.0%, mean one-try 66.7%; [dev-results.md](../../../docs/progress/dev-results.md#g2-functions-and-closures-phase-2-2027-01-01)). The v1 reference budget is 2,700 estimated tokens (v0 stays at 2,000). The G3 generics, interfaces, and type aliases set is also kept in these v1 files: generic types and functions, aliases, interfaces and bounds, inference, monomorphization, `KRV-E355`-`KRV-E361`, and the row updates in [errors.md](errors.md); see the reference, catalog, tests (`kriv/compiler/tests/v1_generics.rs`, 48 tests), and example (`kriv/examples/v1-generics/`). The Phase 2 design review and three dev repeats passed the growth gate (mean final pass 85.3%, mean one-try 69.3%; [dev-results.md](../../../docs/progress/dev-results.md#g3-generics-interfaces-and-type-aliases-phase-2-2027-01-01)). The earlier single-form v1 experiments remain rejected and reverted, and the v0 spec, catalog, fixtures, and default `kriv` binary stay frozen and unchanged.

| File | What it is |
| --- | --- |
| [reference.md](reference.md) | The v1 language reference with the G1 core syntax set, the G2 functions and closures set, and the G3 generics, interfaces, and type aliases set. Within the v1 token budget of 2,700. Reference tokens measured 2027-01-01: 2,659 (`cl100k_base`), 2,666 (`o200k_base`), 2,697 estimated by `ceil(chars / 3.4)`. |
| [stdlib.md](stdlib.md) | One-line stdlib signatures and rules; the v0 file plus the four v1 `List` helpers (`sort_by`, `map`, `filter`, `fold`). |
| [errors.md](errors.md) | The v1 error catalog with the G1 changes (`KRV-E349`-`KRV-E352` added, `KRV-E344` removed, `KRV-E107` and `KRV-E333` updated), the G2 changes (`KRV-E353` and `KRV-E354` added; `KRV-E201`-`KRV-E205`, `KRV-E322`, `KRV-E323`, `KRV-E330`, and `KRV-E332` rules updated), and the G3 changes (`KRV-E355`-`KRV-E361` added; `KRV-E103`, `KRV-E107`, `KRV-E108`, `KRV-E110`, `KRV-E112`, `KRV-E113`, `KRV-E307`, `KRV-E315`, `KRV-E317`, `KRV-E319`, `KRV-E321`, `KRV-E326`, `KRV-E327`, `KRV-E330`, `KRV-E331`, `KRV-E334`, `KRV-E353`, and `KRV-E354` rules updated). |
| [no-fix.md](no-fix.md) | Generated v1 list of no-fix compile classes with reasons. Do not edit by hand. |
| [counts.md](counts.md) | Generated v1 counts ledger. Never edit by hand. |
| [reference-tokens.json](reference-tokens.json) | Measured tokenizer counts for the v1 reference (`cl100k_base`, `o200k_base`). |
| [stdlib_v1.rs](../../compiler/src/stdlib_v1.rs) | Generated v1 stdlib table used by `kriv-v1 spec`. Do not edit by hand. |
| [spec_sources.mjs](spec_sources.mjs) | Shared v1 spec-source reader, read-only v0 fixture reuse, and ledger calculation. |
| [verify.mjs](verify.mjs) | v1 checks: token gate, keywords, catalog, stdlib, generated files, links, and the benchmark reference sync. |

The `kriv-v1` compiler binary reads the generated `kriv/compiler/src/catalog_v1.rs` table and the v1 reference. The benchmark reference is [bench/reference/kriv-v1.md](../../../bench/reference/kriv-v1.md).

## Run the checks

```bash
node kriv/compiler/tools/gen_tables_v1.mjs
node kriv/spec/v1/verify.mjs
```

No npm dependencies; `verify.mjs` imports the local `spec_sources.mjs` module and the shared v0 helper. The generator writes `kriv/spec/v1/no-fix.md`, `kriv/spec/v1/counts.md`, `kriv/compiler/src/catalog_v1.rs`, and `kriv/compiler/src/stdlib_v1.rs`. The frozen v0 generated files are not touched.
