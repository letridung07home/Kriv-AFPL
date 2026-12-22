# Kriv-AFPL
Agent-first Programming Language

- [Visual stage plan](docs/plan-visual.md): a picture of stages M0 to M5.
- [Full core plan](docs/core-plan.md): the complete plan and rules.
- [Benchmark harness](bench/README.md): how the dev tasks and baseline reports work.
- [Kriv v0 spec](kriv/spec/README.md): the frozen M1 language reference, error catalog, M0 error list, 19 broken programs with repairs, and the visible no-fix list.
- [M1 decisions](docs/m1-decisions.md): the settled v0 questions (syntax, types, memory, errors, modules, needs, stdlib) and the M1 results.
- [M2 decisions](docs/m2-decisions.md): the Rust compiler and runtime, C output, driver commands, and the M2 sample.
- [M2 sample](kriv/examples/sample/app.kriv): a pure program that compiles to a native binary and passes its tests; [broken copy](kriv/examples/sample-broken/app.kriv) repaired by one `kriv fix`.
- [M3 decisions](docs/m3-decisions.md): real and fake world providers, test isolation and timeout, and the M3 world example.
- [M3 world example](kriv/examples/world/app.kriv): a program with HTTP retry, files, clock, and random, with 7 tests that pass twice and a real build.
- [M4 decisions](docs/m4-decisions.md): fix coverage — six new safe fix classes, a repair fixture for every fix class, one patch across files, and the visible no-fix list.
- [M5 decisions](docs/m5-decisions.md): the Kriv dev-set task files, the first Kriv baseline, the model-matched TypeScript baseline, and what is still open for M5.
- [Kriv baseline report](bench/results/baseline-kriv.md): first Kriv v0 run on the 25 dev tasks with `hy4-flash` (one-try rate 92.0%).
- [Model-matched TypeScript baseline report](bench/results/baseline-typescript-hy4-flash-default.md): TypeScript run on the 25 dev tasks with the same `hy4-flash` model and settings (one-try rate 100.0%).
- [No-fix list](kriv/spec/no-fix.md): the 55 compile error classes without a safe patch, each with its stored reason.

The language is in `kriv/` (`compiler`, `runtime`, `spec`, and `examples`). `bench/` holds the benchmark harness, and `docs/` holds the plans and decisions. Run commands with `--manifest-path kriv/Cargo.toml`, for example `cargo test --workspace --manifest-path kriv/Cargo.toml`, or run Cargo from inside `kriv/`. Run the spec checks with `node kriv/spec/verify.mjs`.
