# Active patch plan: none

Status: no fix or diagnostic plan is open. Do not start a new fix class or a dev run until a new target is chosen with the target rule in [context.md](context.md#rules-for-new-fixes) and planned here.

Finished and rejected work is in the [archive index](../archive/plans/README.md): while diagnostic (done), E007 narrow fix (rejected), E319 Json/null fix (rejected), and error detail (rejected). The dev numbers and decisions for each run are in [dev-results.md](dev-results.md).

## Why no new fix now

The M5 feasibility review found no other safe deterministic narrow patch among the target classes. `KRV-E007`, `KRV-E303`, and `KRV-E324` need the author's value, branch, or null check; `KRV-T001` is a logic test failure; `KRV-E101` needs a loop rewrite; and the other `KRV-E319` pairs need the author's null check or fallback. Class costs are in [dev-results.md](dev-results.md); the rules are in [context.md](context.md#rules-for-new-fixes).

## Next work

Choose a non-fix direction, such as a clearer reference or examples, or a repeat dev run to measure variance. The error-detail non-fix option was tested and rejected; do not retry it without a new plan. Add a new plan here before any fix or diagnostic work.
