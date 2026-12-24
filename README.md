# Kriv-AFPL
Agent-first Programming Language

- [Agent guide](AGENTS.md): the entry point for AI agents — route by change type, guardrails, and links to the owner docs.
- [Glossary](GLOSSARY.md): the domain terms — fix round, one-try rate, dev set, held-out and held-out v2 sets, and more.
- [Development workflow](docs/development/README.md): the step-by-step work loop, checklists, and templates for fixes, diagnostics, docs, and benchmark runs.
- [Archived plans](docs/archive/plans/README.md): the folder and index for finished, replaced, or rejected plans.
- [Visual stage plan](docs/plan-visual.md): a picture of stages M0 to M5.
- [Full core plan](docs/core-plan.md): the complete plan and rules.
- [Project progress](docs/progress/README.md): current state, dev results table, dated work log, and the active v1 plan (Phase 0 locked) with links to archived plans.
- [Benchmark harness](bench/README.md): how the dev, held-out, and held-out v2 tasks, checks, and run commands work; [benchmark reports](bench/results/README.md) lists the report pairs and results by stage and phase.
- [Kriv v0 spec](kriv/spec/README.md): the frozen M1 language reference, error catalog, TypeScript baseline error list, broken programs with repairs, the visible no-fix list, and the generated [counts ledger](kriv/spec/counts.md).
- [M1 decisions](docs/m1-decisions.md): the settled v0 questions (syntax, types, memory, errors, modules, needs, stdlib) and the M1 results.
- [M2 decisions](docs/m2-decisions.md): the Rust compiler and runtime, C output, driver commands, and the M2 sample.
- [M2 sample](kriv/examples/sample/app.kriv): a pure program that compiles to a native binary and passes its tests; [broken copy](kriv/examples/sample-broken/app.kriv) repaired by one `kriv fix`.
- [M3 decisions](docs/m3-decisions.md): real and fake world providers, test isolation and timeout, and the M3 world example.
- [M3 world example](kriv/examples/world/app.kriv): a program with HTTP retry, files, clock, and random, with 7 tests that pass twice and a real build.
- [M4 decisions](docs/m4-decisions.md): fix coverage — six new safe fix classes, a repair fixture for every fix class, one patch across files, and the visible no-fix list.
- [M5 decisions](docs/m5-decisions.md): the Kriv dev-set and held-out task files, the dev-set TypeScript and Kriv baselines at one fixed model and setting (`hy4-flash`, thinking off), the Kriv no-fix comparison, the final revised held-out set runs (one run per language), and the M5 close-out.
- [M5 final short report](docs/m5-report.md): the first real number from the dev and held-out baselines, the limits, and the next step (more fixes for the top no-fix compile classes).
- [Kriv baseline report](bench/results/m5/baseline-kriv-hy4-flash-nothinking.md): Kriv v0 run on the 25 dev tasks with `hy4-flash` and no thinking (`reasoning_effort=none`; one-try rate 56.0%, final pass 92.0%).
- [Kriv no-fix comparison report](bench/results/m5/baseline-kriv-hy4-flash-nothinking-nofix.md): the same Kriv run with the offered fix patches removed (`--no-fix`; one-try rate 56.0%, final pass 88.0%).
- [TypeScript baseline report](bench/results/m5/baseline-typescript-hy4-flash-nothinking.md): TypeScript run on the 25 dev tasks with the same `hy4-flash` model and setting (one-try rate 96.0%, final pass 96.0%).
- [Held-out TypeScript report](bench/results/m5/baseline-typescript-heldout-hy4-flash-nothinking.md): TypeScript run on the 25 held-out tasks with the same model and setting (final revised tests; one-try rate 100.0%, final pass 100.0%; 25/25 one-try).
- [Held-out Kriv report](bench/results/m5/baseline-kriv-heldout-hy4-flash-nothinking.md): Kriv v0 run on the same 25 held-out tasks (final revised tests; one-try rate 88.0%, final pass 96.0%).
- [No-fix list](kriv/spec/no-fix.md): the compile error classes without a safe patch, each with its stored reason.

The language is in `kriv/` (`compiler`, `runtime`, `spec`, and `examples`). `bench/` holds the benchmark harness, and `docs/` holds the plans, decisions, the M5 final short report, progress notes, the development workflow, and archived plans. The module map is in [Project context](docs/progress/context.md#file-map). Run every required local repo check with `node check.mjs`, or one change route's checks with `node check.mjs <route>` (routes and steps are in [docs/development/routes.mjs](docs/development/routes.mjs); prerequisites are in [docs/progress/context.md](docs/progress/context.md#commands)). Run commands with `--manifest-path kriv/Cargo.toml`, for example `cargo test --workspace --manifest-path kriv/Cargo.toml`, or run Cargo from inside `kriv/`. Run the spec checks alone with `node kriv/spec/verify.mjs`. CI runs the spec checks on every push to `main` and pull request ([spec.yml](.github/workflows/spec.yml)). The full command runs on pushes to `main` and pull requests that change `kriv/`, `bench/`, `check.mjs`, `docs/development/routes.mjs`, or workflows ([ci.yml](.github/workflows/ci.yml)).
