# Kriv v0 spec (M1)

This folder is the frozen v0 language spec from milestone M1 of [docs/core-plan.md](../../docs/core-plan.md). Decisions and rationale are in [docs/m1-decisions.md](../../docs/m1-decisions.md).

Paths in `reference.md` that start with `spec/` are relative to the `kriv/` folder. For example, `spec/stdlib.md` is `kriv/spec/stdlib.md` from the repository root.

| File | What it is |
| --- | --- |
| [reference.md](reference.md) | The language reference given to the agent in context. Within the 2,000-token budget. |
| [stdlib.md](stdlib.md) | One-line stdlib signatures and rules (M2 generates this list from compiler tables; `kriv spec` prints it after the reference). |
| [errors.md](errors.md) | The error catalog: compile errors (`KRV-Exxx`), runtime failures (`KRV-Rxxx`) and test failures (`KRV-Txxx`), each with a `fix` or `no-fix` state and a reason. |
| [m0-errors.md](m0-errors.md) | The error list for the top error classes from the M0 TypeScript baseline, in cost order, and how Kriv answers each. |
| [repairs/](repairs/README.md) | 10 broken programs with their exact error data and one-patch repairs. |
| [verify.mjs](verify.mjs) | Checks the budget, keyword list, catalog, stdlib list, M0 coverage, all 10 repairs (patches and messages), docs numbers and links. |

## Run the checks

```bash
node kriv/spec/verify.mjs
```

No dependencies. The script exits 0 when every check passes.

## Token budget

The core plan says the full grammar fits in 2,000 tokens and targets the whole reference (types, effects, test rules) at or below 2,000 tokens. `reference.md` holds all of those. The CI check in `verify.mjs` uses a deterministic conservative estimate, `ceil(chars / 3.4)`. Measured tokenizer counts for the frozen file are recorded in [docs/m1-decisions.md](../../docs/m1-decisions.md). When M2 adds `kriv spec`, the generated tables replace the hand-kept one-line lists and `verify.mjs` remains the regression gate.
