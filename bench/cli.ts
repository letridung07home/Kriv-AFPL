import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { DEFAULT_MAX_FIX_ROUNDS, listSuites, loadSuite, parseLanguage, selectTasks } from "./harness/tasks.ts";
import { prepareWorkspace } from "./harness/workspace.ts";
import { validateTasks } from "./harness/validate.ts";
import { collectRun, readManifest } from "./harness/collect.ts";
import { githubToken, publishFullFiles } from "./harness/publish.ts";
import { renderMarkdown, type BenchSummary, type ReportSummary } from "./harness/metrics.ts";
import { defaultRunDir, runOpenAiSuite } from "./harness/agent-openai.ts";
import type { Language, Manifest, ManifestTask } from "./harness/types.ts";

interface ParsedArgs {
  flags: Record<string, string[]>;
  bools: Set<string>;
  positionals: string[];
}

function parseArgs(argv: string[]): ParsedArgs {
  const flags: Record<string, string[]> = {};
  const bools = new Set<string>();
  const positionals: string[] = [];
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (!arg.startsWith("--")) {
      positionals.push(arg);
      continue;
    }
    const key = arg.slice(2);
    const next = argv[i + 1];
    if (next === undefined || next.startsWith("--")) {
      bools.add(key);
      continue;
    }
    (flags[key] ??= []).push(next);
    i += 1;
  }
  return { flags, bools, positionals };
}

function one(args: ParsedArgs, key: string): string | undefined {
  return args.flags[key]?.[0];
}

function many(args: ParsedArgs, key: string): string[] {
  return args.flags[key] ?? [];
}

function requireOut(args: ParsedArgs): string {
  const out = one(args, "out");
  if (!out) {
    throw new Error(
      "--out is required; use the folder for the report's stage and phase under results/ (for example results/m6/phase1/<name>)",
    );
  }
  return out;
}

function maxFixRoundsArg(args: ParsedArgs): number {
  const raw = Number(one(args, "max-fix-rounds") ?? DEFAULT_MAX_FIX_ROUNDS);
  if (!Number.isInteger(raw) || raw < 0) {
    throw new Error("--max-fix-rounds must be a non-negative integer");
  }
  return raw;
}

function languageArg(args: ParsedArgs): Language {
  return parseLanguage(one(args, "lang"));
}

function krivV1Arg(args: ParsedArgs, language: Language): boolean {
  const krivV1 = args.bools.has("kriv-v1");
  if (krivV1 && language !== "kriv") {
    throw new Error("--kriv-v1 applies to Kriv runs only");
  }
  return krivV1;
}

function usage(): void {
  console.log(`kriv-bench (M0 harness)

Commands:
  list
  validate [--suite dev] [--lang typescript|kriv] [--kriv-v1] [--task <id>]...
  prepare --work-dir <dir> [--run-id <id>] [--suite dev] [--lang typescript|kriv] [--kriv-v1] [--task <id>]...
          [--max-fix-rounds N] [--agent <name>] [--no-fix] [--note <text>]...
  collect --work-dir <dir> --out <prefix> [--title <title>] [--note <text>]...
  run --agent openai --suite dev [--lang typescript|kriv] [--kriv-v1] [--task <id>]... [--work-dir <dir>]
      --out <prefix> [--max-fix-rounds N] [--concurrency N] [--no-fix] [--title <title>] [--note <text>]...
  report --in <summary.json | full.json> [--out <report.md>]
  publish-full <report.full.json>... [--replace]

--kriv-v1 runs Kriv tasks with Kriv v1 rules: it uses bench/reference/kriv-v1.md and the
kriv-v1 compiler binary (override with KRIV_V1_BIN), and it applies to --lang kriv only.
Default Kriv runs stay v0.

--out for run and collect uses the folder for the report's stage and phase under results/
(for example results/m6/phase1/<name>). run and collect write the small summary <name>.json
(tracked in git) and the full <name>.full.json (gitignored). When GITHUB_TOKEN or GH_TOKEN is
set, they upload the full file to the bench-runs GitHub release automatically before writing
the summary. publish-full uploads a full file by hand and needs the same token.
`);
}

async function cmdList(): Promise<void> {
  for (const suite of listSuites()) {
    const tasks = loadSuite(suite);
    console.log(`${suite}: ${tasks.length} tasks`);
    for (const task of tasks) {
      const needs = task.config.needs.join(",") || "pure";
      console.log(
        `  ${task.config.id.padEnd(22)} ${task.config.difficulty.padEnd(6)} needs=${needs.padEnd(10)} ${task.config.title}`,
      );
    }
  }
}

