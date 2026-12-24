// Change routes: one owner for every change type's owner docs, guide links,
// checklist section, and required checks. check.mjs reads CHECK_STEPS and
// ROUTES to run the full set or one route; verify.mjs checks the generated
// blocks in AGENTS.md and docs/development/checklists.md against this module.
// Run `node docs/development/routes.mjs --write` after editing this file.
// No npm dependencies.

import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

const ROOT = path.resolve(import.meta.dirname, "..", "..");

export const AGENTS_BLOCK = {
  start: "<!-- change-routes:start -->",
  end: "<!-- change-routes:end -->",
};
export const CHECKLIST_BLOCK = {
  start: "<!-- check-routes:start -->",
  end: "<!-- check-routes:end -->",
};

// Ordered check steps. check.mjs runs the step with cmd, args, and cwd; the
// generated check matrix shows the same command.
export const CHECK_STEPS = [
  {
    id: "whitespace",
    label: "Whitespace check",
    cmd: "git",
    args: ["diff", "HEAD", "--check"],
  },
  {
    id: "rust-tests",
    label: "Rust workspace tests",
    cmd: "cargo",
    args: ["test", "--workspace", "--manifest-path", "kriv/Cargo.toml", "--offline"],
  },
  {
    id: "release-build",
    label: "Release compiler build",
    cmd: "cargo",
    args: ["build", "--release", "--offline", "--manifest-path", "kriv/Cargo.toml"],
  },
  {
    id: "spec",
    label: "Spec, fixture, doc, count, link, anchor, and agent-doc checks",
    cmd: "node",
    args: ["kriv/spec/verify.mjs"],
  },
  {
    id: "bench-tests",
    label: "Harness unit tests",
    cmd: "npm",
    args: ["test"],
    cwd: "bench",
  },
  {
    id: "bench-typecheck",
    label: "Harness type check",
    cmd: "npm",
    args: ["run", "typecheck"],
    cwd: "bench",
  },
  {
    id: "validate-dev-typescript",
    label: "Validate dev tasks (TypeScript)",
    cmd: "node",
    args: ["cli.ts", "validate", "--suite", "dev"],
    cwd: "bench",
  },
  {
    id: "validate-dev-kriv",
    label: "Validate dev tasks (Kriv)",
    cmd: "node",
    args: ["cli.ts", "validate", "--suite", "dev", "--lang", "kriv"],
    cwd: "bench",
  },
  {
    id: "validate-heldout-typescript",
    label: "Validate heldout tasks (TypeScript)",
    cmd: "node",
    args: ["cli.ts", "validate", "--suite", "heldout"],
    cwd: "bench",
  },
  {
    id: "validate-heldout-kriv",
    label: "Validate heldout tasks (Kriv)",
    cmd: "node",
    args: ["cli.ts", "validate", "--suite", "heldout", "--lang", "kriv"],
    cwd: "bench",
  },
  {
    id: "validate-heldout-v2-typescript",
    label: "Validate held-out v2 tasks (TypeScript)",
    cmd: "node",
    args: ["cli.ts", "validate", "--suite", "heldout-v2"],
    cwd: "bench",
  },
  {
    id: "validate-heldout-v2-kriv",
    label: "Validate held-out v2 tasks (Kriv)",
    cmd: "node",
    args: ["cli.ts", "validate", "--suite", "heldout-v2", "--lang", "kriv"],
    cwd: "bench",
  },
];

const ALL_CHECKS = CHECK_STEPS.map((step) => step.id);

