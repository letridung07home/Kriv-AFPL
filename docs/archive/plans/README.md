# Archived plans

This folder holds finished, replaced, or rejected plans kept for history. The active plan, when one exists, is in [patch-plan.md](../../progress/patch-plan.md) (currently the active G6 concurrency and services growth plan, Phase 0 draft). Archived stage records, logs, and results are in the [archive index](../README.md).

Do not edit archived plans to match new decisions. Add a short note at the top if you need to link to a newer plan.

## What goes here

- A plan that a newer plan replaces.
- A completed stage plan or work plan that no longer guides current work.
- A rejected plan worth keeping as a record. Its code, if any, stays on the matching `experiment/` branch.

Do not archive:

- current active plans;
- raw benchmark data; keep runs in `bench/runs/` and kept reports in `bench/results/`.

## Naming and format

- One plan file: `YYYY-MM-DD-<short-name>.md`, using the date it is archived.
- Several files: `YYYY-MM-DD-<short-name>/README.md` with the same header.
- Start each archived plan with the header template in [templates.md](../../development/templates.md#archived-plan-header). Keep the original text, dates, and links after the header. Fix relative links if the folder depth changes.
- Add every archived plan to the index below, newest first.

## How to archive

1. **Copy or move.** Copy the old plan text when you replace an active plan, so active paths stay valid. Move the file only when you retire it and no active doc uses its old path.
2. **Add the archive header** from [templates.md](../../development/templates.md#archived-plan-header). Set `Replaced by` to a link to the current plan, or `None` when there is no replacement.
3. **Add an index row** below: archive date, plan, outcome, current plan link, and archived file link.
4. **Update links.** If the plan is still active, replace its old details in the active plan with a short status line and a link to the archived file. If you moved the file, update links in active docs.
5. **Run checks.** `node kriv/spec/verify.mjs` checks archived plan links automatically; run `git diff --check` too.
6. **Record the move** in [progress-log.md](../../progress/progress-log.md) if it changes current state or links.

Checklist: [workflow.md](../../development/workflow.md#e-archive-an-old-plan).

## Index

| Archived | Plan | Outcome | Current replacement | File |
| --- | --- | --- | --- | --- |
| 2027-01-02 | G5 — error values and early exit | kept | None | [2027-01-02-g5-error-values-and-early-exit.md](2027-01-02-g5-error-values-and-early-exit.md) |
| 2027-01-01 | G4 — numbers and text | kept | None | [2027-01-01-g4-numbers-and-text.md](2027-01-01-g4-numbers-and-text.md) |
| 2027-01-01 | G3 — generics, interfaces, and type aliases | kept | None | [2027-01-01-g3-generics-interfaces-and-aliases.md](2027-01-01-g3-generics-interfaces-and-aliases.md) |
| 2027-01-01 | G2 — functions and closures | kept | None | [2027-01-01-g2-functions-and-closures.md](2027-01-01-g2-functions-and-closures.md) |
| 2027-01-01 | G1 — core syntax set | kept | None | [2027-01-01-g1-core-syntax-set.md](2027-01-01-g1-core-syntax-set.md) |
| 2027-01-01 | v1 — syntax familiarity and adaptation | done | [G1 — core syntax set](2027-01-01-g1-core-syntax-set.md) | [2027-01-01-v1-syntax-familiarity.md](2027-01-01-v1-syntax-familiarity.md) |
| 2026-12-24 | M6 — measure reliably, then cut translation errors | done | [v1 — syntax familiarity and adaptation](2027-01-01-v1-syntax-familiarity.md) | [2026-12-24-m6-translation-errors.md](2026-12-24-m6-translation-errors.md) |
| 2026-12-23 | Error detail for no-fix compile errors | rejected | None | [2026-12-23-error-detail.md](2026-12-23-error-detail.md) |
| 2026-12-23 | E319 Json/null fix (`KRV-E345`) | rejected | None | [2026-12-23-e319-json-null.md](2026-12-23-e319-json-null.md) |
| 2026-12-22 | while diagnostic (`KRV-E344`) | done | None | [2026-12-22-while-diagnostic.md](2026-12-22-while-diagnostic.md) |
| 2026-12-22 | E007 narrow fix (`KRV-E343`) | rejected | None | [2026-12-22-e007-narrow-fix.md](2026-12-22-e007-narrow-fix.md) |
