# Kriv v1 spec

This folder holds the v1 language spec scaffold. The scope and locked rules are in [v1-scope.md](../../../docs/progress/v1-scope.md); the completed v1 plan is archived at [2027-01-01-v1-syntax-familiarity.md](../../../docs/archive/plans/2027-01-01-v1-syntax-familiarity.md), and the kept G1 growth plan is archived at [2027-01-01-g1-core-syntax-set.md](../../../docs/archive/plans/2027-01-01-g1-core-syntax-set.md); the active G2 plan is the draft [patch-plan.md](../../../docs/progress/patch-plan.md). v1 lives in separate files; the frozen v0 spec stays in the parent [spec folder](../README.md) and is not edited for v1.

Status (2027-01-01): the G1 core syntax set is kept in these v1 files: `while` loops, bare statement `match` arms, `from` names, and `?.`/`??`/`?:` apply in the v1 reference, catalog, generated tables, tests, example, and `kriv-v1` binary. The Phase 2 design review and three dev repeats passed the growth gate (mean final pass 89.3%, mean one-try 76.0%; [dev-results.md](../../../docs/progress/dev-results.md#g1-core-syntax-set-phase-2-2027-01-01)); growth set 2 (first-class functions and closures) is in plan in the draft [patch-plan.md](../../../docs/progress/patch-plan.md) and is not implemented in these v1 files yet. The earlier single-form v1 experiments remain rejected and reverted, and the v0 spec, catalog, fixtures, and default `kriv` binary stay frozen and unchanged.

| File | What it is |
| --- | --- |
| [reference.md](reference.md) | The v1 language reference with the G1 core syntax set. Within the token gate. |
| [stdlib.md](stdlib.md) | One-line stdlib signatures and rules; a read-only copy of the v0 file. |
| [errors.md](errors.md) | The v1 error catalog with the G1 changes: `KRV-E349`-`KRV-E352` added, `KRV-E344` removed, and `KRV-E107` and `KRV-E333` updated. |
| [no-fix.md](no-fix.md) | Generated v1 list of no-fix compile classes with reasons. Do not edit by hand. |
| [counts.md](counts.md) | Generated v1 counts ledger. Never edit by hand. |
| [reference-tokens.json](reference-tokens.json) | Measured tokenizer counts for the v1 reference. |
| [spec_sources.mjs](spec_sources.mjs) | Shared v1 spec-source reader, read-only v0 fixture reuse, and ledger calculation. |
| [verify.mjs](verify.mjs) | v1 checks: token gate, keywords, catalog, stdlib, generated files, links, and the benchmark reference sync. |

The `kriv-v1` compiler binary reads the generated `kriv/compiler/src/catalog_v1.rs` table and the v1 reference. The benchmark reference is [bench/reference/kriv-v1.md](../../../bench/reference/kriv-v1.md).

## Run the checks

```bash
node kriv/compiler/tools/gen_tables_v1.mjs
node kriv/spec/v1/verify.mjs
```

No npm dependencies; `verify.mjs` imports the local `spec_sources.mjs` module and the shared v0 helper. The generator writes `kriv/spec/v1/no-fix.md`, `kriv/spec/v1/counts.md`, and `kriv/compiler/src/catalog_v1.rs`. The frozen v0 generated files are not touched.