async function cmdValidate(args: ParsedArgs): Promise<number> {
  const suite = one(args, "suite") ?? "dev";
  const language = languageArg(args);
  const krivV1 = krivV1Arg(args, language);
  const tasks = selectTasks(suite, many(args, "task"), language, krivV1);
  const { ok } = await validateTasks(tasks);
  return ok ? 0 : 1;
}

async function cmdPrepare(args: ParsedArgs): Promise<number> {
  const workDir = one(args, "work-dir");
  if (!workDir) throw new Error("--work-dir is required");
  const suite = one(args, "suite") ?? "dev";
  const language = languageArg(args);
  const krivV1 = krivV1Arg(args, language);
  const noFix = args.bools.has("no-fix");
  if (noFix && language !== "kriv") {
    throw new Error("--no-fix applies to Kriv runs only");
  }
  const runId = one(args, "run-id") ?? `manual-${Date.now()}`;
  const maxFixRounds = maxFixRoundsArg(args);
  const agent = one(args, "agent") ?? "manual";
  const notes = many(args, "note");
  const tasks = selectTasks(suite, many(args, "task"), language, krivV1);
  const resolvedWorkDir = path.resolve(workDir);
  mkdirSync(resolvedWorkDir, { recursive: true });
  const manifestPath = path.join(resolvedWorkDir, "manifest.json");
  let manifest: Manifest;
  if (existsSync(manifestPath)) {
    manifest = readManifest(resolvedWorkDir);
    if (manifest.suite !== suite) {
      throw new Error(`Work dir manifest suite is ${manifest.suite}, not ${suite}`);
    }
    if ((manifest.language ?? "typescript") !== language) {
      throw new Error(
        `Work dir manifest language is ${manifest.language ?? "typescript"}, not ${language}`,
      );
    }
    if (manifest.maxFixRounds !== maxFixRounds) {
      throw new Error(
        `Work dir manifest maxFixRounds is ${manifest.maxFixRounds}, not ${maxFixRounds}`,
      );
    }
    if ((manifest.noFix ?? false) !== noFix) {
      throw new Error(
        `Work dir manifest noFix is ${manifest.noFix ?? false}, not ${noFix}`,
      );
    }
    if ((manifest.krivV1 ?? false) !== krivV1) {
      throw new Error(
        `Work dir manifest krivV1 is ${manifest.krivV1 ?? false}, not ${krivV1}`,
      );
    }
    manifest.notes = [...new Set([...(manifest.notes ?? []), ...notes])];
  } else {
    manifest = {
      runId,
      suite,
      language,
      agent,
      noFix,
      ...(krivV1 ? { krivV1: true } : {}),
      maxFixRounds,
      createdAt: new Date().toISOString(),
      notes,
      tasks: [],
    };
  }
  for (const task of tasks) {
    const workspace = path.join(resolvedWorkDir, "ws", task.config.id);
    prepareWorkspace(task, workspace, maxFixRounds, { noFix, krivV1 });
    const meta = JSON.parse(
      readFileSync(path.join(workspace, ".bench", "meta.json"), "utf8"),
    ) as { preparedAt: string };
    const manifestTask: ManifestTask = {
      id: task.config.id,
      workspace,
      taskDir: task.dir,
      preparedAt: meta.preparedAt,
    };
    manifest.tasks = manifest.tasks.filter((t) => t.id !== task.config.id).concat(manifestTask);
    console.log(`[prepare] ${task.config.id} -> ${workspace}`);
  }
  writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + "\n", "utf8");
  console.log(`[prepare] manifest: ${manifestPath}`);
  return 0;
}

async function cmdCollect(args: ParsedArgs): Promise<number> {
  const workDir = one(args, "work-dir");
  if (!workDir) throw new Error("--work-dir is required");
  const out = requireOut(args);
  const resolvedWorkDir = path.resolve(workDir);
  const summary = await collectRun(resolvedWorkDir, path.resolve(out), {
    title: one(args, "title"),
    notes: many(args, "note"),
  });
  printHeadline(summary);
  return 0;
}

