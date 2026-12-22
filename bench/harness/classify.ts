import type { CompileError, TestFailure } from "./types.ts";

export function parseTscOutput(output: string): CompileError[] {
  const errors: CompileError[] = [];
  const lines = output.split(/\r?\n/);
  let current: CompileError | null = null;
  for (const line of lines) {
    let m = /^(.+?)\((\d+),(\d+)\): error (TS\d+): (.*)$/.exec(line);
    if (m) {
      current = {
        code: m[4],
        file: m[1],
        line: Number(m[2]),
        column: Number(m[3]),
        message: m[5],
        fixState: "no-fix",
      };
      errors.push(current);
      continue;
    }
    m = /^error (TS\d+): (.*)$/.exec(line);
    if (m) {
      current = {
        code: m[1],
        file: "<global>",
        line: 0,
        column: 0,
        message: m[2],
        fixState: "no-fix",
      };
      errors.push(current);
      continue;
    }
    if (current && /^\s+\S/.test(line)) {
      current.message += "\n" + line.trim();
    } else if (line.trim() !== "") {
      current = null;
    }
  }
  return errors;
}

export interface ReporterError {
  name?: string | null;
  message?: string | null;
  code?: string | null;
  failureType?: string | null;
  operator?: string | null;
  actual?: unknown;
  expected?: unknown;
  stack?: string | null;
  cause?: ReporterError | null;
}

export interface ReporterEvent {
  type: string;
  name?: string;
  file?: string | null;
  line?: number | null;
  column?: number | null;
  durationMs?: number | null;
  isSuite?: boolean;
  error?: ReporterError | null;
}

export interface ReporterReport {
  events: ReporterEvent[];
  summary: { tests: number; passed: number; failed: number };
}

function findAssertion(err: ReporterError | null | undefined): ReporterError | null {
  let cur: ReporterError | null | undefined = err;
  let guard = 0;
  while (cur && guard < 6) {
    if (cur.code === "ERR_ASSERTION") return cur;
    cur = cur.cause;
    guard += 1;
  }
  return null;
}

function deepestError(err: ReporterError | null | undefined): ReporterError | null {
  let cur: ReporterError | null | undefined = err;
  let last: ReporterError | null = null;
  let guard = 0;
  while (cur && guard < 6) {
    last = cur;
    cur = cur.cause;
    guard += 1;
  }
  return last;
}

function sanitizeErrorName(name: string | null | undefined): string {
  if (!name) return "Error";
  const clean = name.replace(/[^A-Za-z0-9_.-]/g, "");
  return clean.length > 0 ? clean : "Error";
}

export function failureFromEvent(event: ReporterEvent): TestFailure {
  const name = event.name ?? "(unnamed)";
  const err = event.error ?? null;
  const assertion = findAssertion(err);
  if (assertion) {
    return {
      name,
      kind: "assertion",
      errorClass: "test:assertion",
      errorName: "AssertionError",
      message: assertion.message ?? err?.message ?? "assertion failed",
      expected: assertion.expected,
      actual: assertion.actual,
      operator: assertion.operator ?? undefined,
      stack: assertion.stack ?? err?.stack ?? undefined,
    };
  }
  const deep = deepestError(err);
  const errorName = sanitizeErrorName(deep?.name ?? err?.name);
  return {
    name,
    kind: "runtime",
    errorClass: `runtime:${errorName}`,
    errorName,
    message: deep?.message ?? err?.message ?? "test failed with no message",
    stack: deep?.stack ?? err?.stack ?? undefined,
  };
}

export function syntheticRuntimeFailure(
  errorName: string,
  message: string,
  testName = "(test runner)",
): TestFailure {
  const safe = sanitizeErrorName(errorName);
  return {
    name: testName,
    kind: "runtime",
    errorClass: `runtime:${safe}`,
    errorName: safe,
    message,
  };
}

export function classifyFailureCause(failures: TestFailure[]): "runtime-error" | "test-failure" {
  return failures.some((f) => f.kind === "runtime") ? "runtime-error" : "test-failure";
}
