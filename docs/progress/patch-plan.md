# Active patch plan: none

Status: no fix or diagnostic plan is open. Do not start a new fix class or a dev run until a new target is chosen with the target rule in [m5-report.md](../m5-report.md#recommendation-more-fixes) and planned here.

Finished and rejected work is archived in [docs/archive/plans/](../archive/plans/README.md):

- [while diagnostic (done)](../archive/plans/2026-12-22-while-diagnostic.md): `KRV-E344` is kept as a no-fix class with loop recovery.
- [E007 narrow fix (rejected)](../archive/plans/2026-12-22-e007-narrow-fix.md): `KRV-E343` is not kept; the code and report stay on `experiment/e007-narrow-fix` (`e3138c1`).
- [E319 Json/null fix (rejected)](../archive/plans/2026-12-23-e319-json-null.md): `KRV-E345` is not added. The narrow scope (`Json` compared with literal `null`) has zero dev hits, and held-out has one round in a passing task. No code, fixture, or catalog row was added.
- [Error detail for no-fix compile errors (rejected)](../archive/plans/2026-12-23-error-detail.md): stored `reason` plus `found` and `needed` in Kriv compile feedback is not kept. The dev run raised one-try 60.0% to 76.0% and lowered mean fix rounds 1.36 to 1.16, but final pass fell 96.0% to 88.0% with 3 new failures. The compiler, harness, spec, test, and preamble edits are reverted; the report pair is kept in `bench/results/`, and no `experiment/` branch was pushed. Held-out was skipped.

## Why no new fix now

The M5 feasibility review found no other safe deterministic narrow patch among the target classes. In the kept dev run (`while` diagnostic), the top classes are `KRV-E007` 4.7, `KRV-E324` 4.4, `KRV-E344` 4.1, `KRV-E303` 3.1, `KRV-T001` 3.0, `KRV-E319` 2.7, and `KRV-E101` 1.6. `KRV-E007`, `KRV-E303`, and `KRV-E324` need the author's value, branch, or null check; `KRV-T001` is a logic test failure; `KRV-E101` needs a loop rewrite; and the other `KRV-E319` pairs need the author's null check or fallback.

## Next work

Choose a non-fix direction, such as a clearer reference or examples, or a repeat dev run to measure variance. The error-detail non-fix option was tested and rejected; do not retry it without a new plan. Follow the rules and success measure in [m5-report.md](../m5-report.md#recommendation-more-fixes) and [context.md](context.md#rules-for-new-fixes). Add a new plan here before any fix or diagnostic work.