async function cmdRun(args: ParsedArgs): Promise<number> {
  const agent = one(args, "agent") ?? "openai";
  if (agent !== "openai") {
    throw new Error(
      `Unsupported agent "${agent}" for "run". Use "run --agent openai" with an OpenAI-compatible API, or use "prepare" then "collect" with an external agent.`,
    );
  }
  const out = requireOut(args);
  const suite = one(args, "suite") ?? "dev";
  const language = languageArg(args);
  const krivV1 = krivV1Arg(args, language);
  const noFix = args.bools.has("no-fix");
  if (noFix && language !== "kriv") {
    throw new Error("--no-fix applies to Kriv runs only");
  }
  const tasks = selectTasks(suite, many(args, "task"), language, krivV1);
  const maxFixRounds = maxFixRoundsArg(args);
  const workDir = path.resolve(one(args, "work-dir") ?? defaultRunDir());
  const runId = one(args, "run-id") ?? path.basename(workDir);
  const notes = many(args, "note");
  const concurrency = Number(one(args, "concurrency") ?? 1);
  if (!Number.isInteger(concurrency) || concurrency < 1) {
    throw new Error("--concurrency must be a positive integer");
  }
  const summary = await runOpenAiSuite(tasks, {
    suite,
    language,
    runId,
    title: one(args, "title"),
    workDir,
    maxFixRounds,
    outPrefix: path.resolve(out),
    notes,
    concurrency,
    noFix,
    krivV1,
  });
  printHeadline(summary);
  return 0;
}

async function cmdReport(args: ParsedArgs): Promise<number> {
  const input = one(args, "in");
  if (!input) throw new Error("--in is required");
  const summary = JSON.parse(readFileSync(path.resolve(input), "utf8")) as
    | BenchSummary
    | ReportSummary;
  const out = one(args, "out") ?? path.resolve(input).replace(/\.(full\.)?json$/, "") + ".md";
  writeFileSync(path.resolve(out), renderMarkdown(summary), "utf8");
  console.log(`[report] wrote ${path.resolve(out)}`);
  return 0;
}

async function cmdPublishFull(args: ParsedArgs): Promise<number> {
  const token = githubToken();
  if (!token) {
    throw new Error(
      "publish-full needs GITHUB_TOKEN or GH_TOKEN with permission to write releases",
    );
  }
  const published = await publishFullFiles({
    files: args.positionals,
    token,
    replace: args.bools.has("replace"),
  });
  for (const entry of published) {
    console.log(`[publish-full] ${entry.status} ${entry.asset} -> ${entry.url}`);
  }
  return 0;
}

function printHeadline(summary: BenchSummary): void {
  const m = summary.metrics;
  const pct = (v: number) => `${(v * 100).toFixed(1)}%`;
  console.log("");
  console.log(`Tasks: ${m.tasks}  Final pass: ${pct(m.finalPassRate)} (${m.passed}/${m.tasks})`);
  console.log(`One-try rate: ${pct(m.oneTryRate)} (${m.oneTryCount}/${m.tasks})`);
  console.log(
    `Mean fix rounds: ${m.meanFixRounds === null ? "n/a" : m.meanFixRounds.toFixed(2)}  Median: ${
      m.medianFixRounds === null ? "n/a" : m.medianFixRounds.toFixed(2)
    }`,
  );
  console.log(
    `Share 0 rounds: ${pct(m.shareZeroRounds)}  Share 2+ rounds: ${pct(m.shareTwoPlusRounds)}`,
  );
  console.log(
    `Fix success rate: ${
      m.fixSuccessRate === null ? "n/a" : `${pct(m.fixSuccessRate)} (${m.fixRoundsSucceeded}/${m.fixRoundsApplied})`
    }`,
  );
  const causes = Object.entries(m.roundCauses);
  if (causes.length > 0) {
    console.log(
      `Round causes: ${causes
        .sort((a, b) => b[1] - a[1])
        .map(([k, v]) => `${k}=${v}`)
        .join(", ")}`,
    );
  }
  if (m.errorClassCosts.length > 0) {
    console.log("Top error classes by round cost:");
    for (const row of m.errorClassCosts.slice(0, 8)) {
      console.log(
        `  ${row.errorClass.padEnd(18)} cost=${row.roundsCost.toFixed(1)} primary=${row.roundsPrimary} occurrences=${row.occurrences}`,
      );
    }
  }
}

async function main(): Promise<number> {
  const [command, ...rest] = process.argv.slice(2);
  if (!command || command === "--help" || command === "-h" || command === "help") {
    usage();
    return 0;
  }
  const args = parseArgs(rest);
  if (command !== "publish-full" && args.positionals.length > 0) {
    throw new Error(`Unexpected argument: ${args.positionals[0]}`);
  }
  if (command === "list") return cmdList() as unknown as Promise<number>;
  if (command === "validate") return cmdValidate(args);
  if (command === "prepare") return cmdPrepare(args);
  if (command === "collect") return cmdCollect(args);
  if (command === "run") return cmdRun(args);
  if (command === "report") return cmdReport(args);
  if (command === "publish-full") return cmdPublishFull(args);
  throw new Error(`Unknown command: ${command}`);
}

try {
  const code = await main();
  process.exit(code);
} catch (err) {
  console.error(`[error] ${err instanceof Error ? err.message : String(err)}`);
  process.exit(1);
}
