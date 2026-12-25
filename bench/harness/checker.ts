import { spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, appendFileSync } from "node:fs";
import path from "node:path";
import type {
  CheckLogEntry,
  CheckResult,
  CompileError,
  CompileResult,
  Language,
  Task,
  TestFailure,
  TestsResult,
} from "./types.ts";
import { benchRoot, listFiles, toPosix } from "./tasks.ts";
import {
  classifyFailureCause,
  failuresFromKrivReport,
  failureFromEvent,
  parseKrivCompileErrors,
  parseKrivTestReport,
  parseTscOutput,
  stripKrivFixes,
  syntheticRuntimeFailure,
  type ReporterReport,
} from "./classify.ts";
import { resolveKrivV1Mode, restoreTests, solutionHash } from "./workspace.ts";

interface ProcessResult {
  code: number | null;
  stdout: string;
  stderr: string;
  timedOut: boolean;
  durationMs: number;
}

function runProcess(
  command: string,
  args: string[],
  options: { cwd: string; env?: NodeJS.ProcessEnv; timeoutMs: number },
): Promise<ProcessResult> {
  return new Promise((resolve) => {
    const started = Date.now();
    const child = spawn(command, args, {
      cwd: options.cwd,
      env: options.env ?? process.env,
      detached: true,
      stdio: ["ignore", "pipe", "pipe"],
    });
    let stdout = "";
    let stderr = "";
    let timedOut = false;
    const maxCapture = 256 * 1024;
    child.stdout.on("data", (chunk: Buffer) => {
      if (stdout.length < maxCapture) stdout += chunk.toString("utf8");
    });
    child.stderr.on("data", (chunk: Buffer) => {
      if (stderr.length < maxCapture) stderr += chunk.toString("utf8");
    });
    const timer = setTimeout(() => {
      timedOut = true;
      try {
        if (child.pid) process.kill(-child.pid, "SIGKILL");
      } catch {
        try {
          child.kill("SIGKILL");
        } catch {
          // ignore
        }
      }
    }, options.timeoutMs);
    child.on("error", (err) => {
      clearTimeout(timer);
      resolve({
        code: null,
        stdout,
        stderr: stderr + `\nspawn error: ${String(err)}`,
        timedOut,
        durationMs: Date.now() - started,
      });
    });
    child.on("close", (code) => {
      clearTimeout(timer);
      resolve({ code, stdout, stderr, timedOut, durationMs: Date.now() - started });
    });
  });
}

function trimText(text: string, max = 2000): string {
  const t = text.trim();
  return t.length > max ? t.slice(0, max) + "\n..." : t;
}

function uniqueInOrder(values: string[]): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const v of values) {
    if (!seen.has(v)) {
      seen.add(v);
      out.push(v);
    }
  }
  return out;
}

