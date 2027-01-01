# Kriv-AFPL
Agent-first Programming Language

## What Kriv is for

Kriv-AFPL is an agent-first programming language. It has two goals. **Growth:** Kriv can express the programs its users need; see the [language target](docs/progress/language-target.md). **Performance:** AI agents write correct programs in fewer fix rounds; the main number is the **one-try rate** ([definition](GLOSSARY.md)) on the same tasks and tests, measured against TypeScript at one fixed setting. Owner of the full goal and current stage: [Project context: Goal](docs/progress/context.md#goal).

- [Agent guide](AGENTS.md): the entry point for AI agents — route by change type, guardrails, and links to the owner docs.
- [Glossary](GLOSSARY.md): the domain terms — fix round, one-try rate, dev set, held-out and held-out v2 sets, and more.
- [Development workflow](docs/development/workflow.md): the change loop, the growth and performance gates, file checklists, check rules, and templates for fixes, diagnostics, language features, docs, and benchmark runs.
- [Language target](docs/progress/language-target.md): the growth goal, the feature sets Kriv needs in order, and the growth gate.
- [Project progress](docs/progress/README.md): current state and next steps; the G1 core syntax set, G2 functions and closures set, and G3 generics, interfaces, and type aliases set are kept in the v1 files and all three plans are archived; the G4 numbers and text growth plan is active at [patch-plan.md](docs/progress/patch-plan.md) with Phase 1 implemented in the v1 files and Phase 2 next.
- [Benchmark harness](bench/README.md): how the dev, held-out, and held-out v2 tasks, checks, and run commands work; [benchmark reports](bench/results/README.md) lists the report pairs and results by stage and phase.
- [Kriv v0 spec](kriv/spec/README.md): the frozen language reference, error catalog, semantics notes, TypeScript baseline error list, broken programs with repairs, the visible no-fix list, and the generated [counts ledger](kriv/spec/counts.md).
- [M2 sample](kriv/examples/sample/app.kriv): a pure program that compiles to a native binary and passes its tests; [broken copy](kriv/examples/sample-broken/app.kriv) repaired by one `kriv fix`.
- [G1 core syntax example](kriv/examples/v1-core-syntax/app.kriv): the v1 example for `while`, bare statement `match` arms, `from` names, and `?.`/`??`/`?:`, with [route support](kriv/examples/v1-core-syntax/route.kriv) and 3 tests that pass twice.
- [G2 functions and closures example](kriv/examples/v1-functions/app.kriv): the v1 example for function types, lambdas, closures, and the four `List` helpers, with [helper module](kriv/examples/v1-functions/ops.kriv) and 3 tests that pass twice.
- [G3 generics, interfaces, and aliases example](kriv/examples/v1-generics/app.kriv): the v1 example for generic types and functions, interfaces and bounds, and type aliases, with [contracts](kriv/examples/v1-generics/contracts.kriv) and [ops](kriv/examples/v1-generics/ops.kriv) modules and 3 tests that pass twice.
- [G4 numbers and text example](kriv/examples/v1-numbers-text/app.kriv): the v1 example for `Float`, math and character/text helpers, `Json.Float`, and `[Float]` sort, with [metrics](kriv/examples/v1-numbers-text/metrics.kriv) and 3 tests that pass twice.
- [M3 world example](kriv/examples/world/app.kriv): a program with HTTP retry, files, clock, and random, with 7 tests that pass twice and a real build.
- [No-fix list](kriv/spec/no-fix.md): the compile error classes without a safe patch, each with its stored reason.
- [Archive](docs/archive/README.md): stage records (M1-M5 plans and reports), old progress-log entries, old dev results, and the index of archived plans.

The language is in `kriv/` (`compiler`, `runtime`, `spec`, and `examples`). `bench/` holds the benchmark harness, and `docs/` holds the plan pointer and progress notes, the development workflow, and archived records. The module map is in [Project context](docs/progress/context.md#file-map). Run every required local repo check with `node check.mjs`, or one change route's checks with `node check.mjs <route>` (routes and steps are in [docs/development/routes.mjs](docs/development/routes.mjs); prerequisites are in [docs/progress/context.md](docs/progress/context.md#commands)). Run commands with `--manifest-path kriv/Cargo.toml`, for example `cargo test --workspace --manifest-path kriv/Cargo.toml`, or run Cargo from inside `kriv/`. Run the spec checks alone with `node kriv/spec/verify.mjs`. CI runs the spec checks on every push to `main` and pull request ([spec.yml](.github/workflows/spec.yml)). The full command runs on pushes to `main` and pull requests that change `kriv/`, `bench/`, `check.mjs`, `docs/development/routes.mjs`, or workflows ([ci.yml](.github/workflows/ci.yml)).
