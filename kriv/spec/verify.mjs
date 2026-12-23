#!/usr/bin/env node
// M1 spec checks. Run from anywhere: node kriv/spec/verify.mjs
// No dependencies. Checks the reference budget, keyword list, error catalog,
// stdlib list, M0 error-class coverage, the broken/repair fixtures and their
// README table, the generated no-fix list, the generated counts ledger, doc
// links and anchors, doc reachability, and the AGENTS.md route table.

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
// 4% above the cl100k_base count on kriv/spec/reference.md. The measured
// cl100k_base and o200k_base counts are in reference-tokens.json; the counts
// ledger check reads and validates them below. Re-measure with a real
// tokenizer whenever reference.md changes.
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
// 6. Repairs: broken programs with exact patches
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

check("repairs: fixtures are numbered 01..N in order", () => {
  const dirs = fixtureDirs();
  assert(dirs.length > 0, "no repair fixtures found");
  dirs.forEach((d, i) => {
    const prefix = String(i + 1).padStart(2, "0");
    assert(d.startsWith(`${prefix}-`), `fixture ${i + 1} should start with ${prefix}-, found ${d}`);
  });
  return `${dirs.length} fixtures numbered 01..${String(dirs.length).padStart(2, "0")}`;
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

check("repairs: README table lists every fixture with its code", () => {
  const text = readText(path.join(REPAIRS_DIR, "README.md"));
  const rows = new Map();
  const problems = [];
  for (const line of text.split("\n")) {
    const m = line.match(/^\|\s*(\d{2}-[a-z0-9-]+)\s*\|\s*(KRV-[ERT]\d{3})\s*\|/);
    if (!m) continue;
    if (rows.has(m[1])) problems.push(`${m[1]} listed more than once`);
    rows.set(m[1], m[2]);
  }
  const dirs = fixtureDirs();
  for (const name of dirs) {
    const code = JSON.parse(readText(path.join(REPAIRS_DIR, name, "error.json"))).code;
    if (!rows.has(name)) problems.push(`${name} missing from the table`);
    else if (rows.get(name) !== code) problems.push(`${name}: table code ${rows.get(name)} != error.json code ${code}`);
  }
  for (const name of rows.keys()) {
    if (!dirs.includes(name)) problems.push(`${name} has a row but no fixture directory`);
  }
  assert(problems.length === 0, problems.join("; "));
  return `${rows.size} rows match the fixture directories and codes`;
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
// 7. Counts ledger and docs: links, reachability, and the agent route
// ---------------------------------------------------------------------------

function taskCount(suite) {
  const dir = path.join(ROOT, "bench", "tasks", suite);
  return readdirSync(dir).filter((name) => statSync(path.join(dir, name)).isDirectory()).length;
}

function ledgerRows() {
  let measurements;
  try {
    measurements = JSON.parse(readText(path.join(HERE, "reference-tokens.json")));
  } catch (err) {
    throw new Error(`reference-tokens.json: ${err instanceof Error ? err.message : String(err)}`);
  }
  const measuredCl = measurements.cl100k_base;
  const measuredO = measurements.o200k_base;
  assert(
    Number.isInteger(measuredCl) && measuredCl > 0,
    "reference-tokens.json: cl100k_base must be a positive integer",
  );
  assert(
    Number.isInteger(measuredO) && measuredO > 0,
    "reference-tokens.json: o200k_base must be a positive integer",
  );
  const codes = [...catalog.values()];
  const compile = codes.filter((c) => c.code.startsWith("KRV-E"));
  const fix = compile.filter((c) => c.state === "fix");
  const noFix = compile.filter((c) => c.state === "no-fix");
  const fixShare = ((fix.length / compile.length) * 100).toFixed(1);
  return [
    ["Error codes", String(codes.length)],
    ["Compile codes", `${compile.length} (${fix.length} \`fix\`, ${noFix.length} \`no-fix\` with reasons)`],
    ["Runtime codes", String(codes.filter((c) => c.code.startsWith("KRV-R")).length)],
    ["Test codes", String(codes.filter((c) => c.code.startsWith("KRV-T")).length)],
    ["Fix share of compile codes", `${fix.length} of ${compile.length} (${fixShare}%)`],
    ["Repair fixtures", String(fixtureDirs().length)],
    ["Stdlib signatures", String(SIGNATURES.length)],
    ["Reference characters", formatInt(REFERENCE.length)],
    ["Reference words", formatInt(REFERENCE_WORDS)],
    ["CI token gate", `\`ceil(chars / 3.4)\` = ${formatInt(estimatedTokens)} ≤ ${formatInt(TOKEN_BUDGET)} budget`],
    ["Measured \`cl100k_base\` tokens", formatInt(measuredCl)],
    ["Measured \`o200k_base\` tokens", formatInt(measuredO)],
    ["Dev tasks", String(taskCount("dev"))],
    ["Held-out tasks", String(taskCount("heldout"))],
  ];
}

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
  const expected = ledgerRows();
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

check("docs: AGENTS.md routes every checklist section", () => {
  const agents = readText(path.join(ROOT, "AGENTS.md"));
  const checklist = readText(path.join(ROOT, "docs", "development", "checklists.md"));
  const sections = [...checklist.matchAll(/^## ([A-Z])\. (.+)$/gm)].map((m) => ({
    letter: m[1],
    anchor: slugifyHeading(`${m[1]}. ${m[2]}`),
  }));
  assert(sections.length > 0, "no checklist sections (## A. ...) found");
  const routeRows = agents.split("\n").filter((line) => line.startsWith("|")).join("\n");
  const missing = sections.filter((s) => !routeRows.includes(`docs/development/checklists.md#${s.anchor}`));
  assert(
    missing.length === 0,
    `AGENTS.md has no route for checklist ${missing.map((s) => `${s.letter} (${s.anchor})`).join(", ")}`,
  );
  return `checklist sections ${sections.map((s) => s.letter).join(", ")} routed`;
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
