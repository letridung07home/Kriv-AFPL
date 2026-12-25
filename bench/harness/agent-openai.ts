import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import type { Language, Manifest, ManifestTask, Task } from "./types.ts";
import { benchRoot, listFiles, toPosix } from "./tasks.ts";
import { prepareWorkspace, taskMarkdown } from "./workspace.ts";
import { performLoggedCheck, readCheckLog } from "./checker.ts";
import { collectRun } from "./collect.ts";
import type { BenchSummary } from "./metrics.ts";

export interface OpenAiConfig {
  apiKey: string;
  baseUrl: string;
  model: string;
  timeoutMs: number;
  reasoningEffort: string;
}

export function normalizeBaseUrl(raw: string): string {
  let url = raw.trim().replace(/\/+$/, "");
  url = url.replace(/\/(chat\/completions|responses)$/i, "");
  return url.replace(/\/+$/, "");
}

export const BENCH_MODEL = "hy4-flash";
export const BENCH_REASONING_EFFORT = "none";

export function loadOpenAiConfig(env: NodeJS.ProcessEnv = process.env): OpenAiConfig {
  const apiKey = env.KRIV_BENCH_API_KEY ?? env.OPENAI_API_KEY ?? "";
  const baseUrl = normalizeBaseUrl(
    env.KRIV_BENCH_BASE_URL ?? env.OPENAI_BASE_URL ?? "https://api.openai.com/v1",
  );
  const modelRaw = (env.KRIV_BENCH_MODEL ?? "").trim();
  const model = modelRaw || BENCH_MODEL;
  const timeoutRaw = Number(env.KRIV_BENCH_HTTP_TIMEOUT_MS ?? 180000);
  const reasoningRaw = (env.KRIV_BENCH_REASONING_EFFORT ?? "").trim();
  const reasoningEffort = reasoningRaw || BENCH_REASONING_EFFORT;
  if (model !== BENCH_MODEL) {
    throw new Error(
      `KRIV_BENCH_MODEL is "${model}". This benchmark allows only "${BENCH_MODEL}" so results stay comparable and cost stays bounded. Unset it or set it to "${BENCH_MODEL}".`,
    );
  }
  if (reasoningEffort !== BENCH_REASONING_EFFORT) {
    throw new Error(
      `KRIV_BENCH_REASONING_EFFORT is "${reasoningEffort}". This benchmark allows only "${BENCH_REASONING_EFFORT}" (thinking off) so results stay comparable and cost stays bounded. Unset it or set it to "${BENCH_REASONING_EFFORT}".`,
    );
  }
  if (!apiKey) {
    throw new Error(
      "No API key. Set KRIV_BENCH_API_KEY (or OPENAI_API_KEY) in the environment to run the hosted-model baseline.",
    );
  }
  return {
    apiKey,
    baseUrl,
    model,
    timeoutMs: Number.isFinite(timeoutRaw) && timeoutRaw > 0 ? timeoutRaw : 180000,
    reasoningEffort,
  };
}

export function assertFixedSetting(
  config: Pick<OpenAiConfig, "model" | "reasoningEffort">,
): void {
  if (config.model !== BENCH_MODEL) {
    throw new Error(
      `Model "${config.model}" is not allowed. This benchmark allows only "${BENCH_MODEL}" so results stay comparable and cost stays bounded.`,
    );
  }
  if (config.reasoningEffort !== BENCH_REASONING_EFFORT) {
    throw new Error(
      `Reasoning effort "${config.reasoningEffort}" is not allowed. This benchmark allows only "${BENCH_REASONING_EFFORT}" (thinking off) so results stay comparable and cost stays bounded.`,
    );
  }
}

interface ToolCall {
  id: string;
  type?: string;
  function?: { name?: string; arguments?: string };
}

interface AssistantMessage {
  role: "assistant";
  content: string | null;
  tool_calls?: ToolCall[];
}

interface ChatMessage {
  role: "system" | "user" | "assistant" | "tool";
  content: string | null;
  tool_calls?: ToolCall[];
  tool_call_id?: string;
}

