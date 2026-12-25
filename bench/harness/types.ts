export type Language = "typescript" | "kriv";

export type Cause =
  | "compile-error-with-fix"
  | "compile-error-no-fix"
  | "test-failure"
  | "runtime-error";

export interface CompileError {
  code: string;
  file: string;
  line: number;
  column: number;
  message: string;
  fixState: "fix" | "no-fix";
  fix?: string;
}

export interface TestFailure {
  name: string;
  kind: "assertion" | "runtime";
  errorClass: string;
  errorName: string;
  message: string;
  expected?: unknown;
  actual?: unknown;
  operator?: string;
  path?: string;
  stack?: string;
}

export interface CompileResult {
  ok: boolean;
  errors: CompileError[];
  rawOutput: string;
  durationMs: number;
}

export interface TestsResult {
  ran: boolean;
  total: number;
  passed: number;
  failed: number;
  failures: TestFailure[];
  rawSummary: string;
  durationMs: number;
  timedOut: boolean;
}

export interface CheckResult {
  pass: boolean;
  cause: Cause | null;
  primaryErrorClass: string | null;
  errorClasses: string[];
  compile: CompileResult;
  tests: TestsResult;
  feedback: string;
  totalDurationMs: number;
}

export interface CheckLogEntry extends CheckResult {
  checkNumber: number;
  at: string;
  solutionHash: string;
  testsRestored: boolean;
  verify?: boolean;
}

export interface TaskConfig {
  id: string;
  title: string;
  difficulty: "easy" | "medium" | "hard";
  needs: string[];
  timeoutMs?: number;
}

export interface Task {
  config: TaskConfig;
  dir: string;
  spec: string;
  language: Language;
  krivV1?: boolean;
}

export interface ManifestTask {
  id: string;
  workspace: string;
  taskDir: string;
  preparedAt: string;
}

export interface Manifest {
  runId: string;
  title?: string;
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
  notes?: string[];
  tasks: ManifestTask[];
}
