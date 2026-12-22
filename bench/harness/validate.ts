import { cpSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import type { Task } from "./types.ts";
import { benchRoot } from "./tasks.ts";
import { prepareWorkspace, taskSourceRoot } from "./workspace.ts";
import { executeCheck } from "./checker.ts";

export interface ValidationResult {
  id: string;
  ok: boolean;
  reasons: string[];
  tests: number;
  starterCause: string | null;
  referenceDurationMs: number;
  starterDurationMs: number;
}

export async function validateTask(task: Task): Promise<ValidationResult> {
  const reasons: string[] = [];
  const tmpRoot = mkdtempSync(path.join(os.tmpdir(), `kriv-validate-${task.config.id}-`));
  let tests = 0;
  let starterCause: string | null = null;
  let referenceDurationMs = 0;
  let starterDurationMs = 0;
  try {
    const base = taskSourceRoot(task);
    const specPath = task.language === "kriv" ? path.join(base, "spec.md") : path.join(task.dir, "spec.md");
    if (!existsSync(specPath) || !task.spec.trim()) reasons.push("spec.md is empty or missing");
    const starterDir = path.join(base, "starter");
    if (!existsSync(starterDir)) reasons.push("starter/ is missing");
    const testsDir = path.join(base, "tests");
    if (!existsSync(testsDir)) reasons.push("tests/ is missing");
    const solutionSrc = path.join(base, "solution", "src");
    if (!existsSync(solutionSrc)) reasons.push("solution/src/ is missing");

    if (existsSync(starterDir)) {
      const starterWs = path.join(tmpRoot, "starter");
      prepareWorkspace(task, starterWs, 4);
      const starterExec = await executeCheck(task, starterWs, { benchRoot: benchRoot(), checkNumber: 1 });
      starterDurationMs = starterExec.result.totalDurationMs;
      starterCause = starterExec.result.cause;
      if (!starterExec.result.compile.ok) {
        const first = starterExec.result.compile.errors[0];
        reasons.push(
          `starter does not compile: ${first ? `${first.code} ${first.message}` : "unknown compile error"}`,
        );
      }
      if (starterExec.result.pass) {
        reasons.push("starter already passes all tests");
      }
    }

    if (existsSync(solutionSrc)) {
      const refWs = path.join(tmpRoot, "reference");
      prepareWorkspace(task, refWs, 4);
      rmSync(path.join(refWs, "src"), { recursive: true, force: true });
      cpSync(solutionSrc, path.join(refWs, "src"), { recursive: true, force: true });
      const first = await executeCheck(task, refWs, { benchRoot: benchRoot(), checkNumber: 1 });
      referenceDurationMs = first.result.totalDurationMs;
      tests = first.result.tests.total;
      if (!first.result.pass) {
        const why = first.result.compile.ok
          ? first.result.tests.failures[0]?.errorClass ?? "unknown test failure"
          : first.result.compile.errors[0]?.code ?? "compile error";
        reasons.push(`reference solution fails: ${why}`);
      } else {
        const second = await executeCheck(task, refWs, { benchRoot: benchRoot(), checkNumber: 1 });
        if (!second.result.pass) {
          reasons.push("reference solution is not deterministic: second run fails");
        }
      }
      if (tests === 0) reasons.push("no tests ran on the reference solution");
    }
  } finally {
    rmSync(tmpRoot, { recursive: true, force: true });
  }
  return {
    id: task.config.id,
    ok: reasons.length === 0,
    reasons,
    tests,
    starterCause,
    referenceDurationMs,
    starterDurationMs,
  };
}

export async function validateTasks(tasks: Task[]): Promise<{ ok: boolean; results: ValidationResult[] }> {
  const results: ValidationResult[] = [];
  for (const task of tasks) {
    const result = await validateTask(task);
    results.push(result);
    if (result.ok) {
      console.log(
        `[validate] PASS ${result.id} tests=${result.tests} ref=${result.referenceDurationMs}ms starter-fail=${result.starterCause}`,
      );
    } else {
      console.log(`[validate] FAIL ${result.id}: ${result.reasons.join("; ")}`);
    }
  }
  const ok = results.every((r) => r.ok);
  console.log(`[validate] ${results.filter((r) => r.ok).length}/${results.length} tasks valid`);
  return { ok, results };
}