const TOOLS = [
  {
    type: "function",
    function: {
      name: "list_files",
      description: "List files in the workspace. Optional path is relative to the workspace root.",
      parameters: {
        type: "object",
        properties: { path: { type: "string" } },
        additionalProperties: false,
      },
    },
  },
  {
    type: "function",
    function: {
      name: "read_file",
      description: "Read a text file in the workspace. Path is relative to the workspace root.",
      parameters: {
        type: "object",
        properties: { path: { type: "string" } },
        required: ["path"],
        additionalProperties: false,
      },
    },
  },
  {
    type: "function",
    function: {
      name: "write_file",
      description:
        "Write a file under src/ in the workspace. Path is relative to the workspace root. Creates or replaces the file.",
      parameters: {
        type: "object",
        properties: { path: { type: "string" }, content: { type: "string" } },
        required: ["path", "content"],
        additionalProperties: false,
      },
    },
  },
  {
    type: "function",
    function: {
      name: "run_check",
      description:
        "Compile and test the workspace. Returns the feedback. Exit PASS when all tests pass. Limited number of calls.",
      parameters: { type: "object", properties: {}, additionalProperties: false },
    },
  },
];

function resolveInside(workspace: string, relPath: string): string {
  const root = path.resolve(workspace);
  const abs = path.resolve(root, relPath);
  if (abs !== root && !abs.startsWith(root + path.sep)) {
    throw new Error(`Path escapes the workspace: ${relPath}`);
  }
  return abs;
}

function resolveInsideSrc(workspace: string, relPath: string): string {
  const abs = resolveInside(workspace, relPath);
  const srcRoot = path.resolve(workspace, "src");
  if (!abs.startsWith(srcRoot + path.sep) && abs !== srcRoot) {
    throw new Error(`write_file only allows paths under src/: ${relPath}`);
  }
  return abs;
}

function listWorkspaceFiles(workspace: string, subPath = "."): string[] {
  const base = resolveInside(workspace, subPath);
  const out: string[] = [];
  const walk = (dir: string) => {
    for (const file of listFiles(dir)) {
      const rel = toPosix(path.relative(workspace, file));
      if (rel.startsWith("node_modules/") || rel.startsWith(".bench/")) continue;
      out.push(rel);
    }
  };
  walk(base);
  return out.slice(0, 200);
}

async function chatCompletion(
  config: OpenAiConfig,
  body: Record<string, unknown>,
): Promise<{ message: AssistantMessage }> {
  const url = `${config.baseUrl}/chat/completions`;
  const maxAttempts = 5;
  let lastError = "";
  for (let attempt = 1; attempt <= maxAttempts; attempt += 1) {
    let res: Response;
    try {
      res = await fetch(url, {
        method: "POST",
        headers: {
          "content-type": "application/json",
          authorization: `Bearer ${config.apiKey}`,
        },
        body: JSON.stringify(body),
        signal: AbortSignal.timeout(config.timeoutMs),
      });
    } catch (err) {
      lastError = err instanceof Error ? err.message : String(err);
      if (attempt === maxAttempts) break;
      console.log(`[run] API retry ${attempt}/${maxAttempts} after request error: ${lastError.slice(0, 120)}`);
      await new Promise((r) => setTimeout(r, 1000 * attempt));
      continue;
    }
    let text: string;
    try {
      text = await res.text();
    } catch (err) {
      lastError = err instanceof Error ? err.message : String(err);
      if (attempt === maxAttempts) break;
      console.log(`[run] API retry ${attempt}/${maxAttempts} after response read error: ${lastError.slice(0, 120)}`);
      await new Promise((r) => setTimeout(r, 1000 * attempt));
      continue;
    }
    if (!res.ok) {
      lastError = `HTTP ${res.status}: ${text.slice(0, 500)}`;
      if (res.status !== 429 && res.status < 500) {
        throw new Error(`Model API error: ${lastError}`);
      }
      if (attempt === maxAttempts) break;
      const retryAfter = Number(res.headers.get("retry-after"));
      const delayMs =
        Number.isFinite(retryAfter) && retryAfter > 0
          ? Math.min(60000, retryAfter * 1000)
          : Math.min(60000, 5000 * attempt);
      console.log(`[run] API retry ${attempt}/${maxAttempts} after ${delayMs} ms: ${lastError.slice(0, 120)}`);
      await new Promise((r) => setTimeout(r, delayMs));
      continue;
    }
    let message: AssistantMessage | undefined;
    try {
      const data = JSON.parse(text) as {
        choices?: { message?: AssistantMessage }[];
        error?: { message?: string };
      };
      message = data.choices?.[0]?.message;
    } catch {
      message = undefined;
    }
    if (!message) {
      lastError = `Model API returned no message: ${text.slice(0, 500)}`;
      if (attempt === maxAttempts) break;
      await new Promise((r) => setTimeout(r, 1000 * attempt));
      continue;
    }
    return { message };
  }
  throw new Error(`Model API request failed after retries: ${lastError}`);
}

export interface OpenAiTaskOutcome {
  taskId: string;
  passed: boolean;
  checks: number;
  steps: number;
}

