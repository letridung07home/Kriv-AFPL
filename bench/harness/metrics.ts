import type { Cause, CheckLogEntry, Language } from "./types.ts";
import type { RoundRecord, RunAnalysis } from "./rounds.ts";

export interface TaskReport {
  id: string;
  title: string;
  difficulty: string;
  needs: string[];
  finalPass: boolean;
  fixRounds: number;
  versions: number;
  checks: number;
  firstDraft: RunAnalysis["firstDraft"];
  finalCause: Cause | null;
  finalErrorClasses: string[];
  rounds: RoundRecord[];
  protocolNotes: string[];
  timing: {
    preparedAt: string | null;
    lastCheckAt: string | null;
    wallClockMs: number | null;
    checkTimeMs: number;
    verifyDurationMs: number;
  };
  finalSolution: { path: string; content: string }[];
  checkLog: CheckLogEntry[];
}

export interface ErrorClassCost {
  errorClass: string;
  causes: string[];
  roundsCost: number;
  roundsPrimary: number;
  occurrences: number;
  tasks: number;
  shareOfFixRounds: number;
}

export interface Distribution {
  count: number;
  total: number;
  mean: number | null;
  median: number | null;
}

export interface Metrics {
  tasks: number;
  passed: number;
  finalPassRate: number;
  oneTryRate: number;
  oneTryCount: number;
  firstDraftPassRate: number;
  meanFixRounds: number | null;
  medianFixRounds: number | null;
  meanFixRoundsPassed: number | null;
  shareZeroRounds: number;
  shareOneRound: number;
  shareTwoPlusRounds: number;
  fixRoundsApplied: number;
  fixRoundsSucceeded: number;
  fixSuccessRate: number | null;
  roundCauses: Record<string, number>;
  firstDraftCauses: Record<string, number>;
  errorClassCosts: ErrorClassCost[];
  wallClockMs: Distribution;
  checkTimeMs: Distribution;
}

export interface ReportMeta {
  title?: string;
  runId: string;
  suite: string;
  language?: Language;
  agent: string;
  model?: string;
  reasoningEffort?: string | null;
  concurrency?: number;
  noFix?: boolean;
  krivV1?: boolean;
  maxFixRounds: number;
  createdAt: string;
  collectedAt: string;
  notes: string[];
}

export interface FullReportRef {
  url: string;
  bytes: number;
  sha256: string;
}

export interface BenchSummary {
  meta: ReportMeta;
  metrics: Metrics;
  tasks: TaskReport[];
}

// Small JSON kept in git: the summary plus a link to the full report file.
export interface ReportSummary {
  meta: ReportMeta;
  metrics: Metrics;
  fullReport: FullReportRef;
}

function mean(values: number[]): number | null {
  if (values.length === 0) return null;
  return values.reduce((a, b) => a + b, 0) / values.length;
}

function median(values: number[]): number | null {
  if (values.length === 0) return null;
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  if (sorted.length % 2 === 1) return sorted[mid];
  return (sorted[mid - 1] + sorted[mid]) / 2;
}

function distribution(values: number[]): Distribution {
  return {
    count: values.length,
    total: values.reduce((a, b) => a + b, 0),
    mean: mean(values),
    median: median(values),
  };
}

