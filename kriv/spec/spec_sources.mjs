// Shared spec-source reader. Loads and parses the spec sources once, validates
// the repair fixtures, and computes the counts ledger. Used by
// kriv/compiler/tools/gen_tables.mjs (writes the generated files) and
// kriv/spec/verify.mjs (checks the repo). No npm dependencies.

import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import path from "node:path";

export const TOKEN_BUDGET = 2000;
export const CHARS_PER_TOKEN = 3.4;

export function formatInt(n) {
  return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ",");
}

export function readText(p) {
  return readFileSync(p, "utf8").replace(/\r\n/g, "\n");
}

function errorText(err) {
  return err instanceof Error ? err.message : String(err);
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

// ---------------------------------------------------------------------------
// Repair fixtures
// ---------------------------------------------------------------------------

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
  if (content === undefined) throw new Error(`${label}: edit targets missing file ${edit.file}`);
  const lines = content.split("\n");
  if (!(edit.line >= 1 && edit.line <= lines.length)) {
    throw new Error(`${label}: edit line ${edit.line} out of range`);
  }
  let start = edit.column - 1;
  if (!(start >= 0 && start <= lines[edit.line - 1].length)) {
    throw new Error(`${label}: edit column ${edit.column} out of range`);
  }
  for (let i = 0; i < edit.line - 1; i += 1) start += lines[i].length + 1;
  if (content.slice(start, start + edit.old.length) !== edit.old) {
    throw new Error(
      `${label}: edit old text mismatch at ${edit.file}:${edit.line}:${edit.column}: expected ${JSON.stringify(edit.old)} at offset ${start}`,
    );
  }
  files.set(edit.file, content.slice(0, start) + edit.new + content.slice(start + edit.old.length));
}

const FIXTURE_KEYS = ["code", "file", "line", "column", "state", "message", "found", "needed", "fix"];

function checkFixture(repairsDir, name, catalog) {
  const dir = path.join(repairsDir, name);
  const brokenDir = path.join(dir, "broken");
  const fixedDir = path.join(dir, "fixed");
  if (!existsSync(brokenDir) || !existsSync(fixedDir)) {
    return { problems: [`${name}: broken/ and fixed/ are required`] };
  }
  const brokenFiles = listFilesRel(brokenDir);
  const fixedFiles = listFilesRel(fixedDir);
  if (brokenFiles.join(",") !== fixedFiles.join(",")) {
    return { problems: [`${name}: broken/ and fixed/ file sets differ`] };
  }
  let error;
  try {
    error = JSON.parse(readText(path.join(dir, "error.json")));
  } catch (err) {
    return { problems: [`${name}: ${errorText(err)}`] };
  }
  if (error === null || typeof error !== "object" || Array.isArray(error)) {
    return { problems: [`${name}: error.json must be a JSON object`] };
  }
  const fail = (message) => ({ error, problems: [`${name}: ${message}`] });
  const missingKey = FIXTURE_KEYS.find((key) => !(key in error));
  if (missingKey !== undefined) return fail(`error.json missing '${missingKey}'`);
  if (error.state !== "fix") return fail("repair fixtures must have state fix");
  const cat = catalog.get(error.code);
  if (!cat) return fail(`error code ${error.code} is not in the catalog`);
  if (cat.state !== "fix") return fail(`catalog state for ${error.code} is not fix`);
  if (typeof error.message !== "string" || error.message.length === 0) return fail("empty message");
  if (!messageMatchesTemplate(cat.template, error.message)) {
    return fail(
      `message ${JSON.stringify(error.message)} does not match the ${error.code} template ${JSON.stringify(cat.template)}`,
    );
  }
  if (!Array.isArray(error.fix) || error.fix.length < 1) return fail("fix must be a non-empty list of edits");

  const files = new Map(brokenFiles.map((rel) => [rel, readText(path.join(brokenDir, rel))]));
  const fixed = new Map(fixedFiles.map((rel) => [rel, readText(path.join(fixedDir, rel))]));
  const brokenTarget = files.get(error.file);
  if (brokenTarget === undefined) return fail(`error file ${error.file} not in broken/`);
  const lines = brokenTarget.split("\n");
  if (!(error.line >= 1 && error.line <= lines.length)) return fail(`error line ${error.line} out of range`);
  const line = lines[error.line - 1];
  const start = error.column - 1;
  if (!(start >= 0 && start <= line.length)) return fail(`error column ${error.column} out of range`);
  if (error.found.length > 0 && line.slice(start, start + error.found.length) !== error.found) {
    return fail(
      `found text ${JSON.stringify(error.found)} does not start at ${error.file}:${error.line}:${error.column} (line is ${JSON.stringify(line)})`,
    );
  }
  for (const [i, edit] of error.fix.entries()) {
    try {
      applyEdit(files, edit, `${name} edit ${i + 1}`);
    } catch (err) {
      return { error, problems: [errorText(err)] };
    }
  }
  for (const rel of fixedFiles) {
    if (files.get(rel) !== fixed.get(rel)) return fail(`patched ${rel} differs from fixed/${rel}`);
  }
  if (error.needed.length > 0 && !fixedFiles.some((rel) => fixed.get(rel).includes(error.needed))) {
    return fail(`needed text ${JSON.stringify(error.needed)} not found in fixed/`);
  }
  return {
    error,
    problems: [],
    note: `${name}=${error.code}${error.fix.length > 1 ? `(${error.fix.length} edits)` : ""}`,
  };
}