// Ordered change routes. ownerDocs and guide are [label, repo-relative href]
// pairs. checklist is the section letter and heading title in checklists.md,
// or null when the route has no checklist section.
export const ROUTES = [
  {
    id: "safe-fix",
    change: "Safe fix (`state: fix`)",
    ownerDocs: [
      ["context", "docs/progress/context.md"],
      ["patch-plan", "docs/progress/patch-plan.md"],
      ["repairs README", "kriv/spec/repairs/README.md"],
    ],
    guide: [
      ["workflow steps 1-4", "docs/development/workflow.md#1-pick-one-target"],
      ["checklist A", "docs/development/checklists.md#a-safe-fix-class-state-fix"],
      ["templates", "docs/development/templates.md"],
    ],
    checklist: { letter: "A", title: "Safe fix class (`state: fix`)" },
    checks: ["whitespace", "rust-tests", "release-build", "spec"],
  },
  {
    id: "no-fix",
    change: "No-fix diagnostic (`state: no-fix`)",
    ownerDocs: [
      ["context", "docs/progress/context.md"],
      ["patch-plan", "docs/progress/patch-plan.md"],
    ],
    guide: [
      ["workflow steps 1-4", "docs/development/workflow.md#1-pick-one-target"],
      ["checklist B", "docs/development/checklists.md#b-no-fix-diagnostic-state-no-fix"],
      ["templates", "docs/development/templates.md#diagnostic-experiment-row"],
    ],
    checklist: { letter: "B", title: "No-fix diagnostic (`state: no-fix`)" },
    checks: ["whitespace", "rust-tests", "release-build", "spec"],
  },
  {
    id: "v1-feature",
    change: "v1 language feature (new v1 files)",
    ownerDocs: [
      ["context", "docs/progress/context.md"],
      ["patch-plan", "docs/progress/patch-plan.md"],
      ["spec README", "kriv/spec/README.md"],
    ],
    guide: [
      ["workflow steps 1-4", "docs/development/workflow.md#1-pick-one-target"],
      ["checklist F", "docs/development/checklists.md#f-v1-language-feature"],
      ["templates", "docs/development/templates.md"],
    ],
    checklist: { letter: "F", title: "v1 language feature" },
    checks: ["whitespace", "rust-tests", "release-build", "spec"],
  },
  {
    id: "docs",
    change: "Docs or progress update",
    ownerDocs: [
      ["progress README", "docs/progress/README.md"],
      ["development README", "docs/development/README.md"],
      ["glossary", "GLOSSARY.md"],
    ],
    guide: [
      ["workflow step 2", "docs/development/workflow.md#2-scope-the-change"],
      ["checklist C", "docs/development/checklists.md#c-docs-only-change"],
      ["templates", "docs/development/templates.md#progress-log-entry"],
    ],
    checklist: { letter: "C", title: "Docs-only change" },
    checks: ["whitespace", "spec"],
  },
  {
    id: "benchmark",
    change: "Benchmark run, report, or task files",
    ownerDocs: [
      ["benchmark setting", "docs/progress/context.md#benchmark-setting"],
      ["bench README", "bench/README.md"],
      ["results README", "bench/results/README.md"],
    ],
    guide: [
      ["workflow step 4", "docs/development/workflow.md#4-run-and-judge-the-dev-set"],
      ["checklist D", "docs/development/checklists.md#d-benchmark-or-report-change"],
      ["templates", "docs/development/templates.md#benchmark-naming"],
    ],
    checklist: { letter: "D", title: "Benchmark or report change" },
    // Benchmark and harness changes run the full set, as ci.yml does.
    checks: [...ALL_CHECKS],
  },
  {
    id: "harness",
    change: "Harness, check, or CI workflow files",
    ownerDocs: [
      ["bench README", "bench/README.md"],
      ["context commands", "docs/progress/context.md#commands"],
      ["spec README", "kriv/spec/README.md"],
    ],
    guide: [
      ["workflow step 3", "docs/development/workflow.md#3-implement"],
      ["when to run which check", "docs/development/checklists.md#when-to-run-which-check"],
      ["ready to ship", "docs/development/checklists.md#ready-to-ship"],
    ],
    checklist: null,
    checks: [...ALL_CHECKS],
  },
  {
    id: "archive",
    change: "Archive an old plan",
    ownerDocs: [["archive README", "docs/archive/plans/README.md"]],
    guide: [["checklist E", "docs/development/checklists.md#e-archive-an-old-plan"]],
    checklist: { letter: "E", title: "Archive an old plan" },
    checks: ["whitespace", "spec"],
  },
];