export function computeMetrics(tasks: TaskReport[]): Metrics {
  const n = tasks.length;
  const passedTasks = tasks.filter((t) => t.finalPass);
  const oneTryTasks = passedTasks.filter((t) => t.fixRounds <= 1);
  const rounds: { taskId: string; round: RoundRecord }[] = [];
  for (const task of tasks) {
    for (const round of task.rounds) rounds.push({ taskId: task.id, round });
  }
  const applied = rounds.length;
  const succeeded = rounds.filter((r) => r.round.fixSuccess).length;

  const roundCauses: Record<string, number> = {};
  for (const { round } of rounds) {
    const key = round.cause ?? "unlabeled";
    roundCauses[key] = (roundCauses[key] ?? 0) + 1;
  }

  const firstDraftCauses: Record<string, number> = {};
  for (const task of tasks) {
    if (!task.firstDraft) continue;
    const key = task.firstDraft.pass ? "pass" : task.firstDraft.cause ?? "unknown";
    firstDraftCauses[key] = (firstDraftCauses[key] ?? 0) + 1;
  }

  const classMap = new Map<
    string,
    {
      roundsCost: number;
      roundsPrimary: number;
      occurrences: number;
      tasks: Set<string>;
      causes: Set<string>;
    }
  >();
  const ensure = (errorClass: string) => {
    let row = classMap.get(errorClass);
    if (!row) {
      row = {
        roundsCost: 0,
        roundsPrimary: 0,
        occurrences: 0,
        tasks: new Set<string>(),
        causes: new Set<string>(),
      };
      classMap.set(errorClass, row);
    }
    return row;
  };
  for (const { taskId, round } of rounds) {
    if (round.errorClasses.length > 0) {
      const share = 1 / round.errorClasses.length;
      for (const errorClass of round.errorClasses) {
        const row = ensure(errorClass);
        row.roundsCost += share;
        row.tasks.add(taskId);
        if (round.cause) row.causes.add(round.cause);
        if (errorClass === round.primaryErrorClass) row.roundsPrimary += 1;
      }
    }
  }
  for (const task of tasks) {
    for (const entry of task.checkLog) {
      if (entry.pass || entry.verify) continue;
      for (const errorClass of entry.errorClasses) {
        const row = ensure(errorClass);
        row.occurrences += 1;
        row.tasks.add(task.id);
      }
    }
  }
  const errorClassCosts: ErrorClassCost[] = [...classMap.entries()]
    .map(([errorClass, row]) => ({
      errorClass,
      causes: [...row.causes].sort(),
      roundsCost: row.roundsCost,
      roundsPrimary: row.roundsPrimary,
      occurrences: row.occurrences,
      tasks: row.tasks.size,
      shareOfFixRounds: applied > 0 ? row.roundsCost / applied : 0,
    }))
    .sort(
      (a, b) =>
        b.roundsCost - a.roundsCost ||
        b.roundsPrimary - a.roundsPrimary ||
        b.occurrences - a.occurrences ||
        a.errorClass.localeCompare(b.errorClass),
    );

  const wallValues = tasks
    .map((t) => t.timing.wallClockMs)
    .filter((v): v is number => v !== null && v !== undefined);
  const checkValues = tasks.map((t) => t.timing.checkTimeMs);
  const roundsValues = tasks.map((t) => t.fixRounds);
  const passedRounds = passedTasks.map((t) => t.fixRounds);

  return {
    tasks: n,
    passed: passedTasks.length,
    finalPassRate: n > 0 ? passedTasks.length / n : 0,
    oneTryRate: n > 0 ? oneTryTasks.length / n : 0,
    oneTryCount: oneTryTasks.length,
    firstDraftPassRate: n > 0 ? tasks.filter((t) => t.firstDraft?.pass).length / n : 0,
    meanFixRounds: mean(roundsValues),
    medianFixRounds: median(roundsValues),
    meanFixRoundsPassed: mean(passedRounds),
    shareZeroRounds: n > 0 ? passedTasks.filter((t) => t.fixRounds === 0).length / n : 0,
    shareOneRound: n > 0 ? passedTasks.filter((t) => t.fixRounds === 1).length / n : 0,
    shareTwoPlusRounds: n > 0 ? tasks.filter((t) => t.fixRounds >= 2).length / n : 0,
    fixRoundsApplied: applied,
    fixRoundsSucceeded: succeeded,
    fixSuccessRate: applied > 0 ? succeeded / applied : null,
    roundCauses,
    firstDraftCauses,
    errorClassCosts,
    wallClockMs: distribution(wallValues),
    checkTimeMs: distribution(checkValues),
  };
}

function pct(value: number): string {
  return `${(value * 100).toFixed(1)}%`;
}

function fixed(value: number | null, digits = 2): string {
  if (value === null) return "n/a";
  return value.toFixed(digits);
}

function tableCell(text: string): string {
  return text.replace(/\|/g, "\\|").replace(/\n/g, " ");
}

