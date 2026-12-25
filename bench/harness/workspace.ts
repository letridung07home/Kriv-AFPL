import {
  chmodSync,
  cpSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { createHash } from "node:crypto";
import path from "node:path";
import type { Task } from "./types.ts";
import { benchRoot, listFiles, toPosix } from "./tasks.ts";

export function hashTree(rootDir: string): string {
  const hash = createHash("sha256");
  for (const file of listFiles(rootDir)) {
    const rel = toPosix(path.relative(rootDir, file));
    hash.update(rel);
    hash.update("\0");
    hash.update(readFileSync(file));
    hash.update("\0");
  }
  return hash.digest("hex");
}

export function solutionHash(workspaceDir: string): string {
  return hashTree(path.join(workspaceDir, "src"));
}

export function taskSourceRoot(task: Task): string {
  return task.language === "kriv" ? path.join(task.dir, "kriv") : task.dir;
}

export function taskMarkdown(
  task: Task,
  maxFixRounds: number,
  krivV1 = task.krivV1 === true,
): string {
  const maxChecks = maxFixRounds + 1;
  if (task.language === "kriv") {
    const version = krivV1 ? "v1" : "v0";
    const command = krivV1 ? "kriv-v1" : "kriv";
    return `# Task: ${task.config.title}

Read \`SPEC.md\`. Write the solution in \`src/solution.kriv\`. \`REFERENCE.md\` has the Kriv ${version} rules.

- Edit only files under \`src/\`.
- Do not edit tests. \`./check.sh\` restores \`tests/\` before every run.
- Do not define \`fn main()\`. Tests call your functions directly.
- Run \`./check.sh\` to check your work. It runs \`${command} check\` and then \`${command} test\`. Exit code 0 means pass. Exit code 1 means fail and prints the feedback.
- Run \`./check.sh\` at most ${maxChecks} times: the first draft plus up to ${maxFixRounds} fix rounds.
- Stop as soon as \`./check.sh\` passes. Do not run it again after a pass.
- If \`./check.sh\` says the limit is reached, stop and report the failure.
`;
  }
  return `# Task: ${task.config.title}

Read \`SPEC.md\`. Write the solution in \`src/solution.ts\`. \`REFERENCE.md\` has the rules for this language.

- Edit only files under \`src/\`.
- Do not edit tests. \`./check.sh\` restores \`tests/\` before every run.
- Run \`./check.sh\` to check your work. It compiles with \`tsc\` and runs the tests. Exit code 0 means pass. Exit code 1 means fail and prints the feedback.
- Run \`./check.sh\` at most ${maxChecks} times: the first draft plus up to ${maxFixRounds} fix rounds.
- Stop as soon as \`./check.sh\` passes. Do not run it again after a pass.
- If \`./check.sh\` says the limit is reached, stop and report the failure.
`;
}

const WORKSPACE_TSCONFIG = {
  compilerOptions: {
    target: "ES2022",
    module: "NodeNext",
    moduleResolution: "NodeNext",
    strict: true,
    noEmit: true,
    allowImportingTsExtensions: true,
    erasableSyntaxOnly: true,
    verbatimModuleSyntax: true,
    skipLibCheck: true,
    types: ["node"],
  },
  include: ["src/**/*.ts", "tests/**/*.ts"],
};

function writeCheckScript(
  workspaceDir: string,
  task: Task,
  maxFixRounds: number,
  noFix: boolean,
  krivV1: boolean,
): void {
  const root = benchRoot();
  const noFixFlag = noFix ? " --no-fix" : "";
  const langFlag = task.language === "kriv" ? " \\\n  --lang kriv" : "";
  const v1Flag = krivV1 ? " \\\n  --kriv-v1" : "";
  const checkScript = `#!/usr/bin/env bash
set -u
HERE="$(cd "$(dirname "\${BASH_SOURCE[0]}")" && pwd)"
exec node ${JSON.stringify(path.join(root, "harness", "check-entry.ts"))} \\
  --task ${JSON.stringify(task.dir)} \\
  --workspace "$HERE" \\
  --log "$HERE/.bench/checks.jsonl"${langFlag}${v1Flag} \\
  --max-fix-rounds ${maxFixRounds}${noFixFlag}
`;
  const checkPath = path.join(workspaceDir, "check.sh");
  writeFileSync(checkPath, checkScript, "utf8");
  chmodSync(checkPath, 0o755);
}

export function prepareWorkspace(
  task: Task,
  workspaceDir: string,
  maxFixRounds: number,
  options: { noFix?: boolean; krivV1?: boolean } = {},
): string {
  const noFix = options.noFix === true;
  // The explicit option wins; task.krivV1 is the fallback for direct calls.
  const krivV1 = task.language === "kriv" && (options.krivV1 ?? (task.krivV1 === true));
  rmSync(workspaceDir, { recursive: true, force: true });
  mkdirSync(path.join(workspaceDir, "src"), { recursive: true });
  mkdirSync(path.join(workspaceDir, "tests"), { recursive: true });
  mkdirSync(path.join(workspaceDir, ".bench"), { recursive: true });

  const sourceRoot = taskSourceRoot(task);
  const starterDir = path.join(sourceRoot, "starter");
  if (!existsSync(starterDir)) {
    throw new Error(`Missing starter dir for task ${task.config.id} (${starterDir})`);
  }
  cpSync(starterDir, workspaceDir, { recursive: true, force: true });
  cpSync(path.join(sourceRoot, "tests"), path.join(workspaceDir, "tests"), {
    recursive: true,
    force: true,
  });

  if (task.language === "kriv") {
    cpSync(
      path.join(benchRoot(), "reference", krivV1 ? "kriv-v1.md" : "kriv.md"),
      path.join(workspaceDir, "REFERENCE.md"),
    );
    writeFileSync(path.join(workspaceDir, "SPEC.md"), task.spec, "utf8");
    writeFileSync(path.join(workspaceDir, "TASK.md"), taskMarkdown(task, maxFixRounds, krivV1), "utf8");
  } else {
    cpSync(
      path.join(benchRoot(), "reference", "typescript.md"),
      path.join(workspaceDir, "REFERENCE.md"),
    );
    writeFileSync(path.join(workspaceDir, "SPEC.md"), task.spec, "utf8");
    writeFileSync(path.join(workspaceDir, "TASK.md"), taskMarkdown(task, maxFixRounds), "utf8");
    writeFileSync(
      path.join(workspaceDir, "package.json"),
      JSON.stringify({ private: true, type: "module" }, null, 2) + "\n",
      "utf8",
    );
    writeFileSync(
      path.join(workspaceDir, "tsconfig.json"),
      JSON.stringify(WORKSPACE_TSCONFIG, null, 2) + "\n",
      "utf8",
    );

    const nodeModulesLink = path.join(workspaceDir, "node_modules");
    if (!existsSync(nodeModulesLink)) {
      symlinkSync(path.join(benchRoot(), "node_modules"), nodeModulesLink, "dir");
    }
  }
  writeCheckScript(workspaceDir, task, maxFixRounds, noFix, krivV1);

  const meta = {
    taskId: task.config.id,
    language: task.language,
    krivV1,
    preparedAt: new Date().toISOString(),
    maxFixRounds,
    noFix,
  };
  writeFileSync(
    path.join(workspaceDir, ".bench", "meta.json"),
    JSON.stringify(meta, null, 2) + "\n",
    "utf8",
  );
  return workspaceDir;
}

// Effective v1 mode for a Kriv check. The explicit option wins; otherwise the
// task and the workspace meta are read-only fallbacks for old workspaces and
// direct callers.
export function resolveKrivV1Mode(
  task: Task,
  workspaceDir: string,
  explicit?: boolean,
): boolean {
  if (task.language !== "kriv") return false;
  if (explicit !== undefined) return explicit;
  if (task.krivV1 === true) return true;
  const metaPath = path.join(workspaceDir, ".bench", "meta.json");
  if (!existsSync(metaPath)) return false;
  try {
    const meta = JSON.parse(readFileSync(metaPath, "utf8")) as { krivV1?: unknown };
    return meta.krivV1 === true;
  } catch {
    return false;
  }
}

export function restoreTests(task: Task, workspaceDir: string): boolean {
  const canonicalTests = path.join(taskSourceRoot(task), "tests");
  const workspaceTests = path.join(workspaceDir, "tests");
  const before = existsSync(workspaceTests) ? hashTree(workspaceTests) : "";
  const after = hashTree(canonicalTests);
  rmSync(workspaceTests, { recursive: true, force: true });
  cpSync(canonicalTests, workspaceTests, { recursive: true, force: true });
  return before !== after;
}
