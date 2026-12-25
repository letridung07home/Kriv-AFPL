// Change routes: ordered check steps and each route's required check set.
// check.mjs reads CHECK_STEPS and ROUTES to run the full set or one route;
// verify.mjs checks that route and step data is complete.
// No npm dependencies.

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
    id: "spec-v1",
    label: "v1 spec, catalog, generated tables, and reference checks",
    cmd: "node",
    args: ["kriv/spec/v1/verify.mjs"],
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
    id: "validate-dev-kriv-v1",
    label: "Validate dev tasks (Kriv v1)",
    cmd: "node",
    args: ["cli.ts", "validate", "--suite", "dev", "--lang", "kriv", "--kriv-v1"],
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
    id: "validate-heldout-kriv-v1",
    label: "Validate heldout tasks (Kriv v1)",
    cmd: "node",
    args: ["cli.ts", "validate", "--suite", "heldout", "--lang", "kriv", "--kriv-v1"],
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
  {
    id: "validate-heldout-v2-kriv-v1",
    label: "Validate held-out v2 tasks (Kriv v1)",
    cmd: "node",
    args: ["cli.ts", "validate", "--suite", "heldout-v2", "--lang", "kriv", "--kriv-v1"],
    cwd: "bench",
  },
];

const ALL_CHECKS = CHECK_STEPS.map((step) => step.id);

// Ordered change routes. check.mjs runs the step ids in each route's checks
// list; verify.mjs checks that ids, labels, and check ids are complete.
export const ROUTES = [
  {
    id: "safe-fix",
    change: "Safe fix (`state: fix`)",
    checks: ["whitespace", "rust-tests", "release-build", "spec"],
  },
  {
    id: "no-fix",
    change: "No-fix diagnostic (`state: no-fix`)",
    checks: ["whitespace", "rust-tests", "release-build", "spec"],
  },
  {
    id: "v1-feature",
    change: "v1 language feature (new v1 files)",
    checks: [
      "whitespace",
      "rust-tests",
      "release-build",
      "spec",
      "spec-v1",
      "validate-dev-kriv-v1",
    ],
  },
  {
    id: "docs",
    change: "Docs or progress update",
    checks: ["whitespace", "spec"],
  },
  {
    id: "benchmark",
    change: "Benchmark run, report, or task files",
    // Benchmark changes run the full set, as ci.yml does.
    checks: [...ALL_CHECKS],
  },
  {
    id: "harness",
    change: "Harness, check, or CI workflow files",
    checks: [...ALL_CHECKS],
  },
  {
    id: "archive",
    change: "Archive an old plan",
    checks: ["whitespace", "spec"],
  },
];

export function getRoute(id) {
  return ROUTES.find((route) => route.id === id);
}
