import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import type { CheckLogEntry, Manifest, Task } from "./types.ts";
import { benchRoot, listFiles, loadTask, toPosix } from "./tasks.ts";
import { executeCheck, readCheckLog } from "./checker.ts";
import { analyzeRun } from "./rounds.ts";
import {
  computeMetrics,
  renderMarkdown,
  type BenchSummary,
  type ReportMeta,
  type TaskReport,
} from "./metrics.ts";
import { buildReportFiles } from "./report.ts";

export interface CollectOptions {
  title?: string;
  notes?: string[];
  write?: boolean;
}

export function readManifest(workDir: string): Manifest {
  const manifestPath = path.join(workDir, "manifest.json");
  if (!existsSync(manifestPath)) {
    throw new Error(`No manifest.json in ${workDir}`);
  }
  const manifest = JSON.parse(readFileSync(manifestPath, "utf8")) as Manifest;
  manifest.notes ??= [];
  return manifest;
}

export async function collectTaskReport(
  task: Task,
  workspace: string,
  preparedAt: string,
): Promise<TaskReport> {
  const logPath = path.join(workspace, ".bench", "checks.jsonl");
  const log = readCheckLog(logPath);
  const verifyAt = new Date().toISOString();
  const verifyExec = await executeCheck(task, workspace, {
    benchRoot: benchRoot(),
    checkNumber: log.length + 1,
  });
  const verifyEntry: CheckLogEntry = {
    ...verifyExec.result,
    checkNumber: log.length + 1,
    at: verifyAt,
    solutionHash: verifyExec.solutionHash,
    testsRestored: verifyExec.testsRestored,
    verify: true,
  };
  const entries: CheckLogEntry[] = [...log, verifyEntry];
  const analysis = analyzeRun(entries);
  if (log.length === 0 && !analysis.protocolNotes.includes("no-checks")) {
    analysis.protocolNotes.unshift("no-checks");
  }
  const srcDir = path.join(workspace, "src");
  const finalSolution = listFiles(srcDir).map((file) => ({
    path: toPosix(path.relative(workspace, file)),
    content: readFileSync(file, "utf8"),
  }));
  const lastLog = log.length > 0 ? log[log.length - 1] : null;
  const wallClockMs =
    lastLog && preparedAt
      ? Math.max(0, Date.parse(lastLog.at) - Date.parse(preparedAt))
      : null;
  const checkTimeMs = log.reduce((sum, entry) => sum + entry.totalDurationMs, 0);
  return {
    id: task.config.id,
    title: task.config.title,
    difficulty: task.config.difficulty,
    needs: task.config.needs,
    finalPass: analysis.finalPass,
    fixRounds: analysis.fixRounds,
    versions: analysis.versions,
    checks: log.length,
    firstDraft: analysis.firstDraft,
    finalCause: analysis.finalCause,
    finalErrorClasses: analysis.finalErrorClasses,
    rounds: analysis.rounds,
    protocolNotes: analysis.protocolNotes,
    timing: {
      preparedAt,
      lastCheckAt: lastLog ? lastLog.at : null,
      wallClockMs,
      checkTimeMs,
      verifyDurationMs: verifyEntry.totalDurationMs,
    },
    finalSolution,
    checkLog: entries,
  };
}

export async function collectRun(
  workDir: string,
  outPrefix: string,
  options: CollectOptions = {},
): Promise<BenchSummary> {
  const manifest = readManifest(workDir);
  const sortedTasks = [...manifest.tasks].sort((a, b) => a.id.localeCompare(b.id));
  const tasks: TaskReport[] = [];
  for (const manifestTask of sortedTasks) {
    if (!existsSync(manifestTask.workspace)) {
      throw new Error(
        `Workspace for task ${manifestTask.id} is missing: ${manifestTask.workspace}`,
      );
    }
    const task = loadTask(manifestTask.taskDir, manifest.language ?? "typescript");
    const report = await collectTaskReport(task, manifestTask.workspace, manifestTask.preparedAt);
    tasks.push(report);
    console.log(
      `[collect] ${report.id}: ${report.finalPass ? "PASS" : "FAIL"} rounds=${
        report.fixRounds
      } checks=${report.checks} final=${report.finalCause ?? "pass"}`,
    );
  }
  const metaLanguage = manifest.language ?? "typescript";
  const meta: ReportMeta = {
    title:
      options.title ??
      manifest.title ??
      `Kriv ${metaLanguage === "kriv" ? "baseline" : "M0 baseline"} report - ${manifest.suite}`,
    runId: manifest.runId,
    suite: manifest.suite,
    language: metaLanguage,
    agent: manifest.agent,
    model: manifest.model,
    reasoningEffort: manifest.reasoningEffort,
    concurrency: manifest.concurrency,
    noFix: manifest.noFix ?? false,
    maxFixRounds: manifest.maxFixRounds,
    createdAt: manifest.createdAt,
    collectedAt: new Date().toISOString(),
    notes: [...new Set([...(manifest.notes ?? []), ...(options.notes ?? [])])],
  };
  const summary: BenchSummary = {
    meta,
    metrics: computeMetrics(tasks),
    tasks,
  };
  if (options.write !== false) {
    mkdirSync(path.dirname(outPrefix), { recursive: true });
    const files = buildReportFiles(summary, outPrefix);
    writeFileSync(`${outPrefix}.full.json`, files.fullJson, "utf8");
    writeFileSync(`${outPrefix}.json`, files.summaryJson, "utf8");
    writeFileSync(`${outPrefix}.md`, renderMarkdown(summary), "utf8");
    console.log(
      `[collect] wrote ${outPrefix}.json (summary), ${outPrefix}.full.json (full), and ${outPrefix}.md; run publish-full for the full file`,
    );
  }
  return summary;
}