// Validate the fixture numbering, each fixture's error data and patch, the
// catalog fix-class coverage, and the repairs README table. Problems are
// grouped by rule so verify.mjs can report each group.
function loadRepairs(specDir, catalog, dirs) {
  const repairsDir = path.join(specDir, "repairs");
  const problems = { numbering: [], fixture: [], coverage: [], readme: [] };
  // Parsed error.json objects by fixture name, including fixtures that fail validation.
  const byName = new Map();
  const notes = [];

  if (dirs.length === 0) problems.numbering.push("no repair fixtures found");
  dirs.forEach((dir, index) => {
    const prefix = String(index + 1).padStart(2, "0");
    if (!dir.startsWith(`${prefix}-`)) {
      problems.numbering.push(`fixture ${index + 1} should start with ${prefix}-, found ${dir}`);
    }
  });

  for (const name of dirs) {
    const checked = checkFixture(repairsDir, name, catalog);
    if (checked.error !== undefined) byName.set(name, checked.error);
    if (checked.problems.length > 0) problems.fixture.push(...checked.problems);
    else notes.push(checked.note);
  }

  const fixCodes = [...catalog.values()]
    .filter((c) => c.code.startsWith("KRV-E") && c.state === "fix")
    .map((c) => c.code);
  const covered = new Set([...byName.values()].map((error) => error.code));
  const missing = fixCodes.filter((code) => !covered.has(code));
  if (missing.length > 0) problems.coverage.push(`fix classes without a fixture: ${missing.join(", ")}`);
  const extra = [...covered].filter((code) => !fixCodes.includes(code));
  if (extra.length > 0) problems.coverage.push(`fixtures use non-fix codes: ${extra.join(", ")}`);

  const rows = new Map();
  let readme = null;
  try {
    readme = readText(path.join(repairsDir, "README.md"));
  } catch (err) {
    problems.readme.push(`README.md: ${errorText(err)}`);
  }
  if (readme !== null) {
    for (const line of readme.split("\n")) {
      const m = line.match(/^\|\s*(\d{2}-[a-z0-9-]+)\s*\|\s*(KRV-[ERT]\d{3})\s*\|/);
      if (!m) continue;
      if (rows.has(m[1])) problems.readme.push(`${m[1]} listed more than once`);
      rows.set(m[1], m[2]);
    }
    const dirSet = new Set(dirs);
    for (const name of dirs) {
      const code = byName.get(name)?.code;
      if (!rows.has(name)) problems.readme.push(`${name} missing from the table`);
      else if (code !== undefined && rows.get(name) !== code) {
        problems.readme.push(`${name}: table code ${rows.get(name)} != error.json code ${code}`);
      }
    }
    for (const name of rows.keys()) {
      if (!dirSet.has(name)) problems.readme.push(`${name} has a row but no fixture directory`);
    }
  }

  return { dirs, byName, notes, fixClasses: fixCodes.length, readmeRows: rows.size, problems };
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
  const fixtureDirs = listDirs(path.join(specDir, "repairs"), allowMissingDirs);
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
    repairs: loadRepairs(specDir, catalog, fixtureDirs),
    tasks: {
      dev: listDirs(path.join(root, "bench", "tasks", "dev"), allowMissingDirs).length,
      heldout: listDirs(path.join(root, "bench", "tasks", "heldout"), allowMissingDirs).length,
      heldoutV2: listDirs(path.join(root, "bench", "tasks", "heldout-v2"), allowMissingDirs).length,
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
    throw new Error(`reference-tokens.json: ${errorText(err)}`);
  }
  if (measurements === null || typeof measurements !== "object" || Array.isArray(measurements)) {
    throw new Error("reference-tokens.json: expected a JSON object");
  }
  const measuredCl = positiveInt(measurements, "cl100k_base");
  const measuredO = positiveInt(measurements, "o200k_base");
  const { counts, reference, repairs, signatures, tasks } = sources;
  const fixShare = ((counts.fix / counts.compile) * 100).toFixed(1);
  return [
    ["Error codes", String(counts.codes)],
    ["Compile codes", `${counts.compile} (${counts.fix} \`fix\`, ${counts.noFix} \`no-fix\` with reasons)`],
    ["Runtime codes", String(counts.runtime)],
    ["Test codes", String(counts.test)],
    ["Fix share of compile codes", `${counts.fix} of ${counts.compile} (${fixShare}%)`],
    ["Repair fixtures", String(repairs.dirs.length)],
    ["Stdlib signatures", String(signatures.length)],
    ["Reference characters", formatInt(reference.length)],
    ["Reference words", formatInt(reference.words)],
    ["CI token gate", `\`ceil(chars / ${CHARS_PER_TOKEN})\` = ${formatInt(reference.estimatedTokens)} ≤ ${formatInt(TOKEN_BUDGET)} budget`],
    ["Measured \`cl100k_base\` tokens", formatInt(measuredCl)],
    ["Measured \`o200k_base\` tokens", formatInt(measuredO)],
    ["Dev tasks", String(tasks.dev)],
    ["Held-out tasks", String(tasks.heldout)],
    ["Held-out v2 tasks", String(tasks.heldoutV2)],
  ];
}
