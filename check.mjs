#!/usr/bin/env node
// One local check command for Kriv-AFPL. Run from anywhere:
//   node check.mjs          run every required check
//   node check.mjs <route>  run the checks for one change route
// Routes and check steps come from docs/development/routes.mjs. It checks the
// required tools for the selected steps, then runs them in order and stops at
// the first failure. It does not run the hosted-model dev or held-out
// benchmarks.

import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";
import { CHECK_STEPS, ROUTES, getRoute } from "./docs/development/routes.mjs";

const ROOT = import.meta.dirname;
const BENCH = path.join(ROOT, "bench");
const WIN = process.platform === "win32";
const NODE = process.execPath;

const args = process.argv.slice(2);
if (args.length > 1) {
  console.error("Usage: node check.mjs [route]");
  console.error(`Routes: ${ROUTES.map((entry) => entry.id).join(", ")}`);
  process.exit(2);
}
const route = args.length === 1 ? getRoute(args[0]) : null;
if (args.length === 1 && !route) {
  console.error(`Unknown route: ${args[0]}.`);
  console.error(`Routes: ${ROUTES.map((entry) => entry.id).join(", ")}.`);
  console.error("Run `node check.mjs` for the full check set, or `node check.mjs <route>` for one route.");
  process.exit(2);
}
const selectedIds = new Set(route ? route.checks : CHECK_STEPS.map((step) => step.id));
const selectedSteps = CHECK_STEPS.filter((step) => selectedIds.has(step.id));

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
// Tool needs by step command: cargo needs Rust and the C compiler, git and
// npm need themselves, and node steps need no other tool. Unknown commands
// stop here so a new step cannot skip the tool check.
const toolNames = new Set();
for (const step of selectedSteps) {
  if (step.cmd === "cargo") {
    toolNames.add("cargo");
    toolNames.add("rustc");
    toolNames.add("cc");
  } else if (step.cmd === "git" || step.cmd === "npm") {
    toolNames.add(step.cmd);
  } else if (step.cmd !== "node") {
    console.error(`check.mjs: no tool rule for step command "${step.cmd}" (${step.id}).`);
    process.exit(1);
  }
}
const missing = ["git", "cargo", "rustc", "npm", "cc"].filter(
  (name) => toolNames.has(name) && !hasTool(name === "cc" ? cc : name),
);
if (missing.length > 0) {
  const labels = missing.map((name) => (name === "cc" ? `C compiler (${cc})` : name));
  console.error(`Missing required tools: ${labels.join(", ")}.`);
  console.error("Install them (or set KRIV_CC to your C compiler) and run `node check.mjs` again.");
  console.error("Individual checks and their commands are in docs/progress/context.md#commands.");
  process.exit(1);
}

const tscBin = path.join(BENCH, "node_modules", "typescript", "bin", "tsc");
const typesBin = path.join(BENCH, "node_modules", "@types", "node");
const steps = [];
let checkedBenchDeps = false;
for (const step of selectedSteps) {
  if (step.cwd === "bench" && !checkedBenchDeps) {
    checkedBenchDeps = true;
    if (!existsSync(tscBin) || !existsSync(typesBin)) {
      steps.push({
        label: "Install benchmark dependencies (bench/node_modules is missing)",
        cmd: "npm",
        args: ["ci"],
        cwd: BENCH,
      });
    }
  }
  steps.push({
    label: step.label,
    cmd: step.cmd === "node" ? NODE : step.cmd,
    args: step.args,
    cwd: step.cwd ? path.join(ROOT, step.cwd) : undefined,
  });
}

if (route) console.log(`\nRoute: ${route.id} — ${route.change}`);

for (const [index, step] of steps.entries()) {
  const where = step.cwd ? `  (in ${path.relative(ROOT, step.cwd)})` : "";
  const shownCmd = step.cmd === NODE ? "node" : step.cmd;
  console.log(`\n== [${index + 1}/${steps.length}] ${step.label}`);
  console.log(`   $ ${shownCmd} ${step.args.join(" ")}${where}`);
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
