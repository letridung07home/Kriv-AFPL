# Progress log

Newest entry first. One short entry per work block: goal, done, checks, decision, next. Update [README.md](README.md) and [dev-results.md](dev-results.md) when the current state or dev numbers change.

## 2026-12-22 — Audit pass on the progress folder

- **Goal:** check the new progress files against the M5 reports, raw logs, and spec checks.
- **Done:** corrected E007 evidence from the raw logs (10 failing dev checks in 5 tasks; `next-birthday` is `found if`), noted that the one-error E007 fixture depends on parser recovery, added the full count-update checklist, fixed cause labels and the `gen_tables.mjs` wording, and removed repeated rules.
- **Checks:** `node kriv/spec/verify.mjs` passed 21/21 checks, and `git diff --check` was clean.
- **Next:** implement the E007 narrow fix first, then E319, per [patch-plan.md](patch-plan.md).

## 2026-12-22 — Add the progress folder

- **Goal:** create one place for project context, dev numbers, and the next fix plan.
- **Done:** added `docs/progress/` with [README.md](README.md), [context.md](context.md), [dev-results.md](dev-results.md), [patch-plan.md](patch-plan.md), and this log; linked the folder from the root [README.md](../../README.md).
- **Checks:** `node kriv/spec/verify.mjs` passed 21/21 checks, and all relative links resolved.
- **Decision:** keep current state, stable context, dev results, and the patch plan in separate files; raw reports stay in `bench/results/`.
- **Next:** implement the E007 narrow fix first, then E319, per [patch-plan.md](patch-plan.md).

## 2026-12-22 — E007 and E319 feasibility review

- **Goal:** review the top no-fix compile classes from the M5 report and find safe deterministic patches.
- **Done:** reviewed all 9 target classes against the compiler rules and the dev and held-out error logs.
- **Decision:** two narrow safe patches only: E007 statement-position match arm statement (`fail`/`return`) wrapped in `{ ... }`, and E319 `Json` compared with literal `null` changed to `Json.Null`. The other 7 classes stay no-fix.
- **Next:** fixture plan and catalog changes in [patch-plan.md](patch-plan.md).

## 2026-12-22 — M5 close-out

- **Goal:** publish the final M5 short report and mark M5 complete.
- **Done:** added [m5-report.md](../m5-report.md); updated M5 status in docs and README; PR #14 merged into `main` at `d2f6fa0`.
- **Checks:** `node kriv/spec/verify.mjs` passed 21/21; `git diff --check` was clean before the merge.
- **Decision:** next step is **more fixes**, focused on the top no-fix compile classes; the success measure is in [m5-report.md](../m5-report.md).
- **Next:** feasibility pass on the top classes; baseline dev numbers are in [dev-results.md](dev-results.md).
