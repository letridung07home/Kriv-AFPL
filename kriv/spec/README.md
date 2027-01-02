# Kriv v0 spec

This folder holds the frozen v0 language spec from milestone M1 of [docs/archive/core-plan.md](../../docs/archive/core-plan.md), plus the M4 fix coverage outputs. Live rules kept outside the reference are in [semantics.md](semantics.md). Decisions and rationale are in [docs/archive/m1-decisions.md](../../docs/archive/m1-decisions.md) and [docs/archive/m4-decisions.md](../../docs/archive/m4-decisions.md). Current counts are in [counts.md](counts.md).

Paths in `reference.md` that start with `spec/` are relative to the `kriv/` folder. For example, `spec/stdlib.md` is `kriv/spec/stdlib.md` from the repository root.

The separate v1 spec tree is in [v1/README.md](v1/README.md); the frozen v0 files here stay unchanged. The v1 files carry the kept G1 core syntax set (2027-01-01; [archived plan](../../docs/archive/plans/2027-01-01-g1-core-syntax-set.md)), the kept G2 functions and closures set (2027-01-01; [archived plan](../../docs/archive/plans/2027-01-01-g2-functions-and-closures.md)), and the kept G3 generics, interfaces, and type aliases set (2027-01-01; [archived plan](../../docs/archive/plans/2027-01-01-g3-generics-interfaces-and-aliases.md)), the kept G4 numbers and text set (2027-01-01; [archived plan](../../docs/archive/plans/2027-01-01-g4-numbers-and-text.md)), and the kept G5 error values and early exit set (2027-01-02; [archived plan](../../docs/archive/plans/2027-01-02-g5-error-values-and-early-exit.md)); the earlier single-form v1 experiments were rejected and reverted.

| File | What it is |
| --- | --- |
| [reference.md](reference.md) | The language reference given to the agent in context. Within the token budget. |
| [semantics.md](semantics.md) | Live v0 rules kept outside the reference: pinned grammar and semantics, CLI contract, runtime model and evaluation order, test runner, and real and fake provider edge cases. |
| [stdlib.md](stdlib.md) | One-line stdlib signatures and rules (M2 generates this list from compiler tables; `kriv spec` prints it after the reference). |
| [errors.md](errors.md) | The error catalog: compile errors (`KRV-Exxx`), runtime failures (`KRV-Rxxx`) and test failures (`KRV-Txxx`), each with a `fix` or `no-fix` state and a reason. M4 added `KRV-E337`..`KRV-E342`; `KRV-E344` adds the `while` no-fix diagnostic. |
| [no-fix.md](no-fix.md) | The visible no-fix list, generated from `errors.md`: every compile class without a safe patch and its stored reason. `kriv spec` prints the same list. |
| [counts.md](counts.md) | Generated counts: error codes, fix share, repair fixtures, stdlib signatures, reference size, token gate, measured tokens, and task-set counts. Never edit by hand. |
| [reference-tokens.json](reference-tokens.json) | Measured tokenizer counts for `reference.md` (`cl100k_base`, `o200k_base`); re-measure when the reference changes. |
| [m0-errors.md](m0-errors.md) | The error list for the error classes from the kept TypeScript baseline (`hy4-flash`, no thinking), in cost order, and how Kriv answers each. |
| [repairs/](repairs/README.md) | Broken programs with their exact error data and one-patch repairs; every `fix` class has at least one fixture. |
| [spec_sources.mjs](spec_sources.mjs) | Shared spec-source reader: parses `errors.md` and `stdlib.md`, measures `reference.md`, parses and validates the repair fixtures (numbering, shape, message templates, patches that give `fixed/`, fix-class coverage, README table), lists the task sets, and computes the counts ledger. Used by `gen_tables.mjs` (writes) and `verify.mjs` (checks). |
| [verify.mjs](verify.mjs) | Spec checks built on [spec_sources.mjs](spec_sources.mjs) and [docs/development/routes.mjs](../../docs/development/routes.mjs): checks the budget, keyword list, catalog, no-fix list, stdlib list, that `bench/reference/kriv.md` matches the reference and stdlib, M0 coverage, reports the repair-fixture problems from `spec_sources.mjs`, checks the counts ledger, every repo doc link and anchor, doc reachability from README or AGENTS, and that route and step data in `docs/development/routes.mjs` is complete. |

## Run the checks

```bash
node kriv/spec/verify.mjs
```

No npm dependencies; it imports the local `spec_sources.mjs` and `docs/development/routes.mjs` modules. The script exits 0 when every check passes. CI runs it on pushes to `main` and pull requests ([.github/workflows/spec.yml](../../.github/workflows/spec.yml)).

## Token budget

The core plan sets a 2,000-token budget for the whole reference (types, effects, test rules). `reference.md` holds all of those. The CI check in `verify.mjs` uses a deterministic conservative estimate, `ceil(chars / 3.4)`. Measured tokenizer counts are in [reference-tokens.json](reference-tokens.json); [counts.md](counts.md) gives the current gate, size, and measured counts. `kriv spec` prints the reference plus the generated stdlib, error and no-fix tables, and `verify.mjs` remains the regression gate.
