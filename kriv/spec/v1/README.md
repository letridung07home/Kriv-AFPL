# Kriv v1 spec

This folder holds the v1 language spec scaffold. The scope and locked rules are in [v1-scope.md](../../../docs/progress/v1-scope.md); the completed v1 plan is archived at [2027-01-01-v1-syntax-familiarity.md](../../../docs/archive/plans/2027-01-01-v1-syntax-familiarity.md), and the active G1 growth plan is [patch-plan.md](../../../docs/progress/patch-plan.md). v1 lives in separate files; the frozen v0 spec stays in the parent [spec folder](../README.md) and is not edited for v1.

Status (2026-12-25): all three pre-registered Phase 1 experiments (`while`, bare statement `match` arms, and `from` names) and the Phase 2 experiment (`?.`, `??`, `?:`) were rejected under the keep rule, and their deltas are reverted from the v1 files. No v1 feature is kept, so the reference is the compressed v0 rules, the v1 catalog and stdlib mirror v0, and the `kriv-v1` binary applies the same language rules as v0. Phase 4 confirmed this state and passed the token gate; the final v1 dev gate then failed all gates, held-out v2 was not run, and v1 closes with no accepted feature and no freeze. The v1 files, generator, verifier, `kriv-v1` binary, and harness `--kriv-v1` mode stay in place.

The active G1 core syntax set growth plan (draft 2027-01-01) applies the four features to these v1 files: `while`, bare statement `match` arms, `from` names, and `?.`/`??`/`?:`. No feature is implemented in the v1 files yet; the reference, catalog, and binary still match v0 rules.

| File | What it is |
| --- | --- |
| [reference.md](reference.md) | The v1 language reference: compressed v0 rules; no feature delta is kept. Within the token gate. |
| [stdlib.md](stdlib.md) | One-line stdlib signatures and rules; a read-only copy of the v0 file. |
| [errors.md](errors.md) | The v1 error catalog; mirrors the v0 catalog while no feature is kept (the `KRV-E344` reason says Kriv, not v0). |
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
