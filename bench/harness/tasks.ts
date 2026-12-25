import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import path from "node:path";
import type { Language, Task, TaskConfig } from "./types.ts";

export const DEFAULT_MAX_FIX_ROUNDS = 4;

export function benchRoot(): string {
  return path.resolve(import.meta.dirname, "..");
}

export function suiteDir(suite: string): string {
  return path.join(benchRoot(), "tasks", suite);
}

export function listSuites(): string[] {
  const dir = path.join(benchRoot(), "tasks");
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .filter((name) => statSync(path.join(dir, name)).isDirectory())
    .sort();
}

export function parseLanguage(raw: string | undefined): Language {
  if (raw === undefined || raw === "" || raw === "typescript") return "typescript";
  if (raw === "kriv") return "kriv";
  throw new Error(`Unknown language "${raw}". Use "typescript" or "kriv".`);
}

export function loadTask(
  taskDir: string,
  language: Language = "typescript",
  krivV1 = false,
): Task {
  const configPath = path.join(taskDir, "task.json");
  if (!existsSync(configPath)) {
    throw new Error(`Missing task.json in ${taskDir}`);
  }
  const config = JSON.parse(readFileSync(configPath, "utf8")) as TaskConfig;
  if (!config.id || !config.title || !Array.isArray(config.needs)) {
    throw new Error(`Invalid task.json in ${taskDir}`);
  }
  const specPath = language === "kriv"
    ? path.join(taskDir, "kriv", "spec.md")
    : path.join(taskDir, "spec.md");
  const spec = existsSync(specPath) ? readFileSync(specPath, "utf8") : "";
  return { config, dir: taskDir, spec, language, krivV1: language === "kriv" && krivV1 };
}

export function loadSuite(
  suite: string,
  language: Language = "typescript",
  krivV1 = false,
): Task[] {
  const dir = suiteDir(suite);
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .map((name) => path.join(dir, name))
    .filter((p) => statSync(p).isDirectory())
    .sort()
    .map((p) => loadTask(p, language, krivV1));
}

export function findTask(
  suite: string,
  id: string,
  language: Language = "typescript",
  krivV1 = false,
): Task {
  const dir = path.join(suiteDir(suite), id);
  if (!existsSync(dir)) {
    throw new Error(`Task ${id} not found in suite ${suite}`);
  }
  return loadTask(dir, language, krivV1);
}

export function selectTasks(
  suite: string,
  ids: string[],
  language: Language = "typescript",
  krivV1 = false,
): Task[] {
  const all = loadSuite(suite, language, krivV1);
  if (ids.length === 0) return all;
  const byId = new Map(all.map((t) => [t.config.id, t]));
  return ids.map((id) => {
    const task = byId.get(id);
    if (!task) throw new Error(`Task ${id} not found in suite ${suite}`);
    return task;
  });
}

export function listFiles(dir: string): string[] {
  if (!existsSync(dir)) return [];
  const out: string[] = [];
  for (const entry of readdirSync(dir)) {
    const p = path.join(dir, entry);
    const st = statSync(p);
    if (st.isDirectory()) out.push(...listFiles(p));
    else if (st.isFile()) out.push(p);
  }
  return out.sort();
}

export function toPosix(p: string): string {
  return p.split(path.sep).join("/");
}
