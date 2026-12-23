// Shared spec-source reader. Loads and parses the spec sources once and
// computes the counts ledger. Used by kriv/compiler/tools/gen_tables.mjs
// (writes the generated files) and kriv/spec/verify.mjs (checks the repo).
// No npm dependencies.

import { readFileSync, readdirSync, statSync } from "node:fs";
import path from "node:path";

export const TOKEN_BUDGET = 2000;
export const CHARS_PER_TOKEN = 3.4;

export function formatInt(n) {
  return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ",");
}

export function readText(p) {
  return readFileSync(p, "utf8").replace(/\r\n/g, "\n");
}

// Split one markdown table row into trimmed cells. `\|` is a literal pipe
// inside a cell, not a column divider.
export function splitTableRow(line) {
  return line
    .replaceAll("\\|", "\u0000")
    .split("|")
    .slice(1, -1)
    .map((c) => c.trim().replaceAll("\u0000", "|"));
}

function parseCatalog(text) {
  const catalog = new Map();
  const problems = [];
  for (const line of text.split("\n")) {
    const m = line.match(/^\|\s*(KRV-[ERT]\d{3})\s*\|/);
    if (!m) continue;
    const code = m[1];
    if (catalog.has(code)) problems.push(`duplicate catalog definition for ${code}`);
    const cells = splitTableRow(line);
    if (cells.length !== 5) {
      problems.push(`${code}: expected 5 table cells, got ${cells.length}`);
      continue;
    }
    const state = cells[3];
    const rule = cells[4];
    if (state !== "fix" && state !== "no-fix") {
      problems.push(`${code}: bad state '${state}'`);
      continue;
    }
    if (rule.length === 0) problems.push(`${code}: empty fix rule or reason`);
    // Catalog rows keep the rendered message template: no outer backticks and
    // real pipes instead of markdown-escaped `\|`.
    const template = cells[1].replace(/^`(.*)`$/, "$1").replaceAll("\\|", "|");
    catalog.set(code, { code, state, rule, needed: cells[2], template });
  }
  return { catalog, problems };
}

function parseStdlib(text) {
  const signatures = [];
  const problems = [];
  for (const line of text.split("\n")) {
    if (!line.startsWith("- `")) continue;
    const m = line.match(/^- `([^`]+)` — (.+)$/);
    if (!m) {
      problems.push(`malformed signature line: ${line.slice(0, 60)}`);
      continue;
    }
    signatures.push({ sig: m[1], rule: m[2] });
  }
  return { signatures, problems };
}

function listDirs(dir, allowMissing) {
  try {
    return readdirSync(dir)
      .filter((name) => statSync(path.join(dir, name)).isDirectory())
      .sort();
  } catch (err) {
    if (allowMissing && err && (err.code === "ENOENT" || err.code === "ENOTDIR")) return [];
    throw err;
  }
}

function catalogCounts(catalog) {
  const codes = [...catalog.values()];
  const compile = codes.filter((c) => c.code.startsWith("KRV-E"));
  return {
    codes: codes.length,
    compile: compile.length,
    fix: compile.filter((c) => c.state === "fix").length,
    noFix: compile.filter((c) => c.state === "no-fix").length,
    runtime: codes.filter((c) => c.code.startsWith("KRV-R")).length,
    test: codes.filter((c) => c.code.startsWith("KRV-T")).length,
  };
}

// Read the spec sources under <langDir>/spec and count the benchmark task sets.
// Does not read reference-tokens.json; buildLedger validates it on each call.
// With allowMissingDirs, missing fixture or task directories count as empty
// instead of throwing, so callers can report them as check failures.
export function loadSpecSources(langDir, { allowMissingDirs = false } = {}) {
  const specDir = path.join(langDir, "spec");
  const root = path.resolve(langDir, "..");
  const errorsText = readText(path.join(specDir, "errors.md"));
  const { catalog, problems: catalogProblems } = parseCatalog(errorsText);
  const stdlibText = readText(path.join(specDir, "stdlib.md"));
  const { signatures, problems: stdlibProblems } = parseStdlib(stdlibText);
  const reference = readText(path.join(specDir, "reference.md"));
  return {
    specDir,
    errorsText,
    catalog,
    catalogProblems,
    stdlibText,
    signatures,
    stdlibProblems,
    reference: {
      text: reference,
      length: reference.length,
      words: reference.split(/\s+/).filter(Boolean).length,
      estimatedTokens: Math.ceil(reference.length / CHARS_PER_TOKEN),
    },
    fixtures: listDirs(path.join(specDir, "repairs"), allowMissingDirs),
    tasks: {
      dev: listDirs(path.join(root, "bench", "tasks", "dev"), allowMissingDirs).length,
      heldout: listDirs(path.join(root, "bench", "tasks", "heldout"), allowMissingDirs).length,
    },
    counts: catalogCounts(catalog),
  };
}

function positiveInt(measurements, key) {
  const value = measurements[key];
  if (!Number.isInteger(value) || value <= 0) {
    throw new Error(`reference-tokens.json: ${key} must be a positive integer`);
  }
  return value;
}

// One ledger calculation for gen_tables.mjs (writes counts.md) and
// verify.mjs (checks counts.md). Rows are [label, value] pairs.
export function buildLedger(sources) {
  let measurements;
  try {
    measurements = JSON.parse(readText(path.join(sources.specDir, "reference-tokens.json")));
  } catch (err) {
    throw new Error(`reference-tokens.json: ${err instanceof Error ? err.message : String(err)}`);
  }
  if (measurements === null || typeof measurements !== "object" || Array.isArray(measurements)) {
    throw new Error("reference-tokens.json: expected a JSON object");
  }
  const measuredCl = positiveInt(measurements, "cl100k_base");
  const measuredO = positiveInt(measurements, "o200k_base");
  const { counts, reference, fixtures, signatures, tasks } = sources;
  const fixShare = ((counts.fix / counts.compile) * 100).toFixed(1);
  return [
    ["Error codes", String(counts.codes)],
    ["Compile codes", `${counts.compile} (${counts.fix} \`fix\`, ${counts.noFix} \`no-fix\` with reasons)`],
    ["Runtime codes", String(counts.runtime)],
    ["Test codes", String(counts.test)],
    ["Fix share of compile codes", `${counts.fix} of ${counts.compile} (${fixShare}%)`],
    ["Repair fixtures", String(fixtures.length)],
    ["Stdlib signatures", String(signatures.length)],
    ["Reference characters", formatInt(reference.length)],
    ["Reference words", formatInt(reference.words)],
    ["CI token gate", `\`ceil(chars / ${CHARS_PER_TOKEN})\` = ${formatInt(reference.estimatedTokens)} ≤ ${formatInt(TOKEN_BUDGET)} budget`],
    ["Measured \`cl100k_base\` tokens", formatInt(measuredCl)],
    ["Measured \`o200k_base\` tokens", formatInt(measuredO)],
    ["Dev tasks", String(tasks.dev)],
    ["Held-out tasks", String(tasks.heldout)],
  ];
}