export function renderMarkdown(summary: BenchSummary | ReportSummary): string {
  const { meta, metrics } = summary;
  const tasks = "tasks" in summary ? summary.tasks : undefined;
  const language: Language = meta.language ?? "typescript";
  const lines: string[] = [];
  lines.push(`# ${meta.title ?? "Kriv benchmark report"}`);
  lines.push("");
  for (const note of meta.notes) {
    lines.push(note);
    lines.push("");
  }
  lines.push("## Run");
  lines.push("");
  lines.push("| Field | Value |");
  lines.push("| --- | --- |");
  lines.push(`| Run ID | ${tableCell(meta.runId)} |`);
  lines.push(`| Suite | ${tableCell(meta.suite)} (${metrics.tasks} tasks) |`);
  lines.push(
    `| Language baseline | ${
      language === "kriv"
        ? meta.krivV1 === true
          ? "Kriv v1 (kriv-v1 check + kriv-v1 test, gcc backend)"
          : "Kriv v0 (kriv check + kriv test, gcc backend)"
        : "TypeScript (Node.js 24, tsc strict)"
    } |`,
  );
  if (meta.krivV1 === true) {
    lines.push(`| Kriv rules | v1 |`);
  }
  lines.push(`| Agent | ${tableCell(meta.agent)}${meta.model ? ` (${tableCell(meta.model)})` : ""} |`);
  const reasoning =
    meta.reasoningEffort === undefined
      ? "n/a"
      : meta.reasoningEffort === null || meta.reasoningEffort === ""
        ? "unset (provider default)"
        : meta.reasoningEffort;
  lines.push(`| Reasoning effort | ${tableCell(reasoning)} |`);
  lines.push(`| Concurrency | ${meta.concurrency ?? "n/a"} |`);
  const fixPatches =
    meta.noFix === undefined ? "n/a" : meta.noFix ? "removed (no-fix run)" : "offered";
  lines.push(`| Fix patches | ${fixPatches} |`);
  lines.push(`| Fix-round limit | ${meta.maxFixRounds} (up to ${meta.maxFixRounds + 1} checks per task) |`);
  lines.push(`| Started | ${meta.createdAt} |`);
  lines.push(`| Collected | ${meta.collectedAt} |`);
  lines.push("");
  lines.push("## Headline numbers");
  lines.push("");
  lines.push("| Metric | Value | Definition |");
  lines.push("| --- | --- | --- |");
  lines.push(
    `| One-try rate | ${pct(metrics.oneTryRate)} (${metrics.oneTryCount}/${metrics.tasks}) | Passed all tests with 0 or 1 fix rounds |`,
  );
  lines.push(
    `| Final pass rate | ${pct(metrics.finalPassRate)} (${metrics.passed}/${metrics.tasks}) | Final solution passes all tests |`,
  );
  lines.push(
    `| Mean fix rounds | ${fixed(metrics.meanFixRounds)} | Mean applied fix rounds over all tasks |`,
  );
  lines.push(
    `| Median fix rounds | ${fixed(metrics.medianFixRounds)} | Median applied fix rounds over all tasks |`,
  );
  lines.push(
    `| Mean fix rounds (passed tasks) | ${fixed(metrics.meanFixRoundsPassed)} | Mean over tasks that passed |`,
  );
  lines.push(
    `| Share solved at 0 rounds | ${pct(metrics.shareZeroRounds)} | Passed on the first draft |`,
  );
  lines.push(
    `| Share at 2 or more rounds | ${pct(metrics.shareTwoPlusRounds)} | Tasks that needed at least 2 fix rounds |`,
  );
  lines.push(
    `| Fix success rate | ${
      metrics.fixSuccessRate === null
        ? "n/a"
        : `${pct(metrics.fixSuccessRate)} (${metrics.fixRoundsSucceeded}/${metrics.fixRoundsApplied})`
    } | Applied fixes that removed the primary error class and added no new class |`,
  );
  lines.push(
    `| Wall-clock per task | mean ${fixed(
      metrics.wallClockMs.mean === null ? null : metrics.wallClockMs.mean / 1000,
      1,
    )} s, median ${fixed(
      metrics.wallClockMs.median === null ? null : metrics.wallClockMs.median / 1000,
      1,
    )} s | Prepared workspace to last check (n=${metrics.wallClockMs.count}) |`,
  );
  lines.push(
    `| Check time per task | mean ${fixed(
      metrics.checkTimeMs.mean === null ? null : metrics.checkTimeMs.mean / 1000,
      2,
    )} s | Compile plus test time inside logged checks |`,
  );
  lines.push("");
  if (metrics.fixRoundsApplied === 0) {
    lines.push(
      "> Ceiling note: no fix rounds were applied because every task passed its first check. This run gives no error classes and cannot set the target yet. Add harder tasks or run a model that makes mistakes in a fresh context.",
    );
    lines.push("");
  }
  lines.push("## Rounds by cause");
  lines.push("");
  if (Object.keys(metrics.roundCauses).length === 0) {
    lines.push("No fix rounds were applied.");
  } else {
    lines.push("| Cause | Rounds | Share |");
    lines.push("| --- | ---: | ---: |");
    const entries = Object.entries(metrics.roundCauses).sort((a, b) => b[1] - a[1]);
    for (const [cause, count] of entries) {
      lines.push(
        `| ${cause} | ${count} | ${pct(metrics.fixRoundsApplied > 0 ? count / metrics.fixRoundsApplied : 0)} |`,
      );
    }
  }
  lines.push("");
  lines.push("First draft results (before any fix round):");
  lines.push("");
  if (Object.keys(metrics.firstDraftCauses).length === 0) {
    lines.push("No tasks.");
  } else {
    lines.push("| First draft cause | Tasks |");
    lines.push("| --- | ---: |");
    for (const [cause, count] of Object.entries(metrics.firstDraftCauses).sort((a, b) => b[1] - a[1])) {
      lines.push(`| ${cause} | ${count} |`);
    }
  }
  lines.push("");
  lines.push("## Error classes that cost the most rounds");
  lines.push("");
  const costRows = metrics.errorClassCosts.filter((row) => row.roundsCost > 0);
  if (costRows.length === 0) {
    lines.push("No error classes cost any rounds.");
  } else {
    lines.push(
      "| Error class | Cause | Rounds (shared cost) | Rounds (primary) | Failed-check occurrences | Tasks |",
    );
    lines.push("| --- | --- | ---: | ---: | ---: | ---: |");
    for (const row of costRows) {
      lines.push(
        `| \`${row.errorClass}\` | ${row.causes.join(", ") || "n/a"} | ${row.roundsCost.toFixed(1)} | ${
          row.roundsPrimary
        } | ${row.occurrences} | ${row.tasks} |`,
      );
    }
  }
  lines.push("");
  lines.push("## Per-task results");
  lines.push("");
  if (tasks === undefined) {
    const link = "fullReport" in summary ? summary.fullReport.url : null;
    lines.push(
      link
        ? `Per-task results, check logs, and final solutions are in the [full report](${link}).`
        : "Per-task results, check logs, and final solutions are in the full report JSON.",
    );
    lines.push("");
  } else {
    lines.push(
      "| Task | Needs | Final | Fix rounds | Round causes | First draft | Checks | Wall time (s) |",
    );
    lines.push("| --- | --- | --- | ---: | --- | --- | ---: | ---: |");
    for (const task of tasks) {
      const roundCauses =
        task.rounds.length === 0
          ? "-"
          : task.rounds
              .map((r) => `${r.round}:${r.cause ?? "post-pass-edit"}`)
              .join("; ");
      const firstDraft = task.firstDraft
        ? task.firstDraft.pass
          ? "PASS"
          : `FAIL (${task.firstDraft.primaryErrorClass ?? "unknown"})`
        : "no checks";
      const loggedChecks = task.checkLog.filter((e) => !e.verify).length;
      const wall =
        task.timing.wallClockMs === null ? "n/a" : (task.timing.wallClockMs / 1000).toFixed(1);
      lines.push(
        `| ${task.id} | ${task.needs.join(", ")} | ${task.finalPass ? "PASS" : "FAIL"} | ${
          task.fixRounds
        } | ${tableCell(roundCauses)} | ${tableCell(firstDraft)} | ${loggedChecks} | ${wall} |`,
      );
    }
    lines.push("");
  }
  lines.push("## Definitions");
  lines.push("");
  lines.push(
    "- **Fix round:** one corrective action by the agent after it gets failing feedback. A corrective action here is an edit to solution code. The first draft is round 0. Repeated checks on the same solution do not add a round.",
  );
  lines.push(
    "- **One-try rate:** share of tasks that pass all tests with 0 or 1 fix rounds.",
  );
  lines.push(
    "- **Final pass rate:** share of tasks whose final solution passes all tests within the check limit.",
  );
  lines.push(
    "- **Share solved at 0 rounds:** share of tasks that pass on the first draft. **Share at 2 or more rounds:** share of tasks that needed at least 2 applied fix rounds.",
  );
  lines.push(
    "- **Fix success rate:** share of applied fix rounds where the primary error class of the triggering feedback is absent from the next check and no new error class appears.",
  );
  lines.push(
    "- **Cause labels:** `compile-error-with-fix`, `compile-error-no-fix`, `test-failure`, `runtime-error`. A test failure is an assertion failure. A runtime error is a failed test with a non-assertion throw, a timeout, or a runner crash.",
  );
  lines.push(
    "- **Round attribution:** each round is labeled by the failing check that triggered the edit. The shared cost splits one round evenly over the error classes in that feedback. Primary cost counts only the first error class of that feedback. Failed-check occurrences count every failing check that contains the class.",
  );
  if (language === "kriv") {
    lines.push(
      "- **Kriv baseline:** compile errors carry a `state` (`fix` or `no-fix`). Feedback with any safe fix is labeled `compile-error-with-fix` and shows the exact patch. Test failures use `KRV-T001`..`KRV-T006` codes; an uncaught runtime failure in a test is labeled with its `KRV-Rxxx` code.",
    );
  } else {
    lines.push(
      "- **TypeScript baseline:** the compiler errors carry no structured fix, so compile errors are `compile-error-no-fix`; the `compile-error-with-fix` cause is reserved for Kriv runs.",
    );
  }
  lines.push("");
  return lines.join("\n");
}