function shortStack(stack: string | undefined, workspaceDir: string): string | null {
  if (!stack) return null;
  const lines = stack.split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
  const cleaned = lines.map((l) =>
    l
      .replaceAll(`file://${workspaceDir}/`, "")
      .replaceAll(`file://${workspaceDir}`, "")
      .replaceAll(`${workspaceDir}/`, ""),
  );
  const userFrames = cleaned.filter((l) => /(?:^|[\s(])(?:tests|src)\//.test(l));
  const picked = userFrames.length > 0 ? userFrames.slice(0, 3) : cleaned.slice(0, 3);
  return picked.length > 0 ? picked.join("\n") : null;
}

function formatValue(value: unknown): string {
  if (typeof value === "string") {
    const s = JSON.stringify(value);
    return s.length > 300 ? s.slice(0, 300) + "..." : s;
  }
  try {
    const s = JSON.stringify(value);
    if (s === undefined) return String(value);
    return s.length > 300 ? s.slice(0, 300) + "..." : s;
  } catch {
    return String(value);
  }
}

function formatFailure(index: number, failure: TestFailure, workspaceDir: string): string {
  const lines: string[] = [];
  lines.push(`  ${index}. ${failure.name}`);
  lines.push(`     class: ${failure.errorClass}`);
  const message = failure.message.replace(/\s*\n\s*/g, " | ").trim();
  lines.push(`     error: ${message.length > 600 ? message.slice(0, 600) + "..." : message}`);
  if (failure.expected !== undefined) lines.push(`     expected: ${formatValue(failure.expected)}`);
  if (failure.actual !== undefined) lines.push(`     actual: ${formatValue(failure.actual)}`);
  if (failure.operator) lines.push(`     operator: ${failure.operator}`);
  if (failure.path) lines.push(`     path: ${failure.path}`);
  const at = shortStack(failure.stack, workspaceDir);
  if (at) {
    lines.push(`     at: ${at.split("\n")[0]}`);
    if (at.includes("\n")) {
      for (const extra of at.split("\n").slice(1)) lines.push(`         ${extra}`);
    }
  }
  return lines.join("\n");
}

function formatCompileFeedback(
  checkNumber: number,
  cause: string,
  errors: CompileError[],
  raw: string,
  language: Language = "typescript",
): string {
  const lines: string[] = [];
  const withFix = cause === "compile-error-with-fix";
  lines.push(
    `CHECK ${checkNumber}: FAIL - compile error ${withFix ? "with fix" : "without fix"} (${errors.length} error${errors.length === 1 ? "" : "s"})`,
  );
  const shown = errors.slice(0, 40);
  for (let i = 0; i < shown.length; i += 1) {
    const e = shown[i];
    const where = e.line > 0 ? `${e.file}:${e.line}:${e.column}` : e.file;
    const msg = e.message.replace(/\n/g, " ");
    lines.push(`  ${i + 1}. ${where} [${e.code}] ${msg}`);
    if (language === "kriv") {
      lines.push(`     state: ${e.fixState}`);
      if (e.fix) lines.push(`     fix: ${e.fix}`);
    }
  }
  if (errors.length > shown.length) {
    lines.push(`  ... and ${errors.length - shown.length} more errors`);
  }
  if (errors.length === 0) {
    lines.push(trimText(raw, 2000));
  }
  lines.push("Fix the compile errors and run ./check.sh again.");
  return lines.join("\n");
}

function formatTestFeedback(checkNumber: number, cause: string, tests: TestsResult, workspaceDir: string): string {
  const lines: string[] = [];
  const label = cause === "runtime-error" ? "runtime error" : "test failure";
  lines.push(
    `CHECK ${checkNumber}: FAIL - ${label} (${tests.failed} of ${tests.total} tests failed)`,
  );
  if (tests.timedOut) {
    lines.push("  The test run timed out. Check for infinite loops.");
  }
  if (tests.failures.length > 0) {
    lines.push("Failed tests:");
    tests.failures.forEach((failure, index) => {
      lines.push(formatFailure(index + 1, failure, workspaceDir));
    });
  } else if (tests.rawSummary) {
    lines.push(trimText(tests.rawSummary, 1500));
  }
  lines.push("Fix the failures and run ./check.sh again.");
  return lines.join("\n");
}

export interface ExecutedCheck {
  result: CheckResult;
  solutionHash: string;
  testsRestored: boolean;
}

function resolveKrivBinary(root: string, krivV1 = false): { path: string | null; hint: string } {
  const envVar = krivV1 ? "KRIV_V1_BIN" : "KRIV_BIN";
  const binary = krivV1 ? "kriv-v1" : "kriv";
  const envBin = process.env[envVar]?.trim();
  if (envBin) {
    return { path: existsSync(envBin) ? envBin : null, hint: `${envVar}=${envBin}` };
  }
  const repo = path.resolve(root, "..");
  const candidates = [
    path.join(repo, "kriv", "target", "release", binary),
    path.join(repo, "kriv", "target", "debug", binary),
  ];
  const found = candidates.find((p) => existsSync(p));
  return { path: found ?? null, hint: candidates.join(" or ") };
}

async function executeKrivCheck(
  task: Task,
  workspaceDir: string,
  checkNumber: number,
  startedAt: number,
  testsRestored: boolean,
  root: string,
  noFix: boolean,
  krivV1: boolean,
): Promise<ExecutedCheck> {
  const srcRel = listFiles(path.join(workspaceDir, "src"))
    .filter((f) => f.endsWith(".kriv"))
    .map((f) => toPosix(path.relative(workspaceDir, f)));
  const testRel = listFiles(path.join(workspaceDir, "tests"))
    .filter((f) => f.endsWith(".kriv"))
    .map((f) => toPosix(path.relative(workspaceDir, f)));
  const entryRel = testRel.includes("tests/solution.test.kriv")
    ? "tests/solution.test.kriv"
    : testRel[0] ?? null;
  const binary = resolveKrivBinary(root, krivV1);
  const binaryLabel = krivV1 ? "kriv-v1" : "kriv";
  const binaryEnv = krivV1 ? "KRIV_V1_BIN" : "KRIV_BIN";

  let compile: CompileResult;
  if (srcRel.length === 0) {
    const message = "No Kriv source files found under src/.";
    compile = {
      ok: false,
      errors: [{ code: "NO-SOURCE", file: "src", line: 0, column: 0, message, fixState: "no-fix" }],
      rawOutput: message,
      durationMs: 0,
    };
  } else if (!entryRel) {
    const message = "No Kriv test files found under tests/.";
    compile = {
      ok: false,
      errors: [{ code: "NO-TESTS", file: "tests", line: 0, column: 0, message, fixState: "no-fix" }],
      rawOutput: message,
      durationMs: 0,
    };
  } else if (!binary.path) {
    const message = `${krivV1 ? "Kriv v1 compiler" : "Kriv compiler"} binary not found (${binary.hint}). Build it with "cargo build --release" in kriv/, or set ${binaryEnv}.`;
    compile = {
      ok: false,
      errors: [{ code: "KRIV-BIN", file: "<compiler>", line: 0, column: 0, message, fixState: "no-fix" }],
      rawOutput: message,
      durationMs: 0,
    };
  } else {
    const proc = await runProcess(binary.path, ["check", "--json", entryRel], {
      cwd: workspaceDir,
      timeoutMs: 30000,
    });
    const raw = `${proc.stdout}\n${proc.stderr}`.trim();
    let errors = parseKrivCompileErrors(proc.stdout);
    if (proc.timedOut) {
      errors = [
        {
          code: "KRIV-TIMEOUT",
          file: "<compiler>",
          line: 0,
          column: 0,
          message: "Type check did not finish within 30 seconds.",
          fixState: "no-fix",
        },
      ];
    } else if (proc.code !== 0 && errors.length === 0) {
      errors = [
        {
          code: "KRIV-ERROR",
          file: "<compiler>",
          line: 0,
          column: 0,
          message: trimText(raw, 800) || `${binaryLabel} check exited with code ${proc.code}`,
          fixState: "no-fix",
        },
      ];
    }
    if (noFix) errors = stripKrivFixes(errors);
    compile = {
      ok: proc.code === 0 && !proc.timedOut && errors.length === 0,
      errors,
      rawOutput: noFix && errors.length > 0 ? JSON.stringify(errors) : raw,
      durationMs: proc.durationMs,
    };
  }

  const tests: TestsResult = {
    ran: false,
    total: 0,
    passed: 0,
    failed: 0,
    failures: [],
    rawSummary: "",
    durationMs: 0,
    timedOut: false,
  };

  let cause: CheckResult["cause"] = null;
  let primaryErrorClass: string | null = null;
  let errorClasses: string[] = [];
  let feedback: string;

  if (!compile.ok) {
    cause = compile.errors.some((e) => e.fixState === "fix")
      ? "compile-error-with-fix"
      : "compile-error-no-fix";
    errorClasses = uniqueInOrder(compile.errors.map((e) => e.code));
    primaryErrorClass = compile.errors[0]?.code ?? null;
    feedback = formatCompileFeedback(checkNumber, cause, compile.errors, compile.rawOutput, "kriv");
  } else {
    const timeoutMs = task.config.timeoutMs ?? 30000;
    const proc = await runProcess(binary.path!, ["test", "--json", entryRel!], {
      cwd: workspaceDir,
      timeoutMs,
    });
    tests.ran = true;
    tests.durationMs = proc.durationMs;
    tests.timedOut = proc.timedOut;
    const raw = `${proc.stdout}\n${proc.stderr}`.trim();
    tests.rawSummary = raw.length > 8000 ? raw.slice(0, 8000) + "\n..." : raw;
    const report = parseKrivTestReport(proc.stdout);
    let failures: TestFailure[] = [];
    if (report) {
      failures = failuresFromKrivReport(report);
      const entries = report.tests ?? [];
      tests.total = entries.length;
      tests.passed = entries.filter((t) => t.status === "pass").length;
      tests.failed = entries.filter((t) => t.status !== "pass").length;
    }
    if (proc.timedOut && failures.length === 0) {
      failures.push(syntheticRuntimeFailure("Timeout", `Tests did not finish within ${timeoutMs} ms.`));
    }
    if (!proc.timedOut && proc.code !== 0 && failures.length === 0) {
      failures.push(
        syntheticRuntimeFailure(
          "TestRunner",
          `${binaryLabel} test exited with code ${proc.code}.\n${trimText(raw, 800)}`,
        ),
      );
    }
    if (report && report.ok === false && failures.length === 0 && tests.total > 0) {
      failures.push(
        syntheticRuntimeFailure(
          "TestRunner",
          `${binaryLabel} test reported a failure without a failing test.`,
          "tests",
        ),
      );
    }
    if (failures.length === 0 && report && proc.code === 0 && report.ok !== false && tests.total === 0) {
      failures.push(syntheticRuntimeFailure("NoTests", "No tests ran."));
    }
    if (failures.length > tests.failed) tests.failed = failures.length;
    if (tests.total < tests.failed) tests.total = tests.failed;
    tests.failures = failures;
    const passed =
      proc.code === 0 && !proc.timedOut && failures.length === 0 && tests.total > 0 && report?.ok !== false;
    if (passed) {
      cause = null;
      primaryErrorClass = null;
      errorClasses = [];
      feedback = `CHECK ${checkNumber}: PASS - all ${tests.total} tests passed.`;
    } else {
      cause = classifyFailureCause(failures);
      errorClasses = uniqueInOrder(failures.map((f) => f.errorClass));
      primaryErrorClass = failures[0]?.errorClass ?? null;
      feedback = formatTestFeedback(checkNumber, cause, tests, workspaceDir);
    }
  }

  const pass =
    compile.ok && cause === null && tests.ran && !tests.timedOut && tests.failures.length === 0 && tests.total > 0;
  const result: CheckResult = {
    pass,
    cause,
    primaryErrorClass,
    errorClasses,
    compile,
    tests,
    feedback,
    totalDurationMs: Date.now() - startedAt,
  };
  return { result, solutionHash: solutionHash(workspaceDir), testsRestored };
}

function workspaceNoFix(workspaceDir: string): boolean {
  const metaPath = path.join(workspaceDir, ".bench", "meta.json");
  if (!existsSync(metaPath)) return false;
  try {
    const meta = JSON.parse(readFileSync(metaPath, "utf8")) as { noFix?: unknown };
    return meta.noFix === true;
  } catch {
    return false;
  }
}

const TSC_FLAGS = [
  "--noEmit",
  "--pretty",
  "false",
  "--strict",
  "--target",
  "ES2022",
  "--module",
  "NodeNext",
  "--moduleResolution",
  "NodeNext",
  "--allowImportingTsExtensions",
  "--erasableSyntaxOnly",
  "--verbatimModuleSyntax",
  "--skipLibCheck",
  "--types",
  "node",
];

function typeScriptFiles(workspaceDir: string): { srcRel: string[]; testRel: string[] } {
  const srcRel = listFiles(path.join(workspaceDir, "src"))
    .filter((f) => f.endsWith(".ts"))
    .map((f) => toPosix(path.relative(workspaceDir, f)));
  const testRel = listFiles(path.join(workspaceDir, "tests"))
    .filter((f) => f.endsWith(".ts"))
    .map((f) => toPosix(path.relative(workspaceDir, f)));
  return { srcRel, testRel };
}

function tscArgs(root: string, files: string[]): string[] {
  return [
    path.join(root, "node_modules", "typescript", "bin", "tsc"),
    ...TSC_FLAGS,
    ...files,
  ];
}

function compileTypeScriptResult(proc: ProcessResult): CompileResult {
  const raw = `${proc.stdout}\n${proc.stderr}`.trim();
  let errors = parseTscOutput(raw);
  if (proc.timedOut) {
    errors = [
      {
        code: "TSC-TIMEOUT",
        file: "<compiler>",
        line: 0,
        column: 0,
        message: "Type check did not finish within 25 seconds.",
        fixState: "no-fix",
      },
    ];
  } else if (proc.code !== 0 && errors.length === 0) {
    errors = [
      {
        code: "TSC-ERROR",
        file: "<compiler>",
        line: 0,
        column: 0,
        message: trimText(raw, 500) || `tsc exited with code ${proc.code}`,
        fixState: "no-fix",
      },
    ];
  }
  return {
    ok: proc.code === 0 && !proc.timedOut && errors.length === 0,
    errors,
    rawOutput: raw,
    durationMs: proc.durationMs,
  };
}

async function compileTypeScriptWorkspace(
  root: string,
  workspaceDir: string,
  srcRel: string[],
  testRel: string[],
): Promise<CompileResult> {
  const proc = await runProcess(process.execPath, tscArgs(root, [...srcRel, ...testRel]), {
    cwd: workspaceDir,
    timeoutMs: 25000,
  });
  return compileTypeScriptResult(proc);
}

// Type-check several prepared workspaces with one tsc process. If the batch
// reports any problem, rerun the normal isolated check for every workspace so
// each task still gets the exact same diagnostics and timeout.
export async function precompileTypeScriptWorkspaces(
  workspaceDirs: string[],
  root: string,
): Promise<Map<string, CompileResult>> {
  const results = new Map<string, CompileResult>();
  const entries = workspaceDirs
    .map((workspaceDir) => ({ workspaceDir, ...typeScriptFiles(workspaceDir) }))
    .filter((entry) => entry.srcRel.length > 0);
  if (entries.length === 0) return results;
  if (entries.length === 1) {
    const entry = entries[0];
    results.set(
      entry.workspaceDir,
      await compileTypeScriptWorkspace(root, entry.workspaceDir, entry.srcRel, entry.testRel),
    );
    return results;
  }

  const rootNames = entries.flatMap((entry) =>
    [...entry.srcRel, ...entry.testRel].map((rel) => path.join(entry.workspaceDir, rel)),
  );
  const proc = await runProcess(process.execPath, tscArgs(root, rootNames), {
    cwd: root,
    timeoutMs: 60000,
  });
  const raw = `${proc.stdout}\n${proc.stderr}`.trim();
  if (proc.code === 0 && !proc.timedOut && raw.length === 0) {
    for (const entry of entries) {
      results.set(entry.workspaceDir, {
        ok: true,
        errors: [],
        rawOutput: "",
        durationMs: proc.durationMs,
      });
    }
    return results;
  }

  for (const entry of entries) {
    results.set(
      entry.workspaceDir,
      await compileTypeScriptWorkspace(root, entry.workspaceDir, entry.srcRel, entry.testRel),
    );
  }
  return results;
}

export interface ExecuteCheckOptions {
  benchRoot?: string;
  checkNumber?: number;
  noFix?: boolean;
  // Explicit Kriv v1 mode; when omitted, the task and workspace meta are the fallback.
  krivV1?: boolean;
  // Precomputed TypeScript compile result for this workspace; used by validation.
  compiled?: CompileResult;
}

export async function executeCheck(
  task: Task,
  workspaceDir: string,
  options: ExecuteCheckOptions = {},
): Promise<ExecutedCheck> {
  const root = options.benchRoot ?? benchRoot();
  const checkNumber = options.checkNumber ?? 0;
  const startedAt = Date.now();
  mkdirSync(path.join(workspaceDir, ".bench"), { recursive: true });
  const testsRestored = restoreTests(task, workspaceDir);
  if (task.language === "kriv") {
    const noFix = options.noFix ?? workspaceNoFix(workspaceDir);
    const krivV1 = resolveKrivV1Mode(task, workspaceDir, options.krivV1);
    return executeKrivCheck(
      task,
      workspaceDir,
      checkNumber,
      startedAt,
      testsRestored,
      root,
      noFix,
      krivV1,
    );
  }

  const { srcRel, testRel } = typeScriptFiles(workspaceDir);

  let compile: CompileResult;
  if (srcRel.length === 0) {
    compile = {
      ok: false,
      errors: [
        {
          code: "NO-SOURCE",
          file: "src",
          line: 0,
          column: 0,
          message: "No TypeScript source files found under src/.",
          fixState: "no-fix",
        },
      ],
      rawOutput: "No TypeScript source files found under src/.",
      durationMs: 0,
    };
  } else if (options.compiled) {
    compile = options.compiled;
  } else {
    compile = await compileTypeScriptWorkspace(root, workspaceDir, srcRel, testRel);
  }

  const tests: TestsResult = {
    ran: false,
    total: 0,
    passed: 0,
    failed: 0,
    failures: [],
    rawSummary: "",
    durationMs: 0,
    timedOut: false,
  };

  let cause: CheckResult["cause"] = null;
  let primaryErrorClass: string | null = null;
  let errorClasses: string[] = [];
  let feedback: string;

  if (!compile.ok) {
    cause = compile.errors.some((e) => e.fixState === "fix")
      ? "compile-error-with-fix"
      : "compile-error-no-fix";
    errorClasses = uniqueInOrder(compile.errors.map((e) => e.code));
    primaryErrorClass = compile.errors[0]?.code ?? null;
    feedback = formatCompileFeedback(checkNumber, cause, compile.errors, compile.rawOutput);
  } else {
    const reportPath = path.join(workspaceDir, ".bench", "test-report.json");
    rmSync(reportPath, { force: true });
    const reporterPath = path.join(root, "harness", "reporter.mjs");
    const timeoutMs = task.config.timeoutMs ?? 30000;
    const proc = await runProcess(
      process.execPath,
      [
        "--test",
        "--test-concurrency=1",
        `--test-reporter=${reporterPath}`,
        ...testRel,
      ],
      {
        cwd: workspaceDir,
        env: {
          ...process.env,
          KRIV_TEST_REPORT: reportPath,
          NO_COLOR: "1",
          FORCE_COLOR: "0",
        },
        timeoutMs,
      },
    );
    tests.ran = true;
    tests.durationMs = proc.durationMs;
    tests.timedOut = proc.timedOut;
    tests.rawSummary = `${proc.stdout}\n${proc.stderr}`.trim();
    let report: ReporterReport | null = null;
    if (existsSync(reportPath)) {
      try {
        report = JSON.parse(readFileSync(reportPath, "utf8")) as ReporterReport;
      } catch {
        report = null;
      }
    }
    const failures: TestFailure[] = [];
    if (report) {
      for (const event of report.events) {
        if (event.type !== "test:fail") continue;
        if (event.isSuite && !event.error) continue;
        failures.push(failureFromEvent(event));
      }
      tests.total = report.summary.tests;
      tests.passed = report.summary.passed;
      tests.failed = report.summary.failed;
    }
    if (proc.timedOut && failures.length === 0) {
      failures.push(
        syntheticRuntimeFailure("Timeout", `Tests did not finish within ${timeoutMs} ms.`),
      );
    }
    if (!proc.timedOut && proc.code !== 0 && failures.length === 0) {
      failures.push(
        syntheticRuntimeFailure(
          "TestRunner",
          `Test runner exited with code ${proc.code}.\n${trimText(
            `${proc.stdout}\n${proc.stderr}`,
            800,
          )}`,
        ),
      );
    }
    if (failures.length === 0 && report && proc.code === 0 && tests.total === 0) {
      failures.push(syntheticRuntimeFailure("NoTests", "No tests ran."));
    }
    if (failures.length > tests.failed) tests.failed = failures.length;
    if (tests.total < tests.failed) tests.total = tests.failed;
    tests.failures = failures;
    const passed =
      proc.code === 0 && !proc.timedOut && failures.length === 0 && tests.total > 0;
    if (passed) {
      cause = null;
      primaryErrorClass = null;
      errorClasses = [];
      feedback = `CHECK ${checkNumber}: PASS - all ${tests.total} tests passed.`;
    } else {
      cause = classifyFailureCause(failures);
      errorClasses = uniqueInOrder(failures.map((f) => f.errorClass));
      primaryErrorClass = failures[0]?.errorClass ?? null;
      feedback = formatTestFeedback(checkNumber, cause, tests, workspaceDir);
    }
  }

  const pass =
    compile.ok && cause === null && tests.ran && !tests.timedOut && tests.failures.length === 0 && tests.total > 0;
  const result: CheckResult = {
    pass,
    cause,
    primaryErrorClass,
    errorClasses,
    compile,
    tests,
    feedback,
    totalDurationMs: Date.now() - startedAt,
  };
  return { result, solutionHash: solutionHash(workspaceDir), testsRestored };
}

export function readCheckLog(logPath: string): CheckLogEntry[] {
  if (!existsSync(logPath)) return [];
  const entries: CheckLogEntry[] = [];
  for (const line of readFileSync(logPath, "utf8").split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    try {
      entries.push(JSON.parse(trimmed) as CheckLogEntry);
    } catch {
      // Ignore a corrupted trailing line; a valid log is written line by line.
    }
  }
  return entries;
}

export interface LoggedCheckOutcome {
  refused: "already-passed" | "limit-reached" | null;
  entry: CheckLogEntry | null;
  message: string;
}

export async function performLoggedCheck(
  task: Task,
  workspaceDir: string,
  logPath: string,
  maxFixRounds: number,
  options: { benchRootDir?: string; noFix?: boolean; krivV1?: boolean } = {},
): Promise<LoggedCheckOutcome> {
  const existing = readCheckLog(logPath);
  if (existing.some((e) => e.pass)) {
    const last = existing[existing.length - 1];
    return {
      refused: "already-passed",
      entry: null,
      message: `This run already passed its check (CHECK ${last.checkNumber}). Stop and report the result.`,
    };
  }
  const maxChecks = maxFixRounds + 1;
  if (existing.length >= maxChecks) {
    return {
      refused: "limit-reached",
      entry: null,
      message: `Check limit reached (${maxChecks} checks). Stop and report the failure.`,
    };
  }
  const checkNumber = existing.length + 1;
  const executed = await executeCheck(task, workspaceDir, {
    benchRoot: options.benchRootDir,
    checkNumber,
    noFix: options.noFix,
    krivV1: options.krivV1,
  });
  const entry: CheckLogEntry = {
    ...executed.result,
    checkNumber,
    at: new Date().toISOString(),
    solutionHash: executed.solutionHash,
    testsRestored: executed.testsRestored,
  };
  mkdirSync(path.dirname(logPath), { recursive: true });
  appendFileSync(logPath, JSON.stringify(entry) + "\n", "utf8");
  return { refused: null, entry, message: entry.feedback };
}
