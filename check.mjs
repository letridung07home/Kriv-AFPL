#!/usr/bin/env node
// One local check command for Kriv-AFPL. Run from anywhere:
//   node check.mjs
// It checks the required tools, then runs every required repository check in
// order and stops at the first failure. It does not run the hosted-model dev
// or held-out benchmarks.

import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";

const ROOT = import.meta.dirname;
const BENCH = path.join(ROOT, "bench");
const WIN = process.platform === "win32";
const NODE = process.execPath;

function shown(cmd) {
  return cmd === NODE ? "node" : cmd;
}

function hasTool(name) {
  const res = spawnSync(name, ["--version"], { stdio: "ignore", shell: WIN });
  return !res.error && res.status === 0;
}

const nodeMajor = Number(process.versions.node.split(".")[0]);
if (nodeMajor < 24) {
  console.error(`Node.js 24 or newer is required; found ${process.version}.`);
  process.exit(1);
}

const cc = process.env.KRIV_CC?.trim() || "cc";
const required = [
  ["git", "git"],
  ["cargo", "cargo"],
  ["rustc", "rustc"],
  ["npm", "npm"],
  [cc, `C compiler (${cc})`],
];
const missing = required.filter(([cmd]) => !hasTool(cmd)).map(([, label]) => label);
if (missing.length > 0) {
  console.error(`Missing required tools: ${missing.join(", ")}.`);
  console.error("Install them (or set KRIV_CC to your C compiler) and run `node check.mjs` again.");
  console.error("Individual checks and their commands are in docs/progress/context.md#commands.");
  process.exit(1);
}

const tscBin = path.join(BENCH, "node_modules", "typescript", "bin", "tsc");
const typesBin = path.join(BENCH, "node_modules", "@types", "node");
const steps = [
  { label: "Whitespace check", cmd: "git", args: ["diff", "HEAD", "--check"] },
  {
    label: "Rust workspace tests",
    cmd: "cargo",
    args: ["test", "--workspace", "--manifest-path", "kriv/Cargo.toml", "--offline"],
  },
  {
    label: "Release compiler build",
    cmd: "cargo",
    args: ["build", "--release", "--offline", "--manifest-path", "kriv/Cargo.toml"],
  },
  {
    label: "Spec, fixture, doc, count, link, anchor, and agent-doc checks",
    cmd: NODE,
    args: ["kriv/spec/verify.mjs"],
  },
];
if (!existsSync(tscBin) || !existsSync(typesBin)) {
  steps.push({
    label: "Install benchmark dependencies (bench/node_modules is missing)",
    cmd: "npm",
    args: ["ci"],
    cwd: BENCH,
  });
}
steps.push(
  { label: "Harness unit tests", cmd: "npm", args: ["test"], cwd: BENCH },
  { label: "Harness type check", cmd: "npm", args: ["run", "typecheck"], cwd: BENCH },
);
for (const suite of ["dev", "heldout"]) {
  for (const [lang, label] of [["typescript", "TypeScript"], ["kriv", "Kriv"]]) {
    const args = ["cli.ts", "validate", "--suite", suite];
    if (lang === "kriv") args.push("--lang", "kriv");
    steps.push({ label: `Validate ${suite} tasks (${label})`, cmd: NODE, args, cwd: BENCH });
  }
}

for (const [index, step] of steps.entries()) {
  const where = step.cwd ? `  (in ${path.relative(ROOT, step.cwd)})` : "";
  console.log(`\n== [${index + 1}/${steps.length}] ${step.label}`);
  console.log(`   $ ${shown(step.cmd)} ${step.args.join(" ")}${where}`);
  const res = spawnSync(step.cmd, step.args, {
    cwd: step.cwd ?? ROOT,
    stdio: "inherit",
    shell: WIN,
  });
  if (res.error) {
    console.error(`\nFAILED: step ${index + 1}/${steps.length} (${step.label}) could not run: ${res.error.message}`);
    process.exit(1);
  }
  if (res.status !== 0) {
    const code = res.status ?? 1;
    console.error(`\nFAILED: step ${index + 1}/${steps.length} (${step.label}) exited with code ${code}.`);
    process.exit(code);
  }
}

console.log(`\nAll ${steps.length} checks passed.`);