export async function runOpenAiTask(
  task: Task,
  workspace: string,
  logPath: string,
  config: OpenAiConfig,
  options: { maxFixRounds: number; maxSteps?: number; noFix?: boolean; krivV1?: boolean },
): Promise<OpenAiTaskOutcome> {
  assertFixedSetting(config);
  const maxFixRounds = options.maxFixRounds;
  const maxSteps = options.maxSteps ?? 30;
  const maxChecks = maxFixRounds + 1;
  const isKriv = task.language === "kriv";
  // The explicit option wins; task.krivV1 is the fallback for direct calls.
  const krivV1 = isKriv && (options.krivV1 ?? task.krivV1 === true);
  const solutionPath = isKriv ? "src/solution.kriv" : "src/solution.ts";
  const referenceFile = isKriv ? (krivV1 ? "kriv-v1.md" : "kriv.md") : "typescript.md";
  const languageRule = isKriv
    ? "- Do not define fn main(). Tests call your functions directly.\n"
    : "";
  const reference = readFileSync(path.join(benchRoot(), "reference", referenceFile), "utf8");
  const systemPrompt = `You are a coding agent. You solve one programming task in one workspace.

Use the tools to inspect files, write the solution, and check it.
Rules:
- Write the solution in ${solutionPath}. You may add helper files under src/.
- Do not edit tests. run_check restores tests before every run.
${languageRule}- Check your work only with run_check. It compiles and tests the workspace.
- You may call run_check at most ${maxChecks} times: the first draft plus up to ${maxFixRounds} fix rounds.
- Stop as soon as run_check reports PASS. Then reply with a short final message and no tool calls.
- If run_check says the check limit is reached, stop and reply with the failure.
- Do not read or write paths outside the workspace.

# Task instructions
${taskMarkdown(task, maxFixRounds, krivV1)}

# Task spec
${task.spec}

# Language reference
${reference}
`;
  const messages: ChatMessage[] = [
    { role: "system", content: systemPrompt },
    {
      role: "user",
      content: `Solve the task "${task.config.title}". Read SPEC.md and ${solutionPath} first, then write ${solutionPath} and call run_check.`,
    },
  ];

  let passed = false;
  let steps = 0;
  let consecutiveNoTool = 0;
  for (; steps < maxSteps; steps += 1) {
    const callStarted = Date.now();
    const requestBody: Record<string, unknown> = {
      model: config.model,
      messages,
      tools: TOOLS,
      tool_choice: "auto",
      temperature: 0,
      reasoning_effort: config.reasoningEffort,
    };
    const { message } = await chatCompletion(config, requestBody);
    console.log(
      `[run] ${task.config.id} step ${steps + 1}: ${Date.now() - callStarted} ms, tools=[${(message.tool_calls ?? [])
        .map((c) => c.function?.name ?? "?")
        .join(",")}]`,
    );
    const assistant: AssistantMessage = {
      role: "assistant",
      content: message.content ?? null,
    };
    if (message.tool_calls && message.tool_calls.length > 0) {
      assistant.tool_calls = message.tool_calls;
    }
    messages.push(assistant);

    const toolCalls = message.tool_calls ?? [];
    if (toolCalls.length === 0) {
      consecutiveNoTool += 1;
      const log = readCheckLog(logPath);
      if (log.some((e) => e.pass)) {
        passed = true;
        break;
      }
      if (consecutiveNoTool >= 2) break;
      messages.push({
        role: "user",
        content:
          "You have not passed a check yet. Continue with tools. If you are done, call run_check once to verify.",
      });
      continue;
    }
    consecutiveNoTool = 0;
    for (const call of toolCalls) {
      const name = call.function?.name ?? "";
      let args: Record<string, unknown> = {};
      try {
        const parsed: unknown = JSON.parse(call.function?.arguments || "{}");
        if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
          args = parsed as Record<string, unknown>;
        }
      } catch {
        args = {};
      }
      let output: string;
      try {
        if (name === "list_files") {
          const sub = typeof args.path === "string" && args.path.length > 0 ? args.path : ".";
          output = listWorkspaceFiles(workspace, sub).join("\n") || "(no files)";
        } else if (name === "read_file") {
          const rel = String(args.path ?? "");
          const abs = resolveInside(workspace, rel);
          if (!existsSync(abs)) output = `File not found: ${rel}`;
          else {
            const text = readFileSync(abs, "utf8");
            output = text.length > 30000 ? text.slice(0, 30000) + "\n..." : text;
          }
        } else if (name === "write_file") {
          const rel = String(args.path ?? "");
          const content = typeof args.content === "string" ? args.content : "";
          const abs = resolveInsideSrc(workspace, rel);
          mkdirSync(path.dirname(abs), { recursive: true });
          writeFileSync(abs, content, "utf8");
          output = `Wrote ${content.length} bytes to ${rel}`;
        } else if (name === "run_check") {
          const outcome = await performLoggedCheck(task, workspace, logPath, maxFixRounds, {
            benchRootDir: benchRoot(),
            noFix: options.noFix,
            krivV1,
          });
          output = outcome.message;
          if (outcome.entry?.pass) passed = true;
        } else {
          output = `Unknown tool: ${name}`;
        }
      } catch (err) {
        output = `Tool error: ${err instanceof Error ? err.message : String(err)}`;
      }
      messages.push({
        role: "tool",
        tool_call_id: call.id,
        content: output.length > 20000 ? output.slice(0, 20000) + "\n..." : output,
      });
    }
    if (passed) break;
    const log = readCheckLog(logPath);
    if (log.length >= maxChecks && !log.some((e) => e.pass)) break;
  }
  return {
    taskId: task.config.id,
    passed,
    checks: readCheckLog(logPath).length,
    steps,
  };
}