export function getRoute(id) {
  return ROUTES.find((route) => route.id === id);
}

// GitHub-style heading slug, shared with verify.mjs.
export function slugifyHeading(text) {
  return text
    .trim()
    .toLowerCase()
    .replaceAll("`", "")
    .replace(/[^\p{L}\p{N}\s_-]/gu, "")
    .replace(/\s+/g, "-");
}

export function checklistAnchor(route) {
  return slugifyHeading(`${route.checklist.letter}. ${route.checklist.title}`);
}

function renderLinks(links) {
  return links.map(([label, href]) => `[${label}](${href})`).join(" · ");
}

export function renderAgentsRoutes() {
  const lines = [
    "| Change | Owner docs (facts and rules) | Guide and templates |",
    "| --- | --- | --- |",
  ];
  for (const route of ROUTES) {
    lines.push(`| ${route.change} | ${renderLinks(route.ownerDocs)} | ${renderLinks(route.guide)} |`);
  }
  lines.push("");
  const ids = ROUTES.map((route) => `\`${route.id}\``).join(", ");
  lines.push(`Run one route's checks with \`node check.mjs <route>\`: ${ids}. Run \`node check.mjs\` for the full set.`);
  return lines.join("\n");
}

function stepCommand(step) {
  const command = [step.cmd, ...step.args].join(" ");
  return `\`${step.cwd ? `cd ${step.cwd} && ` : ""}${command}\``;
}

export function renderChecklistMatrix() {
  const byId = new Map(CHECK_STEPS.map((step) => [step.id, step]));
  const lines = [
    "| Change | Required checks |",
    "| --- | --- |",
  ];
  for (const route of ROUTES) {
    const checks = route.checks
      .map((id) => {
        const step = byId.get(id);
        return step ? stepCommand(step) : `missing check step \`${id}\``;
      })
      .join("; ");
    lines.push(`| ${route.change} · \`${route.id}\` | ${checks} |`);
  }
  return lines.join("\n");
}

export function extractBlock(text, block) {
  const start = text.indexOf(block.start);
  const end = text.indexOf(block.end);
  if (start < 0 || end < 0 || end < start) return null;
  return text.slice(start + block.start.length, end).trim();
}

function writeBlock(text, block, inner) {
  const start = text.indexOf(block.start);
  const end = text.indexOf(block.end);
  if (start < 0 || end < 0 || end < start) {
    throw new Error(`missing block markers ${block.start} ... ${block.end}`);
  }
  return text.slice(0, start + block.start.length) + "\n" + inner + "\n" + text.slice(end);
}

const isMain =
  process.argv[1] !== undefined && path.resolve(process.argv[1]) === import.meta.filename;

if (isMain) {
  if (!process.argv.includes("--write")) {
    console.error("Usage: node docs/development/routes.mjs --write");
    console.error(`Routes: ${ROUTES.map((route) => route.id).join(", ")}`);
    process.exit(2);
  }
  const targets = [
    { file: path.join(ROOT, "AGENTS.md"), block: AGENTS_BLOCK, render: renderAgentsRoutes },
    {
      file: path.join(ROOT, "docs", "development", "checklists.md"),
      block: CHECKLIST_BLOCK,
      render: renderChecklistMatrix,
    },
  ];
  for (const target of targets) {
    const text = readFileSync(target.file, "utf8").replace(/\r\n/g, "\n");
    const next = writeBlock(text, target.block, target.render());
    if (next !== text) writeFileSync(target.file, next);
    console.log(`${next === text ? "unchanged" : "updated"} ${path.relative(ROOT, target.file)}`);
  }
}
