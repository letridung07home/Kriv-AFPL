import { cpSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import type { Task } from "./types.ts";
import { benchRoot } from "./tasks.ts";
import { prepareWorkspace, taskSourceRoot } from "./workspace.ts";
import { executeCheck, precompileTypeScriptWorkspaces, type ExecutedCheck } from "./checker.ts";

export interface ValidationResult {
  id: string;
  ok: boolean;
  reasons: string[];
  tests: number;
  starterCause: string | null;
  referenceDurationMs: number;
  starterDurationMs: number;
}

const VALIDATION_WORKERS = Math.max(1, Math.min(4, os.availableParallelism()));

async function runConcurrent<T>(items: T[], run: (item: T) => Promise<void>): Promise<void> {
  if (items.length === 0) return;
  let next = 0;
  const workerCount = Math.max(1, Math.min(VALIDATION_WORKERS, items.length));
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

interface TypeScriptValidationState {
  task: Task;
  reasons: string[];
  starterWs: string | null;
  refWs: string | null;
  starterExec: ExecutedCheck | null;
  firstExec: ExecutedCheck | null;
  secondExec: ExecutedCheck | null;
}

async function validateTypeScriptTasks(tasks: Task[]): Promise<ValidationResult[]> {
  if (tasks.length === 0) return [];
  const tmpRoot = mkdtempSync(path.join(os.tmpdir(), "kriv-validate-ts-"));
  const states: TypeScriptValidationState[] = [];
  try {
    for (const task of tasks) {
      const state: TypeScriptValidationState = {
        task,
        reasons: [],
        starterWs: null,
        refWs: null,
        starterExec: null,
        firstExec: null,
        secondExec: null,
      };
      states.push(state);
      const base = taskSourceRoot(task);
      const specPath = path.join(task.dir, "spec.md");
      if (!existsSync(specPath) || !task.spec.trim()) state.reasons.push("spec.md is empty or missing");
      const starterDir = path.join(base, "starter");
      const testsDir = path.join(base, "tests");
      const solutionSrc = path.join(base, "solution", "src");
      if (!existsSync(starterDir)) state.reasons.push("starter/ is missing");
      if (!existsSync(testsDir)) state.reasons.push("tests/ is missing");
      if (!existsSync(solutionSrc)) state.reasons.push("solution/src/ is missing");

      if (existsSync(starterDir)) {
        const ws = path.join(tmpRoot, "starter", task.config.id);
        prepareWorkspace(task, ws, 4);
        state.starterWs = ws;
      }
      if (existsSync(solutionSrc)) {
        const ws = path.join(tmpRoot, "reference", task.config.id);
        prepareWorkspace(task, ws, 4);
        rmSync(path.join(ws, "src"), { recursive: true, force: true });
        cpSync(solutionSrc, path.join(ws, "src"), { recursive: true, force: true });
        state.refWs = ws;
      }
    }

    const runCompiledChecks = async (
      targets: Array<{ state: TypeScriptValidationState; workspace: string }>,
      store: (state: TypeScriptValidationState, exec: ExecutedCheck) => void,
    ): Promise<void> => {
      if (targets.length === 0) return;
      const compiled = await precompileTypeScriptWorkspaces(
        targets.map((target) => target.workspace),
        benchRoot(),
      );
      await runConcurrent(targets, async (target) => {
        const exec = await executeCheck(target.state.task, target.workspace, {
          benchRoot: benchRoot(),
          checkNumber: 1,
          compiled: compiled.get(target.workspace),
        });
        store(target.state, exec);
      });
    };

    await runCompiledChecks(
      states
        .filter((state) => state.starterWs !== null)
        .map((state) => ({ state, workspace: state.starterWs! })),
      (state, exec) => {
        state.starterExec = exec;
      },
    );

    const referenceStates = states.filter((state) => state.refWs !== null);
    await runCompiledChecks(
      referenceStates.map((state) => ({ state, workspace: state.refWs! })),
      (state, exec) => {
        state.firstExec = exec;
      },
    );

    await runCompiledChecks(
      referenceStates
        .filter((state) => state.firstExec?.result.pass === true)
        .map((state) => ({ state, workspace: state.refWs! })),
      (state, exec) => {
        state.secondExec = exec;
      },
    );

    return states.map((state) => {
      const { task, reasons } = state;
      let tests = 0;
      let starterCause: string | null = null;
      let referenceDurationMs = 0;
      let starterDurationMs = 0;

      if (state.starterExec) {
        starterDurationMs = state.starterExec.result.totalDurationMs;
        starterCause = state.starterExec.result.cause;
        if (!state.starterExec.result.compile.ok) {
          const first = state.starterExec.result.compile.errors[0];
          reasons.push(
            `starter does not compile: ${first ? `${first.code} ${first.message}` : "unknown compile error"}`,
          );
        }
        if (state.starterExec.result.pass) {
          reasons.push("starter already passes all tests");
        }
      }

      if (state.firstExec) {
        referenceDurationMs = state.firstExec.result.totalDurationMs;
        tests = state.firstExec.result.tests.total;
        if (!state.firstExec.result.pass) {
          const why = state.firstExec.result.compile.ok
            ? state.firstExec.result.tests.failures[0]?.errorClass ?? "unknown test failure"
            : state.firstExec.result.compile.errors[0]?.code ?? "compile error";
          reasons.push(`reference solution fails: ${why}`);
        } else if (state.secondExec && !state.secondExec.result.pass) {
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
    });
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
  for (const index of otherIndexes) {
    results[index] = await validateTask(tasks[index]);
  }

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