export interface ManifestExpectations {
  runId: string;
  suite: string;
  language: Language;
  model: string;
  reasoningEffort: string | null;
  concurrency: number;
  noFix: boolean;
  krivV1: boolean;
  maxFixRounds: number;
}

export function manifestMismatches(prior: Manifest, current: ManifestExpectations): string[] {
  const mismatches: string[] = [];
  if (prior.runId !== current.runId) {
    mismatches.push(`runId ${prior.runId} != ${current.runId}`);
  }
  if (prior.suite !== current.suite) {
    mismatches.push(`suite ${prior.suite} != ${current.suite}`);
  }
  if ((prior.language ?? "typescript") !== current.language) {
    mismatches.push(`language ${prior.language ?? "typescript"} != ${current.language}`);
  }
  if ((prior.model ?? "") !== current.model) {
    mismatches.push(`model ${prior.model ?? "(none)"} != ${current.model}`);
  }
  if (prior.maxFixRounds !== current.maxFixRounds) {
    mismatches.push(`maxFixRounds ${prior.maxFixRounds} != ${current.maxFixRounds}`);
  }
  if ((prior.reasoningEffort ?? null) !== current.reasoningEffort) {
    mismatches.push(
      `reasoningEffort ${prior.reasoningEffort ?? "(unset)"} != ${current.reasoningEffort ?? "(unset)"}`,
    );
  }
  if (prior.concurrency !== undefined && prior.concurrency !== current.concurrency) {
    mismatches.push(`concurrency ${prior.concurrency} != ${current.concurrency}`);
  }
  if ((prior.noFix ?? false) !== current.noFix) {
    mismatches.push(`noFix ${prior.noFix ?? false} != ${current.noFix}`);
  }
  if ((prior.krivV1 ?? false) !== current.krivV1) {
    mismatches.push(`krivV1 ${prior.krivV1 ?? false} != ${current.krivV1}`);
  }
  return mismatches;
}

// Normalize suite tasks for the requested Kriv mode so the manifest, workspace
// and prompt cannot disagree. v1 mode applies to Kriv tasks only.
export function normalizeSuiteTasks(tasks: Task[], krivV1: boolean): Task[] {
  if (!krivV1) return tasks;
  if (tasks.some((task) => task.language !== "kriv")) {
    throw new Error("--kriv-v1 applies to Kriv runs only");
  }
  return tasks.map((task) => ({ ...task, krivV1: true }));
}

export interface OpenAiSuiteOptions {
  suite: string;
  language?: Language;
  runId: string;
  title?: string;
  workDir: string;
  maxFixRounds: number;
  outPrefix: string;
  notes?: string[];
  maxSteps?: number;
  concurrency?: number;
  noFix?: boolean;
  krivV1?: boolean;
}

