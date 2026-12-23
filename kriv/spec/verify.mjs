#!/usr/bin/env node
// M1 spec checks. Run from anywhere: node kriv/spec/verify.mjs
// No npm dependencies; spec parsing, repair fixture rules, and the counts
// ledger come from spec_sources.mjs, and the change routes come from
// docs/development/routes.mjs. Checks the reference budget, keyword list, error
// catalog, stdlib list, the bench reference copy, M0 error-class coverage, the
// broken/repair fixtures and their README table, the generated no-fix list,
// the generated counts ledger, doc links and anchors, doc reachability, and
// the generated route and check tables.

import { readdirSync, statSync, existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import path from "node:path";
import {
  CHARS_PER_TOKEN,
  TOKEN_BUDGET,
  buildLedger,
  formatInt,
  loadSpecSources,
  readText,
  splitTableRow,
} from "./spec_sources.mjs";
import {
  AGENTS_BLOCK,
  CHECK_STEPS,
  CHECKLIST_BLOCK,
  ROUTES,
  checklistAnchor,
  extractBlock,
  renderAgentsRoutes,
  renderChecklistMatrix,
  slugifyHeading,
} from "../../docs/development/routes.mjs";

const HERE = import.meta.dirname;
const LANG = path.resolve(HERE, "..");
const ROOT = path.resolve(LANG, "..");
// Missing fixture or task directories stay check failures, not import errors.
const SOURCES = loadSpecSources(LANG, { allowMissingDirs: true });
const REPAIRS = SOURCES.repairs;
const failures = [];
const checks = [];

function check(name, fn) {
  try {
    const note = fn();
    checks.push({ name, ok: true, note: note ?? "" });
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    checks.push({ name, ok: false, note: message });
    failures.push(`${name}: ${message}`);
  }
}

function assert(cond, message) {
  if (!cond) throw new Error(message);
}

function badTableRows(text, expectedCells) {
  const bad = [];
  for (const line of text.split("\n")) {
    if (!line.startsWith("|")) continue;
    const n = splitTableRow(line).length;
    if (n !== expectedCells) bad.push(`${n} cells: ${line.slice(0, 60)}`);
  }
  return bad;
}

// ---------------------------------------------------------------------------
// 1. Reference token budget
// ---------------------------------------------------------------------------

const REFERENCE = SOURCES.reference.text;
const estimatedTokens = SOURCES.reference.estimatedTokens;
const REFERENCE_WORDS = SOURCES.reference.words;

// Deterministic approximation used as the CI gate, from spec_sources.mjs. It is
// slightly conservative on English + code prose: ceil(chars / 3.4) is about
// 4% above the cl100k_base count on kriv/spec/reference.md. The measured
// cl100k_base and o200k_base counts are in reference-tokens.json; the counts
// ledger check reads and validates them below. Re-measure with a real
// tokenizer whenever reference.md changes.

check("reference budget: estimated tokens <= 2000", () => {
  assert(
    estimatedTokens <= TOKEN_BUDGET,
    `estimated ${estimatedTokens} tokens (${REFERENCE.length} chars / ${CHARS_PER_TOKEN}) exceeds ${TOKEN_BUDGET}`,
  );
  return `${estimatedTokens} tokens (chars/${CHARS_PER_TOKEN}), ${REFERENCE.length} chars`;
});

check("reference budget: <= 1500 words", () => {
  assert(REFERENCE_WORDS <= 1500, `${REFERENCE_WORDS} words exceeds 1500`);
  return `${REFERENCE_WORDS} words`;
});

// ---------------------------------------------------------------------------
// 2. Keywords
// ---------------------------------------------------------------------------

const EXPECTED_KEYWORDS = [
  "fn", "type", "import", "from", "test", "needs", "let", "if", "else", "for", "in",
  "break", "continue", "return", "fail", "match", "true", "false", "null", "and", "or",
  "not", "expect", "expect_fail",
];

check("keywords: single list, exact set, no duplicates", () => {
  const line = REFERENCE.split("\n").find((l) => l.startsWith("Keywords:"));
  assert(line, "no line starting with 'Keywords:' in reference.md");
  const found = [...line.matchAll(/`([^`]+)`/g)].map((m) => m[1]);
  const dupes = found.filter((k, i) => found.indexOf(k) !== i);
  assert(dupes.length === 0, `duplicate keywords: ${[...new Set(dupes)].join(", ")}`);
  const missing = EXPECTED_KEYWORDS.filter((k) => !found.includes(k));
  const extra = found.filter((k) => !EXPECTED_KEYWORDS.includes(k));
  assert(missing.length === 0, `missing keywords: ${missing.join(", ")}`);
  assert(extra.length === 0, `unexpected keywords: ${extra.join(", ")}`);
  return `${found.length} keywords`;
});

// ---------------------------------------------------------------------------
// 3. Error catalog
// ---------------------------------------------------------------------------

const ERRORS_TEXT = SOURCES.errorsText;
const CODE_RE = /KRV-[ERT]\d{3}/g;
const catalog = SOURCES.catalog;
const catalogProblems = SOURCES.catalogProblems;
const catalogCounts = SOURCES.counts;

check("error catalog: one definition per code, no unknown codes", () => {
  assert(catalogProblems.length === 0, catalogProblems.join("; "));
  const all = [...ERRORS_TEXT.matchAll(CODE_RE)].map((m) => m[0]);
  const unknown = [...new Set(all.filter((c) => !catalog.has(c)))];
  assert(unknown.length === 0, `codes used but not defined: ${unknown.join(", ")}`);
  const tableDefs = ERRORS_TEXT.split("\n").filter((line) => /^\|\s*KRV-[ERT]\d{3}\s*\|/.test(line)).length;
  assert(tableDefs === catalog.size, `${tableDefs} table definitions for ${catalog.size} codes`);
  const badRows = badTableRows(ERRORS_TEXT, 5);
  assert(badRows.length === 0, `markdown table rows without 5 cells: ${badRows.join(" | ")}`);
  const { compile: eCount, runtime: rCount, test: tCount } = catalogCounts;
  assert(eCount > 0 && rCount > 0 && tCount > 0, "catalog must define E, R and T codes");
  return `${catalog.size} codes (${eCount} compile, ${rCount} runtime, ${tCount} test)`;
});

check("error catalog: compile classes have fix or no-fix state", () => {
  const { compile, fix, noFix } = catalogCounts;
  assert(fix + noFix === compile, "unclassified compile code");
  return `${fix} fix, ${noFix} no-fix`;
});

check("error catalog: text example matches fixture 05", () => {
  const f05 = REPAIRS.byName.get("05-missing-capability");
  assert(f05, "fixture 05-missing-capability error.json is missing or invalid");
  const edit = f05.fix[0];
  const head = `${f05.code}  ${f05.file}:${f05.line}:${f05.column}  state: fix`;
  const fixLine = `fix:    ${edit.file}:${edit.line}:${edit.column}  replace \`${edit.old}\` with \`${edit.new}\``;
  assert(ERRORS_TEXT.includes(head), `errors.md example header missing: ${head}`);
  assert(ERRORS_TEXT.includes(fixLine), `errors.md example fix line missing: ${fixLine}`);
  assert(ERRORS_TEXT.includes(`found:  ${f05.found}`), "errors.md example found line differs from fixture 05");
  assert(ERRORS_TEXT.includes(`needed: ${f05.needed}`), "errors.md example needed line differs from fixture 05");
  return "header, found, needed and fix line match fixture 05";
});

check("reference: cited error codes exist in catalog", () => {
  const cited = [...new Set([...REFERENCE.matchAll(CODE_RE)].map((m) => m[0]))];
  const unknown = cited.filter((c) => !catalog.has(c));
  assert(unknown.length === 0, `codes cited in reference but not in catalog: ${unknown.join(", ")}`);
  return `${cited.length} codes cited`;
});

check("capabilities: reference order and catalog closed list agree", () => {
  const caps = ["console", "fs", "http", "net", "random", "time"];
  const line = REFERENCE.split("\n").find((l) => l.includes("closed ordered list"));
  assert(line, "capability list sentence not found");
  const pos = caps.map((c) => line.indexOf(`\`${c}\``));
  assert(pos.every((p) => p >= 0), "reference capability list is missing a capability");
  const sorted = [...pos].sort((a, b) => a - b);
  assert(pos.every((p, i) => p === sorted[i]), "reference capability list is not in canonical order");
  const row = catalog.get("KRV-E201");
  assert(row, "KRV-E201 missing");
  for (const c of caps) assert(row.needed.includes(c), `KRV-E201 needed text does not list ${c}`);
  return caps.join(", ");
});

// ---------------------------------------------------------------------------
// 4. Stdlib list
// ---------------------------------------------------------------------------

const STDLIB = SOURCES.stdlibText;
const SIGNATURES = SOURCES.signatures;
const stdlibProblems = SOURCES.stdlibProblems;

check("stdlib: signature lines have unique names and rules", () => {
  assert(stdlibProblems.length === 0, stdlibProblems.join("; "));
  assert(SIGNATURES.length >= 20, `only ${SIGNATURES.length} signature lines found`);
  const sigs = SIGNATURES.map((s) => s.sig);
  const dupes = sigs.filter((s, i) => sigs.indexOf(s) !== i);
  assert(dupes.length === 0, `duplicate signatures: ${[...new Set(dupes)].join(", ")}`);
  const names = SIGNATURES.map((s) => s.sig.split(/[ (]/)[0]);
  const dupNames = names.filter((n, i) => names.indexOf(n) !== i);
  assert(dupNames.length === 0, `duplicate signature names: ${[...new Set(dupNames)].join(", ")}`);
  return `${SIGNATURES.length} signatures`;
});

check("stdlib: stdlib.md has no unbudgeted code fences", () => {
  assert(!STDLIB.includes("```"), "stdlib.md must stay a one-line list");
  return "one-line list";
});

check("stdlib: error codes cited in stdlib exist", () => {
  const cited = [...new Set([...STDLIB.matchAll(CODE_RE)].map((m) => m[0]))];
  const unknown = cited.filter((c) => !catalog.has(c));
  assert(unknown.length === 0, `unknown codes: ${unknown.join(", ")}`);
  return `${cited.length} codes cited`;
});

const BENCH_REFERENCE = readText(path.join(ROOT, "bench", "reference", "kriv.md"));

check("reference: bench/reference/kriv.md body matches reference.md + stdlib.md", () => {
  const marker = "# Kriv v0 reference";
  const index = BENCH_REFERENCE.indexOf(marker);
  assert(index >= 0, `bench/reference/kriv.md is missing the '${marker}' heading`);
  const body = BENCH_REFERENCE.slice(index);
  const expected = `${REFERENCE.trimEnd()}\n\n${STDLIB.trimEnd()}\n`;
  assert(
    body === expected,
    "bench/reference/kriv.md body differs from kriv/spec/reference.md plus kriv/spec/stdlib.md (one blank line between them, final newline)",
  );
  return `${body.length} chars match reference.md + stdlib.md`;
});

// ---------------------------------------------------------------------------
// 5. M0 error classes
// ---------------------------------------------------------------------------

const M0_TEXT = readText(path.join(HERE, "m0-errors.md"));
const BASELINE = JSON.parse(readText(path.join(ROOT, "bench", "results", "m5", "baseline-typescript-hy4-flash-nothinking.json")));

check("reference: bench preamble starts before the spec body", () => {
  const marker = "# Kriv v0 reference";
  const index = BENCH_REFERENCE.indexOf(marker);
  assert(index >= 0, `bench/reference/kriv.md is missing the '${marker}' heading`);
  const preamble = BENCH_REFERENCE.slice(0, index);
  assert(preamble.startsWith("# Kriv reference (benchmark baseline)\n"), "bench/reference/kriv.md preamble heading changed");
  assert(preamble.includes("src/solution.kriv"), "bench/reference/kriv.md preamble must name src/solution.kriv");
  assert(preamble.trimEnd().length > 0, "bench/reference/kriv.md preamble is empty");
  return `${preamble.length} chars before the spec body`;
});

check("m0-errors: every baseline error class is listed with its cost", () => {
  const rows = new Map();
  for (const line of M0_TEXT.split("\n")) {
    const m = line.match(/^\|\s*`([^`]+)`\s*\|\s*([\d.]+)\s*\|/);
    if (m) rows.set(m[1], m[2]);
  }
  assert(BASELINE.meta.model === "hy4-flash", `baseline model is ${BASELINE.meta.model}, expected hy4-flash`);
  assert(BASELINE.meta.reasoningEffort === "none", `baseline reasoning effort is ${BASELINE.meta.reasoningEffort}, expected none`);
  const classes = BASELINE.metrics.errorClassCosts;
  assert(classes.length === 2, `baseline has ${classes.length} error classes, expected 2`);
  const problems = [];
  for (const entry of classes) {
    const expected = entry.roundsCost.toFixed(1);
    const got = rows.get(entry.errorClass);
    if (got === undefined) problems.push(`${entry.errorClass} missing`);
    else if (got !== expected) problems.push(`${entry.errorClass} cost ${got} != ${expected}`);
  }
  assert(problems.length === 0, problems.join("; "));
  return `${classes.length} classes match the hy4-flash no-thinking baseline JSON`;
});

check("m0-errors: cited Kriv codes exist in catalog", () => {
  const cited = [...new Set([...M0_TEXT.matchAll(CODE_RE)].map((m) => m[0]))];
  const unknown = cited.filter((c) => !catalog.has(c));
  assert(unknown.length === 0, `unknown codes: ${unknown.join(", ")}`);
  return `${cited.length} codes cited`;
});

check("m0-errors: table shape and summary counts match the rows", () => {
  const classCount = BASELINE.metrics.errorClassCosts.length;
  const tableLines = M0_TEXT.split("\n").filter((l) => l.startsWith("|")).length;
  const goneRows = M0_TEXT.split("\n").filter((l) => l.startsWith("|") && l.includes("**Gone.**")).length;
  const badRows = badTableRows(M0_TEXT, 5);
  assert(tableLines === classCount + 2, `expected ${classCount + 2} table lines (${classCount} classes + header + separator), got ${tableLines}`);
  assert(badRows.length === 0, `markdown table rows without 5 cells: ${badRows.join(" | ")}`);
  assert(goneRows === 0, `expected 0 rows marked Gone, got ${goneRows}`);
  assert(M0_TEXT.includes("`test:assertion`, 7.0 of 8 fix rounds = 87.5%"), "summary must cite the test:assertion cost");
  assert(M0_TEXT.includes("Design coverage beyond this run"), "summary must keep the design-coverage note");
  return `${classCount} rows, ${goneRows} gone, table shape ok`;
});

// ---------------------------------------------------------------------------
// 6. Repairs: broken programs with exact patches
// ---------------------------------------------------------------------------

check("repairs: fixtures are numbered 01..N in order", () => {
  assert(REPAIRS.problems.numbering.length === 0, REPAIRS.problems.numbering.join("; "));
  const dirs = REPAIRS.dirs;
  const last = String(dirs.length).padStart(2, "0");
  return `${dirs.length} fixtures numbered 01..${last}`;
});

check("repairs: each fixture has a valid error and patch that gives fixed/", () => {
  assert(REPAIRS.problems.fixture.length === 0, REPAIRS.problems.fixture.join("; "));
  return REPAIRS.notes.join(" ");
});

check("repairs: every fix class has at least one fixture", () => {
  assert(REPAIRS.problems.coverage.length === 0, REPAIRS.problems.coverage.join("; "));
  return `${REPAIRS.fixClasses} fix classes all covered`;
});

check("repairs: README table lists every fixture with its code", () => {
  assert(REPAIRS.problems.readme.length === 0, REPAIRS.problems.readme.join("; "));
  return `${REPAIRS.readmeRows} rows match the fixture directories and codes`;
});

// ---------------------------------------------------------------------------
// 6b. Visible no-fix list
// ---------------------------------------------------------------------------

const NOFIX_TEXT = readText(path.join(HERE, "no-fix.md"));

check("no-fix list: generated doc matches the catalog with reasons", () => {
  const rows = new Map();
  for (const line of NOFIX_TEXT.split("\n")) {
    const m = line.match(/^\|\s*`(KRV-E\d{3})`\s*\|/);
    if (!m) continue;
    const cells = splitTableRow(line);
    assert(cells.length === 3, `${m[1]}: expected 3 table cells, got ${cells.length}`);
    rows.set(m[1], cells);
  }
  const compile = [...catalog.values()].filter((c) => c.code.startsWith("KRV-E"));
  const noFix = compile.filter((c) => c.state === "no-fix");
  const fix = compile.filter((c) => c.state === "fix");
  const problems = [];
  for (const c of noFix) {
    const cells = rows.get(c.code);
    if (!cells) {
      problems.push(`${c.code} missing`);
      continue;
    }
    if (cells[2] !== c.rule) problems.push(`${c.code} reason differs from catalog`);
    const tpl = cells[1].replace(/^`(.*)`$/, "$1");
    const catTpl = c.template;
    if (tpl !== catTpl) problems.push(`${c.code} message template differs from catalog`);
  }
  for (const code of rows.keys()) {
    if (!noFix.some((c) => c.code === code)) problems.push(`${code} is not a no-fix compile code`);
  }
  assert(problems.length === 0, problems.join("; "));
  assert(
    NOFIX_TEXT.includes(`${fix.length} of ${compile.length} compile classes have a safe one-patch fix`),
    "summary line does not match the fix and no-fix counts",
  );
  assert(
    NOFIX_TEXT.includes(`${noFix.length} have no safe one-patch repair`),
    "summary line does not match the no-fix count",
  );
  assert(
    NOFIX_TEXT.includes("`kriv spec` prints the same list"),
    "summary must say kriv spec prints the list",
  );
  return `${noFix.length} no-fix of ${compile.length} compile classes, each with a reason`;
});

// ---------------------------------------------------------------------------
// 7. Counts ledger and docs: links, reachability, and the agent route
// ---------------------------------------------------------------------------

check("counts ledger: generated counts.md matches the live sources", () => {
  const countsText = readText(path.join(HERE, "counts.md"));
  assert(
    countsText.startsWith("# Kriv v0 counts (generated)"),
    "counts.md must start with its generated title",
  );
  assert(countsText.includes("Do not edit by hand."), "counts.md must say do not edit by hand");
  const rows = new Map();
  const problems = [];
  for (const line of countsText.split("\n")) {
    if (!line.startsWith("|")) continue;
    const cells = splitTableRow(line);
    if (cells.length !== 2) {
      problems.push(`expected 2 cells: ${line.slice(0, 60)}`);
      continue;
    }
    if (cells[0] === "Count" || /^-+$/.test(cells[0])) continue;
    if (rows.has(cells[0])) problems.push(`duplicate row: ${cells[0]}`);
    rows.set(cells[0], cells[1]);
  }
  const expected = buildLedger(SOURCES);
  for (const [label, value] of expected) {
    if (!rows.has(label)) problems.push(`${label} missing`);
    else if (rows.get(label) !== value) problems.push(`${label}: ${JSON.stringify(rows.get(label))} != ${JSON.stringify(value)}`);
  }
  for (const label of rows.keys()) {
    if (!expected.some(([l]) => l === label)) problems.push(`unexpected row: ${label}`);
  }
  assert(problems.length === 0, problems.join("; "));
  return `${expected.length} counts match the catalog, fixtures, stdlib, reference, token measurements, and task sets`;
});

// Frozen records keep their counts; the rule and file list live in
// docs/development/checklists.md#counts-and-generated-files.
function isFrozenDoc(rel, text) {
  if (rel === "docs/plan-visual.md" || rel === "docs/core-plan.md") return true;
  if (rel.startsWith("docs/archive/")) return true;
  if (rel === "docs/progress/progress-log.md" || rel === "docs/progress/dev-results.md") return true;
  if (rel.startsWith("bench/results/") && rel !== "bench/results/README.md") return true;
  return /^\*Historical\b/m.test(text);
}

function linksToDoc(text, rel, targetRel) {
  const abs = path.join(ROOT, rel);
  return markdownLinkTargets(text).some((target) => {
    if (/^(https?:|mailto:)/.test(target)) return false;
    const clean = target.split("#")[0];
    if (clean.length === 0) return false;
    const resolved = path.resolve(path.dirname(abs), clean);
    return path.relative(ROOT, resolved).split(path.sep).join("/") === targetRel;
  });
}

check("docs: living docs point to the counts ledger", () => {
  const docs = [
    "README.md",
    "AGENTS.md",
    "GLOSSARY.md",
    "kriv/spec/README.md",
    "kriv/spec/repairs/README.md",
    "bench/README.md",
    "docs/progress/README.md",
    "docs/progress/context.md",
    "docs/development/README.md",
    "docs/development/checklists.md",
  ];
  const missing = docs.filter((rel) => !linksToDoc(readText(path.join(ROOT, rel)), rel, "kriv/spec/counts.md"));
  assert(missing.length === 0, `living docs without a counts.md link: ${missing.join(", ")}`);
  return `${docs.length} living docs link to the counts ledger`;
});

check("docs: kriv/spec/README.md states the token budget", () => {
  const text = readText(path.join(ROOT, "kriv/spec/README.md"));
  const budget = `${formatInt(TOKEN_BUDGET)}-token budget`;
  assert(text.includes(budget), `kriv/spec/README.md must state the ${budget}`);
  return budget;
});

check("docs: living docs do not restate spec counts", () => {
  const patterns = [
    /\b\d[\d,]*\s+(?:(?:total\s+)?(?:error\s+)?codes|(?:compile|runtime|test|fix|no-fix)\s+(?:error\s+)?(?:codes|classes)|(?:repair\s+)?fixtures|broken\s+programs|(?:one-line\s+|stdlib\s+)?signatures)\b/i,
    /\b\d[\d,]*\s+(?:of|\/)\s+\d[\d,]*\s+compile\b/i,
    /\b\d[\d,]*\s+(?:`?(?:cl100k_base|o200k_base)`?\s+tokens|(?:≤|<=)\s*\d[\d,]*\s+budget)\b/i,
  ];
  const hits = [];
  let living = 0;
  for (const rel of repoDocFiles()) {
    if (rel === "kriv/spec/counts.md" || rel === "kriv/spec/no-fix.md") continue;
    const text = readText(path.join(ROOT, rel));
    if (isFrozenDoc(rel, text)) continue;
    living += 1;
    for (const [i, line] of text.split("\n").entries()) {
      if (patterns.some((re) => re.test(line))) hits.push(`${rel}:${i + 1}: ${line.trim().slice(0, 80)}`);
    }
  }
  assert(
    hits.length === 0,
    `link to kriv/spec/counts.md instead of restating a spec count: ${hits.join(" || ")}`,
  );
  return `${living} living docs have no copied spec counts`;
});

// Every repo markdown doc except benchmark task inputs (task specs are not
// repository docs, and their text can contain regex-like `](...)` pieces).
function repoDocFiles() {
  const skipDirs = new Set([".git", "node_modules", "target", "runs"]);
  const out = [];
  function walk(dir) {
    for (const entry of readdirSync(dir).sort()) {
      if (skipDirs.has(entry)) continue;
      const abs = path.join(dir, entry);
      const rel = path.relative(ROOT, abs).split(path.sep).join("/");
      if (rel === "bench/tasks" || rel.startsWith("bench/tasks/")) continue;
      if (statSync(abs).isDirectory()) walk(abs);
      else if (entry.endsWith(".md")) out.push(rel);
    }
  }
  walk(ROOT);
  return out;
}

// Link targets outside fenced code blocks, as written in markdown.
function markdownLinkTargets(text) {
  const prose = text.replace(/^(?:```|~~~)[^\n]*\n[\s\S]*?^(?:```|~~~)\s*$/gm, "");
  return [...prose.matchAll(/\]\(([^)\s]+)\)/g)].map((m) => m[1]);
}

check("docs: relative markdown links and anchors resolve", () => {
  const files = repoDocFiles();
  const broken = [];
  const headings = new Map();
  function headingsFor(abs) {
    if (!headings.has(abs)) {
      const set = new Set();
      const seen = new Map();
      for (const m of readText(abs).matchAll(/^#+\s+(.*)$/gm)) {
        const base = slugifyHeading(m[1]);
        const n = seen.get(base) ?? 0;
        seen.set(base, n + 1);
        set.add(n === 0 ? base : `${base}-${n}`);
      }
      headings.set(abs, set);
    }
    return headings.get(abs);
  }
  let count = 0;
  let anchorCount = 0;
  for (const rel of files) {
    const abs = path.join(ROOT, rel);
    const text = readText(abs);
    for (const target of markdownLinkTargets(text)) {
      if (/^(https?:|mailto:)/.test(target)) continue;
      const [clean, anchor] = target.split("#");
      if (clean.length === 0) {
        if (!anchor) continue;
        anchorCount += 1;
        if (!headingsFor(abs).has(anchor.toLowerCase())) broken.push(`${rel} -> ${target} (no heading)`);
        continue;
      }
      count += 1;
      const resolved = path.resolve(path.dirname(abs), clean);
      if (!existsSync(resolved)) {
        broken.push(`${rel} -> ${target}`);
        continue;
      }
      if (anchor && resolved.endsWith(".md")) {
        anchorCount += 1;
        if (!headingsFor(resolved).has(anchor.toLowerCase())) broken.push(`${rel} -> ${target} (no heading)`);
      }
    }
  }
  assert(broken.length === 0, `broken links: ${broken.join(", ")}`);
  return `${count} links and ${anchorCount} anchors in ${files.length} files`;
});

check("docs: every doc is reachable from README.md or AGENTS.md", () => {
  const files = repoDocFiles();
  const known = new Set(files);
  const seen = new Set();
  const queue = ["README.md", "AGENTS.md"];
  while (queue.length > 0) {
    const rel = queue.shift();
    if (seen.has(rel)) continue;
    seen.add(rel);
    const abs = path.join(ROOT, rel);
    if (!existsSync(abs)) continue;
    for (const target of markdownLinkTargets(readText(abs))) {
      if (/^(https?:|mailto:)/.test(target)) continue;
      const clean = target.split("#")[0];
      if (!clean.endsWith(".md")) continue;
      const resolved = path.resolve(path.dirname(abs), clean);
      const next = path.relative(ROOT, resolved).split(path.sep).join("/");
      if (known.has(next)) queue.push(next);
    }
  }
  const orphans = files.filter((rel) => !seen.has(rel));
  assert(orphans.length === 0, `docs not linked from README.md or AGENTS.md: ${orphans.join(", ")}`);
  return `${files.length} docs reachable from README.md and AGENTS.md`;
});

check("routes: route and step data is complete", () => {
  const stepIds = new Set();
  for (const step of CHECK_STEPS) {
    assert(typeof step.id === "string" && step.id.length > 0, "check step id missing");
    assert(!stepIds.has(step.id), `duplicate check step id: ${step.id}`);
    assert(typeof step.label === "string" && step.label.length > 0, `${step.id}: missing label`);
    stepIds.add(step.id);
  }
  const routeIds = new Set();
  const letters = new Set();
  for (const route of ROUTES) {
    assert(/^[a-z][a-z0-9-]*$/.test(route.id), `bad route id: ${route.id}`);
    assert(!routeIds.has(route.id), `duplicate route id: ${route.id}`);
    routeIds.add(route.id);
    assert(route.change.length > 0, `${route.id}: missing change label`);
    assert(route.ownerDocs.length > 0, `${route.id}: no owner docs`);
    assert(route.guide.length > 0, `${route.id}: no guide links`);
    assert(route.checks.length > 0, `${route.id}: no checks`);
    for (const id of route.checks) assert(stepIds.has(id), `${route.id}: unknown check step ${id}`);
    if (route.checklist) {
      const { letter, title } = route.checklist;
      assert(/^[A-Z]$/.test(letter), `${route.id}: bad checklist letter ${letter}`);
      assert(!letters.has(letter), `duplicate checklist letter ${letter}`);
      letters.add(letter);
      assert(title.length > 0, `${route.id}: missing checklist title`);
      const anchor = checklistAnchor(route);
      assert(
        route.guide.some(([, href]) => href === `docs/development/checklists.md#${anchor}`),
        `${route.id}: guide has no link to its checklist section #${anchor}`,
      );
    }
  }
  return `${ROUTES.length} routes, ${CHECK_STEPS.length} check steps, ${letters.size} checklist sections`;
});

