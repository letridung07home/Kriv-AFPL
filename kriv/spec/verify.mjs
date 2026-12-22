#!/usr/bin/env node
// M1 spec checks. Run from anywhere: node kriv/spec/verify.mjs
// No dependencies. Checks the reference budget, keyword list, error catalog,
// stdlib list, M0 error-class coverage, the broken/repair fixtures, the
// generated no-fix list, summary counts, and doc links and anchors.

import { readFileSync, readdirSync, statSync, existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import path from "node:path";

const HERE = import.meta.dirname;
const LANG = path.resolve(HERE, "..");
const ROOT = path.resolve(LANG, "..");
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

function readText(p) {
  return readFileSync(p, "utf8").replace(/\r\n/g, "\n");
}

// Split one markdown table row into trimmed cells. `\|` is a literal pipe
// inside a cell, not a column divider.
function splitTableRow(line) {
  return line
    .replaceAll("\\|", "\u0000")
    .split("|")
    .slice(1, -1)
    .map((c) => c.trim().replaceAll("\u0000", "|"));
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

function listFilesRel(dir) {
  const out = [];
  for (const entry of readdirSync(dir).sort()) {
    const p = path.join(dir, entry);
    const st = statSync(p);
    if (st.isDirectory()) {
      for (const rel of listFilesRel(p)) out.push(`${entry}/${rel}`);
    } else if (st.isFile()) {
      out.push(entry);
    }
  }
  return out;
}

// ---------------------------------------------------------------------------
// 1. Reference token budget
// ---------------------------------------------------------------------------

const REFERENCE = readText(path.join(HERE, "reference.md"));

// Deterministic, dependency-free approximation used as the CI gate. It is
// slightly conservative on English + code prose: ceil(chars / 3.4) is about
// 4% above the cl100k_base count on kriv/spec/reference.md. The exact cl100k_base
// and o200k_base counts are recorded in docs/m1-decisions.md and checked below;
// re-measure with a real tokenizer whenever reference.md changes.
const MEASURED_CL100K = 1882;
const MEASURED_O200K = 1886;
const TOKEN_BUDGET = 2000;
const CHARS_PER_TOKEN = 3.4;
const estimatedTokens = Math.ceil(REFERENCE.length / CHARS_PER_TOKEN);
const REFERENCE_WORDS = REFERENCE.split(/\s+/).filter(Boolean).length;

const formatInt = (n) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ",");

check("reference budget: estimated tokens <= 2000", () => {
  assert(
    estimatedTokens <= TOKEN_BUDGET,
    `estimated ${estimatedTokens} tokens (${REFERENCE.length} chars / ${CHARS_PER_TOKEN}) exceeds ${TOKEN_BUDGET}`,
  );
  return `${estimatedTokens} tokens (chars/3.4), ${REFERENCE.length} chars`;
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

const ERRORS_TEXT = readText(path.join(HERE, "errors.md"));
const CODE_RE = /KRV-[ERT]\d{3}/g;

const catalog = new Map();
const catalogProblems = [];
for (const line of ERRORS_TEXT.split("\n")) {
  const m = line.match(/^\|\s*(KRV-[ERT]\d{3})\s*\|/);
  if (!m) continue;
  const code = m[1];
  if (catalog.has(code)) catalogProblems.push(`duplicate catalog definition for ${code}`);
  const cells = splitTableRow(line);
  if (cells.length !== 5) {
    catalogProblems.push(`${code}: expected 5 table cells, got ${cells.length}`);
    continue;
  }
  const rawState = cells[3];
  const rule = cells[4];
  if (rawState !== "fix" && rawState !== "no-fix") {
    catalogProblems.push(`${code}: bad state '${rawState}'`);
    continue;
  }
  if (rule.length === 0) catalogProblems.push(`${code}: empty fix rule or reason`);
  catalog.set(code, { code, state: rawState, rule, message: cells[1], needed: cells[2] });
}

check("error catalog: one definition per code, no unknown codes", () => {
  assert(catalogProblems.length === 0, catalogProblems.join("; "));
  const all = [...ERRORS_TEXT.matchAll(CODE_RE)].map((m) => m[0]);
  const unknown = [...new Set(all.filter((c) => !catalog.has(c)))];
  assert(unknown.length === 0, `codes used but not defined: ${unknown.join(", ")}`);
  const tableDefs = ERRORS_TEXT.split("\n").filter((line) => /^\|\s*KRV-[ERT]\d{3}\s*\|/.test(line)).length;
  assert(tableDefs === catalog.size, `${tableDefs} table definitions for ${catalog.size} codes`);
  const badRows = badTableRows(ERRORS_TEXT, 5);
  assert(badRows.length === 0, `markdown table rows without 5 cells: ${badRows.join(" | ")}`);
  const eCount = [...catalog.keys()].filter((c) => c.startsWith("KRV-E")).length;
  const rCount = [...catalog.keys()].filter((c) => c.startsWith("KRV-R")).length;
  const tCount = [...catalog.keys()].filter((c) => c.startsWith("KRV-T")).length;
  assert(eCount > 0 && rCount > 0 && tCount > 0, "catalog must define E, R and T codes");
  return `${catalog.size} codes (${eCount} compile, ${rCount} runtime, ${tCount} test)`;
});

check("error catalog: compile classes have fix or no-fix state", () => {
  const compile = [...catalog.values()].filter((c) => c.code.startsWith("KRV-E"));
  const fix = compile.filter((c) => c.state === "fix").length;
  const noFix = compile.filter((c) => c.state === "no-fix").length;
  assert(fix + noFix === compile.length, "unclassified compile code");
  return `${fix} fix, ${noFix} no-fix`;
});

check("error catalog: text example matches fixture 05", () => {
  const f05 = JSON.parse(readText(path.join(HERE, "repairs", "05-missing-capability", "error.json")));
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

const STDLIB = readText(path.join(HERE, "stdlib.md"));
const SIGNATURES = STDLIB.split("\n")
  .map((line) => line.match(/^- `([^`]+)` — (.+)$/))
  .filter((m) => m !== null)
  .map((m) => ({ sig: m[1], rule: m[2] }));

check("stdlib: signature lines have unique names and rules", () => {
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

// ---------------------------------------------------------------------------
// 5. M0 error classes
// ---------------------------------------------------------------------------

const M0_TEXT = readText(path.join(HERE, "m0-errors.md"));
const BASELINE = JSON.parse(readText(path.join(ROOT, "bench", "results", "baseline-typescript-hy4-flash-nothinking.json")));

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
// 6. Repairs: 19 broken programs with exact patches
// ---------------------------------------------------------------------------

const REPAIRS_DIR = path.join(HERE, "repairs");

function fixtureDirs() {
  return readdirSync(REPAIRS_DIR)
    .filter((d) => statSync(path.join(REPAIRS_DIR, d)).isDirectory())
    .sort();
}

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

// Match a fixture message against its catalog template. `{name}` is a
// placeholder for non-empty text; a repeated placeholder must capture the
// same text. Templates without placeholders must match exactly.
function messageMatchesTemplate(template, message) {
  const names = [];
  let source = "^";
  let last = 0;
  for (const m of template.matchAll(/\{([a-z_][a-z0-9_]*)\}/g)) {
    source += escapeRegExp(template.slice(last, m.index));
    const seen = names.indexOf(m[1]);
    if (seen >= 0) {
      source += `\\${seen + 1}`;
    } else {
      names.push(m[1]);
      source += "(.+?)";
    }
    last = m.index + m[0].length;
  }
  source += escapeRegExp(template.slice(last)) + "$";
  return new RegExp(source, "s").test(message);
}

function applyEdit(files, edit, label) {
  const content = files.get(edit.file);
  assert(content !== undefined, `${label}: edit targets missing file ${edit.file}`);
  const lines = content.split("\n");
  assert(edit.line >= 1 && edit.line <= lines.length, `${label}: edit line ${edit.line} out of range`);
  let start = edit.column - 1;
  assert(start >= 0 && start <= lines[edit.line - 1].length, `${label}: edit column ${edit.column} out of range`);
  for (let i = 0; i < edit.line - 1; i += 1) start += lines[i].length + 1;
  assert(
    content.slice(start, start + edit.old.length) === edit.old,
    `${label}: edit old text mismatch at ${edit.file}:${edit.line}:${edit.column}: expected ${JSON.stringify(edit.old)} at offset ${start}`,
  );
  files.set(edit.file, content.slice(0, start) + edit.new + content.slice(start + edit.old.length));
}

check("repairs: exactly 19 fixtures, numbered 01..19", () => {
  const dirs = fixtureDirs();
  assert(dirs.length === 19, `found ${dirs.length} fixtures, expected 19`);
  dirs.forEach((d, i) => {
    const prefix = String(i + 1).padStart(2, "0");
    assert(d.startsWith(`${prefix}-`), `fixture ${i + 1} should start with ${prefix}-, found ${d}`);
  });
  return dirs.join(", ");
});

check("repairs: each fixture has a valid error and patch that gives fixed/", () => {
  const dirs = fixtureDirs();
  const notes = [];
  const REQUIRED = ["code", "file", "line", "column", "state", "message", "found", "needed", "fix"];
  for (const name of dirs) {
    const dir = path.join(REPAIRS_DIR, name);
    const brokenDir = path.join(dir, "broken");
    const fixedDir = path.join(dir, "fixed");
    assert(existsSync(brokenDir) && existsSync(fixedDir), `${name}: broken/ and fixed/ are required`);
    const brokenFiles = listFilesRel(brokenDir);
    const fixedFiles = listFilesRel(fixedDir);
    assert(
      brokenFiles.join(",") === fixedFiles.join(","),
      `${name}: broken/ and fixed/ file sets differ`,
    );
    const error = JSON.parse(readText(path.join(dir, "error.json")));
    for (const key of REQUIRED) assert(key in error, `${name}: error.json missing '${key}'`);
    assert(error.state === "fix", `${name}: repair fixtures must have state fix`);
    const cat = catalog.get(error.code);
    assert(cat, `${name}: error code ${error.code} is not in the catalog`);
    assert(cat.state === "fix", `${name}: catalog state for ${error.code} is not fix`);
    assert(typeof error.message === "string" && error.message.length > 0, `${name}: empty message`);
    const template = cat.message.replace(/^`(.*)`$/, "$1");
    assert(
      messageMatchesTemplate(template, error.message),
      `${name}: message ${JSON.stringify(error.message)} does not match the ${error.code} template ${JSON.stringify(template)}`,
    );
    assert(Array.isArray(error.fix) && error.fix.length >= 1, `${name}: fix must be a non-empty list of edits`);

    const files = new Map(brokenFiles.map((f) => [f, readText(path.join(brokenDir, f))]));
    const brokenTarget = files.get(error.file);
    assert(brokenTarget !== undefined, `${name}: error file ${error.file} not in broken/`);
    const lines = brokenTarget.split("\n");
    assert(error.line >= 1 && error.line <= lines.length, `${name}: error line ${error.line} out of range`);
    const line = lines[error.line - 1];
    const start = error.column - 1;
    assert(start >= 0 && start <= line.length, `${name}: error column ${error.column} out of range`);
    if (error.found.length > 0) {
      assert(
        line.slice(start, start + error.found.length) === error.found,
        `${name}: found text ${JSON.stringify(error.found)} does not start at ${error.file}:${error.line}:${error.column} (line is ${JSON.stringify(line)})`,
      );
    }

    error.fix.forEach((edit, i) => applyEdit(files, edit, `${name} edit ${i + 1}`));

    for (const rel of fixedFiles) {
      const expected = readText(path.join(fixedDir, rel));
      assert(files.get(rel) === expected, `${name}: patched ${rel} differs from fixed/${rel}`);
    }
    if (error.needed.length > 0) {
      const present = fixedFiles.some((rel) => readText(path.join(fixedDir, rel)).includes(error.needed));
      assert(present, `${name}: needed text ${JSON.stringify(error.needed)} not found in fixed/`);
    }
    const checkFiles = new Set(error.fix.map((e) => e.file));
    for (const rel of brokenFiles) {
      if (!checkFiles.has(rel)) {
        assert(
          readText(path.join(brokenDir, rel)) === readText(path.join(fixedDir, rel)),
          `${name}: untouched file ${rel} differs between broken/ and fixed/`,
        );
      }
    }
    notes.push(`${name}=${error.code}${error.fix.length > 1 ? `(${error.fix.length} edits)` : ""}`);
  }
  return notes.join(" ");
});

check("repairs: every fix class has at least one fixture", () => {
  const dirs = fixtureDirs();
  const covered = new Set();
  for (const name of dirs) {
    const error = JSON.parse(readText(path.join(REPAIRS_DIR, name, "error.json")));
    covered.add(error.code);
  }
  const fixCodes = [...catalog.values()]
    .filter((c) => c.code.startsWith("KRV-E") && c.state === "fix")
    .map((c) => c.code);
  const missing = fixCodes.filter((c) => !covered.has(c));
  assert(missing.length === 0, `fix classes without a fixture: ${missing.join(", ")}`);
  const extra = [...covered].filter((c) => !fixCodes.includes(c));
  assert(extra.length === 0, `fixtures use non-fix codes: ${extra.join(", ")}`);
  return `${fixCodes.length} fix classes all covered`;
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
    const catTpl = c.message.replace(/^`(.*)`$/, "$1").replaceAll("\\|", "|");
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
// 7. Docs: numbers, links and table shapes
// ---------------------------------------------------------------------------

const DECISIONS_TEXT = readText(path.join(ROOT, "docs", "m1-decisions.md"));
const PLAN_TEXT = readText(path.join(ROOT, "docs", "plan-visual.md"));
const CORE_PLAN_TEXT = readText(path.join(ROOT, "docs", "core-plan.md"));

check("docs: numbers match measured values and checks", () => {
  const codes = [...catalog.values()];
  const eCount = codes.filter((c) => c.code.startsWith("KRV-E")).length;
  const rCount = codes.filter((c) => c.code.startsWith("KRV-R")).length;
  const tCount = codes.filter((c) => c.code.startsWith("KRV-T")).length;
  const fixCount = codes.filter((c) => c.code.startsWith("KRV-E") && c.state === "fix").length;
  const noFixCount = codes.filter((c) => c.code.startsWith("KRV-E") && c.state === "no-fix").length;
  const catalogLine = `${catalog.size} codes: ${eCount} compile (${fixCount} \`fix\`, ${noFixCount} \`no-fix\` with reasons), ${rCount} runtime, ${tCount} test`;
  const measureLine = `${formatInt(MEASURED_CL100K)} \`cl100k_base\` tokens (${formatInt(MEASURED_O200K)} \`o200k_base\`), ${formatInt(REFERENCE.length)} characters, ${formatInt(REFERENCE_WORDS)} words`;
  const gateLine = `\`ceil(chars / 3.4)\` = ${formatInt(estimatedTokens)} ≤ 2,000`;
  const missing = [];
  for (const [name, text, must] of [
    ["docs/m1-decisions.md", DECISIONS_TEXT, [measureLine, gateLine, catalogLine, `${SIGNATURES.length} one-line signatures`]],
    ["docs/plan-visual.md", PLAN_TEXT, [`reference ${formatInt(MEASURED_CL100K)} tokens`, measureLine, `${formatInt(estimatedTokens)} ≤ 2,000 budget`, catalogLine, `${SIGNATURES.length} one-line signatures`]],
    ["docs/core-plan.md", CORE_PLAN_TEXT, [`(${formatInt(MEASURED_CL100K)} \`cl100k_base\` tokens, CI gate ${formatInt(estimatedTokens)} ≤ 2,000)`, `(${catalog.size} codes, ${fixCount} fix classes)`]],
  ]) {
    for (const s of must) if (!text.includes(s)) missing.push(`${name}: ${s}`);
  }
  assert(missing.length === 0, `stale or missing doc numbers: ${missing.join(" || ")}`);
  return `reference ${formatInt(MEASURED_CL100K)} cl100k, gate ${formatInt(estimatedTokens)}, ${catalog.size} codes, ${SIGNATURES.length} signatures`;
});

check("docs: summary counts match the catalog and fixtures", () => {
  const codes = [...catalog.values()];
  const eCount = codes.filter((c) => c.code.startsWith("KRV-E")).length;
  const rCount = codes.filter((c) => c.code.startsWith("KRV-R")).length;
  const tCount = codes.filter((c) => c.code.startsWith("KRV-T")).length;
  const fixCount = codes.filter((c) => c.code.startsWith("KRV-E") && c.state === "fix").length;
  const noFixCount = codes.filter((c) => c.code.startsWith("KRV-E") && c.state === "no-fix").length;
  const fixtureCount = fixtureDirs().length;
  const expect = [
    [
      "README.md",
      [`${fixtureCount} broken programs with repairs`, `${noFixCount} compile error classes without a safe patch`],
    ],
    [
      "kriv/spec/README.md",
      [`${fixtureCount} broken programs with their exact error data`, `all ${fixtureCount} repairs`],
    ],
    [
      "docs/progress/context.md",
      [
        `Current counts: ${catalog.size} codes (${eCount} compile: ${fixCount} \`fix\`, ${noFixCount} \`no-fix\` with reasons; ${rCount} runtime; ${tCount} test) and ${fixtureCount} repair fixtures.`,
      ],
    ],
  ];
  const missing = [];
  for (const [rel, strings] of expect) {
    const text = readText(path.join(ROOT, rel));
    for (const s of strings) if (!text.includes(s)) missing.push(`${rel}: ${s}`);
  }
  assert(missing.length === 0, `stale or missing counts: ${missing.join(" || ")}`);
  return `${catalog.size} codes and ${fixtureCount} fixtures match ${expect.length} docs`;
});

// GitHub-style heading slug: lowercase, drop punctuation except `_` and `-`,
// spaces become `-`, and repeated headings get `-1`, `-2`, ...
function slugifyHeading(text) {
  return text
    .trim()
    .toLowerCase()
    .replaceAll("`", "")
    .replace(/[^\p{L}\p{N}\s_-]/gu, "")
    .replace(/\s+/g, "-");
}

check("docs: relative markdown links and anchors resolve", () => {
  const files = [
    "AGENTS.md",
    "README.md",
    "bench/README.md",
    "bench/results/README.md",
    "docs/m1-decisions.md",
    "docs/m2-decisions.md",
    "docs/m3-decisions.md",
    "docs/m4-decisions.md",
    "docs/m5-decisions.md",
    "docs/m5-report.md",
    "docs/progress/README.md",
    "docs/progress/context.md",
    "docs/progress/dev-results.md",
    "docs/progress/patch-plan.md",
    "docs/progress/progress-log.md",
    "docs/development/README.md",
    "docs/development/workflow.md",
    "docs/development/checklists.md",
    "docs/development/templates.md",
    ...listFilesRel(path.join(ROOT, "docs", "archive", "plans"))
      .filter((rel) => rel.endsWith(".md"))
      .map((rel) => `docs/archive/plans/${rel}`),
    "docs/core-plan.md",
    "docs/plan-visual.md",
    "kriv/spec/README.md",
    "kriv/spec/no-fix.md",
    "kriv/spec/repairs/README.md",
  ];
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
    for (const m of text.matchAll(/\]\(([^)\s]+)\)/g)) {
      const target = m[1];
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
    const template = row.message.replace(/^`(.*)`$/, "$1").replaceAll("\\|", "|");
    const line = `- \`${code}\` ${row.state} — \`${template}\``;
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