export async function runOpenAiSuite(
  tasks: Task[],
  options: OpenAiSuiteOptions,
): Promise<BenchSummary> {
  const config = loadOpenAiConfig();
  const language: Language = options.language ?? "typescript";
  const requestedWorkers =
    Number.isInteger(options.concurrency) && (options.concurrency ?? 1) > 0 ? options.concurrency! : 1;
  const reasoningEffort = config.reasoningEffort;
  const noFix = options.noFix === true;
  const krivV1 = language === "kriv" && options.krivV1 === true;
  const suiteTasks = normalizeSuiteTasks(tasks, krivV1);
  const manifestPath = path.join(options.workDir, "manifest.json");
  mkdirSync(options.workDir, { recursive: true });
  const priorTasks = new Map<string, ManifestTask>();
  let priorManifest: Manifest | null = null;
  if (existsSync(manifestPath)) {
    try {
      priorManifest = JSON.parse(readFileSync(manifestPath, "utf8")) as Manifest;
      for (const t of priorManifest.tasks ?? []) priorTasks.set(t.id, t);
    } catch {
      // Start with an empty task list if the old manifest is unreadable.
      priorManifest = null;
    }
  }
  if (priorManifest) {
    const mismatches = manifestMismatches(priorManifest, {
      runId: options.runId,
      suite: options.suite,
      language,
      model: config.model,
      reasoningEffort,
      concurrency: requestedWorkers,
      noFix,
      krivV1,
      maxFixRounds: options.maxFixRounds,
    });
    if (mismatches.length > 0) {
      throw new Error(
        `Work dir ${options.workDir} holds a different run (${mismatches.join("; ")}). Use a new --work-dir to start a new baseline, or repeat the same settings to resume.`,
      );
    }
  }
  const manifest: Manifest = {
    runId: options.runId,
    title: options.title ?? priorManifest?.title,
    suite: options.suite,
    language,
    agent: "openai-compatible",
    model: config.model,
    reasoningEffort,
    concurrency: requestedWorkers,
    noFix,
    krivV1,
    maxFixRounds: options.maxFixRounds,
    createdAt: priorManifest?.createdAt ?? new Date().toISOString(),
    notes:
      options.notes && options.notes.length > 0 ? options.notes : priorManifest?.notes ?? [],
    tasks: [...(priorManifest?.tasks ?? [])],
  };
  if (!krivV1) delete manifest.krivV1;
  const maxChecks = options.maxFixRounds + 1;
  const queue = [...suiteTasks];
  const workerCount = Math.max(1, Math.min(requestedWorkers, queue.length || 1));
  let failure: unknown = null;

  const runOne = async (task: Task): Promise<void> => {
    const workspace = path.join(options.workDir, "ws", task.config.id);
    const logPath = path.join(workspace, ".bench", "checks.jsonl");
    if (existsSync(logPath) && existsSync(manifestPath)) {
      const priorLog = readCheckLog(logPath);
      const priorTask = priorTasks.get(task.config.id);
      const passed = priorLog.some((e) => e.pass);
      const finished = passed || priorLog.length >= maxChecks;
      if (finished && priorTask) {
        manifest.tasks = manifest.tasks.filter((t) => t.id !== task.config.id).concat(priorTask);
        writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + "\n", "utf8");
        console.log(
          `[run] ${task.config.id}: skip (already finished: ${passed ? "passed" : "failed"}) checks=${priorLog.length}`,
        );
        return;
      }
    }
    prepareWorkspace(task, workspace, options.maxFixRounds, { noFix, krivV1 });
    const meta = JSON.parse(
      readFileSync(path.join(workspace, ".bench", "meta.json"), "utf8"),
    ) as { preparedAt: string };
    const manifestTask: ManifestTask = {
      id: task.config.id,
      workspace,
      taskDir: task.dir,
      preparedAt: meta.preparedAt,
    };
    priorTasks.set(task.config.id, manifestTask);
    manifest.tasks = manifest.tasks.filter((t) => t.id !== task.config.id).concat(manifestTask);
    writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + "\n", "utf8");
    let outcome: OpenAiTaskOutcome;
    try {
      outcome = await runOpenAiTask(task, workspace, logPath, config, {
        maxFixRounds: options.maxFixRounds,
        maxSteps: options.maxSteps,
        noFix,
        krivV1,
      });
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err);
      console.error(`[run] stopped at task ${task.config.id}: ${message}`);
      console.error(
        `[run] run the same command with the same --work-dir to resume; finished tasks are skipped.`,
      );
      throw err;
    }
    console.log(
      `[run] ${outcome.taskId}: ${outcome.passed ? "PASS" : "FAIL"} checks=${outcome.checks} steps=${outcome.steps}`,
    );
  };

  const worker = async (): Promise<void> => {
    for (;;) {
      if (failure) return;
      const task = queue.shift();
      if (!task) return;
      try {
        await runOne(task);
      } catch (err) {
        if (!failure) failure = err;
        return;
      }
    }
  };

  await Promise.all(Array.from({ length: workerCount }, () => worker()));
  if (failure) throw failure;
  return collectRun(options.workDir, options.outPrefix, { title: manifest.title });
}

export function defaultRunDir(): string {
  return mkdtempSync(path.join(os.tmpdir(), "kriv-bench-run-"));
}