check("routes: AGENTS table, checklist matrix, and sections match routes.mjs", () => {
  const hint = "run `node docs/development/routes.mjs --write`";
  const agents = readText(path.join(ROOT, "AGENTS.md"));
  const agentsBlock = extractBlock(agents, AGENTS_BLOCK);
  assert(agentsBlock !== null, `AGENTS.md is missing the change-routes markers; ${hint}`);
  assert(
    agentsBlock === renderAgentsRoutes(),
    `AGENTS.md route table differs from docs/development/routes.mjs; ${hint}`,
  );
  const checklist = readText(path.join(ROOT, "docs", "development", "checklists.md"));
  const matrix = extractBlock(checklist, CHECKLIST_BLOCK);
  assert(matrix !== null, `checklists.md is missing the check-routes markers; ${hint}`);
  assert(
    matrix === renderChecklistMatrix(),
    `checklists.md check matrix differs from docs/development/routes.mjs; ${hint}`,
  );
  const sections = [...checklist.matchAll(/^## ([A-Z])\. (.+)$/gm)].map((m) => `${m[1]}. ${m[2]}`);
  const expected = ROUTES.filter((route) => route.checklist).map(
    (route) => `${route.checklist.letter}. ${route.checklist.title}`,
  );
  const missing = expected.filter((heading) => !sections.includes(heading));
  const extra = sections.filter((heading) => !expected.includes(heading));
  assert(missing.length === 0, `checklists.md missing route sections: ${missing.join(", ")}`);
  assert(extra.length === 0, `checklists.md sections without a route: ${extra.join(", ")}`);
  return `${ROUTES.length} routes, ${expected.length} checklist sections, generated blocks match routes.mjs`;
});

// ---------------------------------------------------------------------------
// 8. M2: generated tables in the built compiler (when a binary exists)
// ---------------------------------------------------------------------------

check("m2: kriv spec prints the reference and generated tables", () => {
  const candidates = [path.join(LANG, "target", "release", "kriv"), path.join(LANG, "target", "debug", "kriv")];
  const bin = candidates.find((p) => existsSync(p));
  if (!bin) return "skipped: no built kriv binary";
  const res = spawnSync(bin, ["spec"], { encoding: "utf8", maxBuffer: 8 * 1024 * 1024 });
  assert(res.status === 0, `kriv spec exited ${res.status}: ${res.stderr || res.error}`);
  const out = res.stdout;
  assert(out.startsWith(REFERENCE.trimEnd()), "kriv spec does not start with kriv/spec/reference.md");
  for (const s of SIGNATURES) {
    assert(out.includes(`- \`${s.sig}\` — ${s.rule}`), `kriv spec is missing stdlib line: ${s.sig}`);
  }
  let codes = 0;
  let noFix = 0;
  for (const [code, row] of catalog) {
    const line = `- \`${code}\` ${row.state} — \`${row.template}\``;
    assert(out.includes(line), `kriv spec is missing error line: ${code}`);
    codes += 1;
    if (code.startsWith("KRV-E") && row.state === "no-fix") {
      const nf = `- \`${code}\` — ${row.rule}`;
      assert(out.includes(nf), `kriv spec is missing no-fix line: ${code}`);
      noFix += 1;
    }
  }
  return `${path.relative(ROOT, bin)}: ${SIGNATURES.length} signatures, ${codes} codes, ${noFix} no-fix reasons`;
});

// ---------------------------------------------------------------------------
// Report
// ---------------------------------------------------------------------------

let failed = 0;
for (const c of checks) {
  if (!c.ok) failed += 1;
  console.log(`${c.ok ? "PASS" : "FAIL"}  ${c.name}${c.note ? ` — ${c.note}` : ""}`);
}
console.log(`\n${checks.length - failed}/${checks.length} checks passed`);
if (failures.length > 0) {
  console.error("\nFailures:");
  for (const f of failures) console.error(`  - ${f}`);
  process.exit(1);
}
