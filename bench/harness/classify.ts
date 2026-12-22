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

interface KrivErrorJson {
  code?: unknown;
  file?: unknown;
  line?: unknown;
  column?: unknown;
  state?: unknown;
  message?: unknown;
  fix?: unknown;
}

interface KrivFixEditJson {
  file?: unknown;
  line?: unknown;
  column?: unknown;
  old?: unknown;
  new?: unknown;
}

export function formatKrivFixEdits(raw: unknown): string | undefined {
  if (!Array.isArray(raw) || raw.length === 0) return undefined;
  const parts: string[] = [];
  for (const item of raw) {
    if (!item || typeof item !== "object") continue;
    const e = item as KrivFixEditJson;
    const where = `${String(e.file ?? "")}:${Number(e.line ?? 0)}:${Number(e.column ?? 0)}`;
    const oldText = String(e.old ?? "");
    const newText = String(e.new ?? "");
    if (oldText.length === 0 && newText.length > 0) {
      parts.push(`insert ${JSON.stringify(newText)} at ${where}`);
    } else if (newText.length === 0 && oldText.length > 0) {
      parts.push(`delete ${JSON.stringify(oldText)} at ${where}`);
    } else {
      parts.push(`replace ${JSON.stringify(oldText)} with ${JSON.stringify(newText)} at ${where}`);
    }
  }
  return parts.length > 0 ? parts.join("; ") : undefined;
}

export function parseKrivCompileErrors(output: string): CompileError[] {
  const trimmed = output.trim();
  if (!trimmed) return [];
  let parsed: unknown;
  try {
    parsed = JSON.parse(trimmed);
  } catch {
    return [];
  }
  if (!Array.isArray(parsed)) return [];
  const errors: CompileError[] = [];
  for (const raw of parsed) {
    if (!raw || typeof raw !== "object") continue;
    const e = raw as KrivErrorJson;
    if (typeof e.code !== "string") continue;
    const fixState = e.state === "fix" ? "fix" : "no-fix";
    const error: CompileError = {
      code: e.code,
      file: typeof e.file === "string" ? e.file : "<unknown>",
      line: typeof e.line === "number" ? e.line : 0,
      column: typeof e.column === "number" ? e.column : 0,
      message: typeof e.message === "string" ? e.message : "",
      fixState,
    };
    if (fixState === "fix") {
      const fix = formatKrivFixEdits(e.fix);
      if (fix) error.fix = fix;
    }
    errors.push(error);
  }
  return errors;
}

export function stripKrivFixes(errors: CompileError[]): CompileError[] {
  return errors.map((e) => ({
    code: e.code,
    file: e.file,
    line: e.line,
    column: e.column,
    message: e.message,
    fixState: "no-fix",
  }));
}

export interface KrivTestFailureJson {
  code?: string;
  message?: string;
  line?: number;
  expected?: string;
  actual?: string;
  path?: string;
  detail?: string;
}

export interface KrivTestEntryJson {
  name?: string;
  file?: string;
  line?: number;
  status?: string;
  failures?: KrivTestFailureJson[];
}

export interface KrivTestReport {
  ok?: boolean;
  tests?: KrivTestEntryJson[];
}

export function parseKrivTestReport(output: string): KrivTestReport | null {
  const trimmed = output.trim();
  if (!trimmed) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(trimmed);
  } catch {
    return null;
  }
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) return null;
  const report = parsed as KrivTestReport;
  if (!Array.isArray(report.tests)) return null;
  return report;
}

export function failureFromKrivTest(
  test: KrivTestEntryJson,
  failure: KrivTestFailureJson,
): TestFailure {
  const name = test.name ?? "(unnamed)";
  const code = failure.code ?? "KRV-T004";
  const isRuntime = code === "KRV-T004" || code === "KRV-T005" || code === "KRV-T006";
  const haystack = `${failure.actual ?? ""} ${failure.detail ?? ""}`;
  const runtimeMatch = /KRV-R\d{3}/.exec(haystack);
  const errorClass = code === "KRV-T004" && runtimeMatch ? runtimeMatch[0] : code;
  let message: string;
  if (code === "KRV-T005") {
    message = failure.detail ?? failure.message ?? "test timed out";
  } else if (code === "KRV-T006") {
    message = failure.detail ? `non-deterministic tests: ${failure.detail}` : failure.message ?? "tests differ between runs";
  } else if (isRuntime) {
    message = failure.detail
      ? `unexpected runtime failure: ${failure.detail}`
      : `unexpected runtime failure: ${failure.actual ?? failure.message ?? "test failed"}`;
  } else {
    message = failure.message ?? "test failed";
  }
  const line = typeof failure.line === "number" && failure.line > 0 ? failure.line : test.line;
  const where = test.file ?? "tests";
  const stack = typeof line === "number" && line > 0 ? `${where}:${line}` : where;
  const out: TestFailure = {
    name,
    kind: isRuntime ? "runtime" : "assertion",
    errorClass,
    errorName: errorClass,
    message,
    stack,
  };
  if (failure.expected !== undefined) out.expected = failure.expected;
  if (failure.actual !== undefined) out.actual = failure.actual;
  if (typeof failure.path === "string" && failure.path.length > 0) out.path = failure.path;
  return out;
}

export function failuresFromKrivReport(report: KrivTestReport): TestFailure[] {
  const failures: TestFailure[] = [];
  for (const test of report.tests ?? []) {
    if (test.status === "pass") continue;
    const list = test.failures ?? [];
    if (list.length === 0) {
      failures.push({
        name: test.name ?? "(unnamed)",
        kind: "runtime",
        errorClass: "KRV-T004",
        errorName: "KRV-T004",
        message: "test failed with no failure detail",
        stack: `${test.file ?? "tests"}:${test.line ?? 0}`,
      });
      continue;
    }
    for (const failure of list) failures.push(failureFromKrivTest(test, failure));
  }
  return failures;
}
