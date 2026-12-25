import { cpSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import type { CheckResult, Task } from "./types.ts";
import { benchRoot } from "./tasks.ts";
import { prepareWorkspace, taskSourceRoot } from "./workspace.ts";
import { executeCheck, precompileTypeScriptWorkspaces } from "./checker.ts";

export interface ValidationResult {
  id: string;
  ok: boolean;
  reasons: string[];
  tests: number;
  starterCause: string | null;
  referenceDurationMs: number;
  starterDurationMs: number;
}

const MAX_VALIDATION_WORKERS = Math.min(4, os.availableParallelism());

async function runConcurrent<T>(items: T[], run: (item: T) => Promise<void>): Promise<void> {
  if (items.length === 0) return;
  let next = 0;
  const workerCount = Math.min(MAX_VALIDATION_WORKERS, items.length);
  const worker = async (): Promise<void> => {
    for (;;) {
      const index = next;
      next += 1;
      if (index >= items.length) return;
      await run(items[index]);
    }
  };
  await Promise.all(Array.from({ length: workerCount }, () => worker()));
}

interface ValidationState {
  task: Task;
  reasons: string[];
  starterWs: string | null;
  refWs: string | null;
  starter: CheckResult | null;
  first: CheckResult | null;
  second: CheckResult | null;
}

function prepareValidationState(task: Task, starterWs: string, refWs: string): ValidationState {
  const krivV1 = task.language === "kriv" && task.krivV1 === true;
  const state: ValidationState = {
    task,
    reasons: [],
    starterWs: null,
    refWs: null,
    starter: null,
    first: null,
    second: null,
  };
  const base = taskSourceRoot(task);
  const specPath = task.language === "kriv" ? path.join(base, "spec.md") : path.join(task.dir, "spec.md");
  if (!existsSync(specPath) || !task.spec.trim()) state.reasons.push("spec.md is empty or missing");
  const starterDir = path.join(base, "starter");
  const testsDir = path.join(base, "tests");
  const solutionSrc = path.join(base, "solution", "src");
  if (!existsSync(starterDir)) state.reasons.push("starter/ is missing");
  if (!existsSync(testsDir)) state.reasons.push("tests/ is missing");
  if (!existsSync(solutionSrc)) state.reasons.push("solution/src/ is missing");

  if (existsSync(starterDir)) {
    prepareWorkspace(task, starterWs, 4, { krivV1 });
    state.starterWs = starterWs;
  }
  if (existsSync(solutionSrc)) {
    prepareWorkspace(task, refWs, 4, { krivV1 });
    rmSync(path.join(refWs, "src"), { recursive: true, force: true });
    cpSync(solutionSrc, path.join(refWs, "src"), { recursive: true, force: true });
    state.refWs = refWs;
  }
  return state;
}

function validationResult(state: ValidationState): ValidationResult {
  const { task, reasons, starter, first, second } = state;
  let tests = 0;
  let starterCause: string | null = null;
  let referenceDurationMs = 0;
  let starterDurationMs = 0;

  if (starter) {
    starterDurationMs = starter.totalDurationMs;
    starterCause = starter.cause;
    if (!starter.compile.ok) {
      const error = starter.compile.errors[0];
      reasons.push(
        `starter does not compile: ${error ? `${error.code} ${error.message}` : "unknown compile error"}`,
      );
    }
    if (starter.pass) {
      reasons.push("starter already passes all tests");
    }
  }

  if (first) {
    referenceDurationMs = first.totalDurationMs;
    tests = first.tests.total;
    if (!first.pass) {
      const why = first.compile.ok
        ? first.tests.failures[0]?.errorClass ?? "unknown test failure"
        : first.compile.errors[0]?.code ?? "compile error";
      reasons.push(`reference solution fails: ${why}`);
    } else if (!second || !second.pass) {
      reasons.push("reference solution is not deterministic: second run fails");
    }
    if (tests === 0) reasons.push("no tests ran on the reference solution");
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

export async function validateTask(task: Task): Promise<ValidationResult> {
  const tmpRoot = mkdtempSync(path.join(os.tmpdir(), `kriv-validate-${task.config.id}-`));
  try {
    const state = prepareValidationState(
      task,
      path.join(tmpRoot, "starter"),
      path.join(tmpRoot, "reference"),
    );
    const krivV1 = task.language === "kriv" && task.krivV1 === true;
    if (state.starterWs) {
      state.starter = (
        await executeCheck(task, state.starterWs, { benchRoot: benchRoot(), checkNumber: 1, krivV1 })
      ).result;
    }
    if (state.refWs) {
      state.first = (
        await executeCheck(task, state.refWs, { benchRoot: benchRoot(), checkNumber: 1, krivV1 })
      ).result;
      if (state.first.pass) {
        state.second = (
          await executeCheck(task, state.refWs, { benchRoot: benchRoot(), checkNumber: 1, krivV1 })
        ).result;
      }
    }
    return validationResult(state);
  } finally {
    rmSync(tmpRoot, { recursive: true, force: true });
  }
}

async function validateTypeScriptTasks(tasks: Task[]): Promise<ValidationResult[]> {
  const tmpRoot = mkdtempSync(path.join(os.tmpdir(), "kriv-validate-ts-"));
  try {
    const states = tasks.map((task) =>
      prepareValidationState(
        task,
        path.join(tmpRoot, "starter", task.config.id),
        path.join(tmpRoot, "reference", task.config.id),
      ),
    );

    const runCompiledChecks = async (
      candidates: ValidationState[],
      workspaceOf: (state: ValidationState) => string | null,
      assign: (state: ValidationState, result: CheckResult) => void,
    ): Promise<void> => {
      const targets = candidates.flatMap((state) => {
        const workspace = workspaceOf(state);
        return workspace ? [{ state, workspace }] : [];
      });
      if (targets.length === 0) return;
      const compiled = await precompileTypeScriptWorkspaces(
        targets.map((target) => target.workspace),
        benchRoot(),
      );
      await runConcurrent(targets, async ({ state, workspace }) => {
        const exec = await executeCheck(state.task, workspace, {
          benchRoot: benchRoot(),
          checkNumber: 1,
          compiled: compiled.get(workspace),
        });
        assign(state, exec.result);
      });
    };

    await runCompiledChecks(
      states,
      (state) => state.starterWs,
      (state, result) => {
        state.starter = result;
      },
    );

    const references = states.filter((state) => state.refWs !== null);
    await runCompiledChecks(
      references,
      (state) => state.refWs,
      (state, result) => {
        state.first = result;
      },
    );
    await runCompiledChecks(
      references.filter((state) => state.first?.pass === true),
      (state) => state.refWs,
      (state, result) => {
        state.second = result;
      },
    );

    return states.map(validationResult);
  } finally {
    rmSync(tmpRoot, { recursive: true, force: true });
  }
}

export async function validateTasks(tasks: Task[]): Promise<{ ok: boolean; results: ValidationResult[] }> {
  const results = new Array<ValidationResult>(tasks.length);
  const typescriptIndexes: number[] = [];
  const otherIndexes: number[] = [];
  tasks.forEach((task, index) => {
    if (task.language === "typescript") typescriptIndexes.push(index);
    else otherIndexes.push(index);
  });

  if (typescriptIndexes.length > 0) {
    const typescriptResults = await validateTypeScriptTasks(
      typescriptIndexes.map((index) => tasks[index]),
    );
    typescriptIndexes.forEach((index, resultIndex) => {
      results[index] = typescriptResults[resultIndex];
    });
  }
  await runConcurrent(otherIndexes, async (index) => {
    results[index] = await validateTask(tasks[index]);
  });

  for (const result of results) {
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
