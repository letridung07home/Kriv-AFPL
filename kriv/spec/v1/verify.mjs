#!/usr/bin/env node
// v1 spec checks. Run from anywhere: node kriv/spec/v1/verify.mjs
// No npm dependencies; spec parsing, read-only v0 fixture reuse, and the ledger
// come from spec_sources.mjs. Checks the reference token budget, keyword list,
// v1 error catalog, stdlib copy, generated no-fix list and counts ledger,
// v1 doc links and reachability, the bench/reference/kriv-v1.md sync, and the
// built kriv-v1 spec output when a binary exists.

import { existsSync, readdirSync, statSync } from "node:fs";
import { spawnSync } from "node:child_process";
import path from "node:path";
import {
  CHARS_PER_TOKEN,
  V1_TOKEN_BUDGET,
  KRIV_DIR,
  displayV1Ledger,
  loadV1Sources,
  readText,
  renderCatalogV1,
  renderStdlibV1,
  splitTableRow,
} from "./spec_sources.mjs";

function slugifyHeading(text) {
  return text
    .trim()
    .toLowerCase()
    .replaceAll("`", "")
    .replace(/[^\p{L}\p{N}\s_-]/gu, "")
    .replace(/\s+/g, "-");
}

const HERE = import.meta.dirname;
const ROOT = path.resolve(HERE, "..", "..", "..");
const V0_SPEC = path.resolve(HERE, "..");
const SOURCES = loadV1Sources();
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

const REFERENCE = SOURCES.reference.text;
const STDLIB = SOURCES.stdlibText;
const ERRORS_TEXT = SOURCES.errorsText;
const catalog = SOURCES.catalog;
const CODE_RE = /KRV-[ERT]\d{3}/g;

// ---------------------------------------------------------------------------
// 1. Reference budget
// ---------------------------------------------------------------------------

check(`v1 reference budget: estimated tokens <= ${V1_TOKEN_BUDGET}`, () => {
  assert(
    SOURCES.reference.estimatedTokens <= V1_TOKEN_BUDGET,
    `estimated ${SOURCES.reference.estimatedTokens} tokens (${SOURCES.reference.length} chars / ${CHARS_PER_TOKEN}) exceeds ${V1_TOKEN_BUDGET}`,
  );
  const maxChars = Math.floor(V1_TOKEN_BUDGET * CHARS_PER_TOKEN);
  assert(SOURCES.reference.length <= maxChars, `${SOURCES.reference.length} chars exceeds ${maxChars}`);
  return `${SOURCES.reference.estimatedTokens} tokens (chars/${CHARS_PER_TOKEN}), ${SOURCES.reference.length} chars`;
});

check("v1 reference budget: <= 1500 words", () => {
  assert(SOURCES.reference.words <= 1500, `${SOURCES.reference.words} words exceeds 1500`);
  return `${SOURCES.reference.words} words`;
});

// ---------------------------------------------------------------------------
// 2. Keywords
// ---------------------------------------------------------------------------

const EXPECTED_KEYWORDS = [
  "fn", "type", "interface", "import", "from", "test", "needs", "let", "if", "else", "for", "while", "in",
  "break", "continue", "return", "fail", "match", "true", "false", "null", "and", "or", "not",
  "expect", "expect_fail",
];

check("v1 keywords: single list, exact set, no duplicates", () => {
  const line = REFERENCE.split("\n").find((l) => l.startsWith("Keywords:"));
  assert(line, "no line starting with 'Keywords:' in v1 reference.md");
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

check("v1 error catalog: one definition per code, all rows 5 cells", () => {
  assert(SOURCES.catalogProblems.length === 0, SOURCES.catalogProblems.join("; "));
  const all = [...ERRORS_TEXT.matchAll(CODE_RE)].map((m) => m[0]);
  const unknown = [...new Set(all.filter((c) => !catalog.has(c)))];
  assert(unknown.length === 0, `codes used but not defined: ${unknown.join(", ")}`);
  const tableDefs = ERRORS_TEXT.split("\n").filter((line) => /^\|\s*KRV-[ERT]\d{3}\s*\|/.test(line)).length;
  assert(tableDefs === catalog.size, `${tableDefs} table definitions for ${catalog.size} codes`);
  const badRows = badTableRows(ERRORS_TEXT, 5);
  assert(badRows.length === 0, `markdown table rows without 5 cells: ${badRows.join(" | ")}`);
  const { compile, runtime, test } = SOURCES.counts;
  assert(compile > 0 && runtime > 0 && test > 0, "catalog must define E, R and T codes");
  return `${catalog.size} codes (${compile} compile, ${runtime} runtime, ${test} test)`;
});

check("v1 error catalog: compile classes have fix or no-fix state", () => {
  const { compile, fix, noFix } = SOURCES.counts;
  assert(fix + noFix === compile, "unclassified compile code");
  return `${fix} fix, ${noFix} no-fix`;
});

check("v1 error catalog: retired code numbers are not reused", () => {
  for (const code of ["KRV-E343", "KRV-E344", "KRV-E345", "KRV-E346", "KRV-E347", "KRV-E348"]) {
    assert(!catalog.has(code), `${code} is retired and must not be reused`);
  }
  return "E343-E348 absent";
});

check("v1 error catalog: KRV-E349-E352 are present as no-fix rows", () => {
  const expected = [
    ["KRV-E349", "?. needs a nullable base, found {found}"],
    ["KRV-E350", "?? needs a nullable left, found {found}"],
    ["KRV-E351", "?? right has type {found}, expected {needed}"],
    ["KRV-E352", "?: branch has type {found}, expected {needed}"],
  ];
  for (const [code, template] of expected) {
    const row = catalog.get(code);
    assert(row, `${code} missing`);
    assert(row.state === "no-fix", `${code} state is ${row.state}`);
    assert(row.template === template, `${code} message template changed`);
  }
  return "E349-E352 present with no-fix state";
});

check("v1 error catalog: KRV-E353 and KRV-E354 are present as no-fix rows", () => {
  const expected = [
    ["KRV-E353", "call needs a function, found {found}", "fn(...)"],
    ["KRV-E354", "cannot compare {found}; it contains a function", "a type without function values"],
  ];
  const neededOf = (cell) => {
    const parts = cell.split("→");
    return parts[parts.length - 1].trim().replace(/^`(.*)`$/, "$1").replaceAll("\\|", "|");
  };
  for (const [code, template, needed] of expected) {
    const row = catalog.get(code);
    assert(row, `${code} missing`);
    assert(row.state === "no-fix", `${code} state is ${row.state}`);
    assert(row.template === template, `${code} message template changed`);
    assert(neededOf(row.needed) === needed, `${code} needed changed: ${row.needed}`);
  }
  return "E353 and E354 present with no-fix state";
});

check("v1 error catalog: KRV-E355-E361 are present as no-fix rows", () => {
  const expected = [
    ["KRV-E355", "cannot compare {found}; it contains a type parameter", "a type without type parameters"],
    ["KRV-E356", "{found} is an interface, not a type", "a type"],
    ["KRV-E357", "type alias cycle: {chain}", "acyclic aliases"],
    ["KRV-E358", "type {found} does not implement {needed}", "interface bound text"],
    ["KRV-E359", "cannot infer type parameter {name}", "a typed argument or expected function type"],
    ["KRV-E360", "generic instantiation limit exceeded for {name}", "at most 64 distinct instantiations"],
    ["KRV-E361", "bound must be an interface, found {found}", "declared interface"],
  ];
  for (const [code, template] of expected) {
    const row = catalog.get(code);
    assert(row, `${code} missing`);
    assert(row.state === "no-fix", `${code} state is ${row.state}`);
    assert(row.template === template, `${code} message template changed`);
  }
  return "E355-E361 present with no-fix state";
});

check("v1 error catalog: KRV-E326, KRV-E331 and KRV-E112 carry the G3 updates", () => {
  assert(catalog.get("KRV-E331").template === "main must take no type parameters, parameters, or result", "E331 template");
  assert(catalog.get("KRV-E326").needed.includes("`assignable name, field or list element`"), "E326 needed");
  assert(catalog.get("KRV-E112").template === "{type} takes {n} type argument(s)", "E112 template");
  return "E326, E331, E112 updated";
});

check("v1 catalog: reference cites only v1 catalog codes", () => {
  const cited = [...new Set([...REFERENCE.matchAll(CODE_RE)].map((m) => m[0]))];
  const unknown = cited.filter((c) => !catalog.has(c));
  assert(unknown.length === 0, `codes cited in reference but not in the v1 catalog: ${unknown.join(", ")}`);
  return `${cited.length} codes cited`;
});

check("v1 catalog: every fix class reuses a v0 repair fixture", () => {
  const fixCodes = [...catalog.values()]
    .filter((c) => c.code.startsWith("KRV-E") && c.state === "fix")
    .map((c) => c.code);
  const covered = new Set([...SOURCES.repairs.byName.values()].map((e) => e.code));
  const missing = fixCodes.filter((code) => !covered.has(code));
  assert(missing.length === 0, `v1 fix classes without a v0 fixture: ${missing.join(", ")}`);
  const extra = [...covered].filter((code) => !fixCodes.includes(code));
  assert(extra.length === 0, `v0 fixtures use codes that are not v1 fix classes: ${extra.join(", ")}`);
  return `${fixCodes.length} v1 fix classes covered by the frozen v0 fixtures`;
});

// ---------------------------------------------------------------------------
// 4. Stdlib
// ---------------------------------------------------------------------------

const V1_STDLIB_ADDED = [
  "- `List.sort_by(cmp: fn(T, T) -> Int)` — in place, stable; `cmp(a, b) < 0` puts `a` before `b`; any element type; `cmp` pure; failure propagates.",
  "- `List.map(f: fn(T) -> U) -> [U]` — new list of `f(x)` in element order; `f` pure; failure propagates.",
  "- `List.filter(pred: fn(T) -> Bool) -> [T]` — new list of elements where `pred(x)` is true, in order; `pred` pure; failure propagates.",
  "- `List.fold(init: U, f: fn(U, T) -> U) -> U` — left fold: `f(acc, x)` for each element in order, from `init`; `f` pure; failure propagates.",
];

function expectedV1Stdlib() {
  const v0 = readText(path.join(V0_SPEC, "stdlib.md"));
  const lines = v0.split("\n");
  assert(lines[0] === "# Kriv v0 stdlib", "kriv/spec/stdlib.md heading changed");
  lines[0] = "# Kriv v1 stdlib";
  const joinIdx = lines.findIndex((line) => line.startsWith("- `List.join("));
  assert(joinIdx >= 0, "kriv/spec/stdlib.md has no List.join line");
  lines.splice(joinIdx + 1, 0, ...V1_STDLIB_ADDED);
  return lines.join("\n");
}

check("v1 stdlib: v0 title changed and exactly the four helpers inserted after List.join", () => {
  assert(
    STDLIB === expectedV1Stdlib(),
    "kriv/spec/v1/stdlib.md differs from the v0 stdlib with the v1 title and four helper lines",
  );
  assert(SOURCES.stdlibProblems.length === 0, SOURCES.stdlibProblems.join("; "));
  const sigs = SOURCES.signatures.map((s) => s.sig);
  const dupes = sigs.filter((s, i) => sigs.indexOf(s) !== i);
  assert(dupes.length === 0, `duplicate signatures: ${[...new Set(dupes)].join(", ")}`);
  assert(!STDLIB.includes("```"), "stdlib.md must stay a one-line list");
  return `${sigs.length} signatures: v0 with the v1 title and four helpers`;
});

check("v1 stdlib: error codes cited exist in the v1 catalog", () => {
  const cited = [...new Set([...STDLIB.matchAll(CODE_RE)].map((m) => m[0]))];
  const unknown = cited.filter((c) => !catalog.has(c));
  assert(unknown.length === 0, `unknown codes: ${unknown.join(", ")}`);
  return `${cited.length} codes cited`;
});

// ---------------------------------------------------------------------------
// 5. Generated files
// ---------------------------------------------------------------------------

const NOFIX_TEXT = readText(path.join(HERE, "no-fix.md"));

check("v1 no-fix list: generated doc matches the v1 catalog with reasons", () => {
  assert(
    NOFIX_TEXT.startsWith("# Kriv v1 no-fix compile errors (generated)"),
    "no-fix.md must start with its generated title",
  );
  assert(NOFIX_TEXT.includes("Do not edit by hand."), "no-fix.md must say do not edit by hand");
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
  const problems = [];
  for (const c of noFix) {
    const cells = rows.get(c.code);
    if (!cells) {
      problems.push(`${c.code} missing`);
      continue;
    }
    if (cells[2] !== c.rule) problems.push(`${c.code} reason differs from catalog`);
    const tpl = cells[1].replace(/^`(.*)`$/, "$1");
    if (tpl !== c.template) problems.push(`${c.code} message template differs from catalog`);
  }
  for (const code of rows.keys()) {
    if (!noFix.some((c) => c.code === code)) problems.push(`${code} is not a no-fix compile code`);
  }
  assert(problems.length === 0, problems.join("; "));
  assert(
    NOFIX_TEXT.includes(`Compile classes with no safe one-patch repair: ${noFix.length},`),
    "no-fix summary line does not match the no-fix count",
  );
  return `${noFix.length} no-fix of ${compile.length} compile classes, each with a reason`;
});

const COUNTS_TEXT = readText(path.join(HERE, "counts.md"));

check("v1 counts ledger: generated counts.md matches the live v1 sources", () => {
  assert(
    COUNTS_TEXT.startsWith("# Kriv v1 counts (generated)"),
    "counts.md must start with its generated title",
  );
  assert(COUNTS_TEXT.includes("Do not edit by hand."), "counts.md must say do not edit by hand");
  const rows = new Map();
  const problems = [];
  for (const line of COUNTS_TEXT.split("\n")) {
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
  const expected = displayV1Ledger(SOURCES);
  for (const [label, value] of expected) {
    if (!rows.has(label)) problems.push(`${label} missing`);
    else if (rows.get(label) !== value) problems.push(`${label}: ${JSON.stringify(rows.get(label))} != ${JSON.stringify(value)}`);
  }
  for (const label of rows.keys()) {
    if (!expected.some(([l]) => l === label)) problems.push(`unexpected row: ${label}`);
  }
  assert(problems.length === 0, problems.join("; "));
  return `${expected.length} ledger rows match the v1 sources`;
});

check("v1 catalog table: generated catalog_v1.rs matches the v1 catalog", () => {
  const rust = readText(path.join(KRIV_DIR, "compiler", "src", "catalog_v1.rs"));
  assert(
    rust === renderCatalogV1(SOURCES),
    "catalog_v1.rs differs from the generator output; run node kriv/compiler/tools/gen_tables_v1.mjs",
  );
  return `${catalog.size} rows`;
});

check("v1 stdlib table: generated stdlib_v1.rs matches the v1 stdlib", () => {
  const rust = readText(path.join(KRIV_DIR, "compiler", "src", "stdlib_v1.rs"));
  assert(
    rust === renderStdlibV1(SOURCES),
    "stdlib_v1.rs differs from the generator output; run node kriv/compiler/tools/gen_tables_v1.mjs",
  );
  return `${SOURCES.signatures.length} signatures`;
});

// ---------------------------------------------------------------------------
// 6. Benchmark reference sync
// ---------------------------------------------------------------------------

const BENCH_REFERENCE = readText(path.join(ROOT, "bench", "reference", "kriv-v1.md"));

check("v1 bench reference: bench/reference/kriv-v1.md body matches v1 reference + stdlib", () => {
  const marker = "# Kriv v1 reference";
  const index = BENCH_REFERENCE.indexOf(marker);
  assert(index >= 0, `bench/reference/kriv-v1.md is missing the '${marker}' heading`);
  const body = BENCH_REFERENCE.slice(index);
  const expected = `${REFERENCE.trimEnd()}\n\n${STDLIB.trimEnd()}\n`;
  assert(
    body === expected,
    "bench/reference/kriv-v1.md body differs from kriv/spec/v1/reference.md plus kriv/spec/v1/stdlib.md",
  );
  return `${body.length} chars match reference.md + stdlib.md`;
});

check("v1 bench reference: preamble is present and names src/solution.kriv", () => {
  const marker = "# Kriv v1 reference";
  const index = BENCH_REFERENCE.indexOf(marker);
  assert(index >= 0, `bench/reference/kriv-v1.md is missing the '${marker}' heading`);
  const preamble = BENCH_REFERENCE.slice(0, index);
  assert(preamble.startsWith("# Kriv reference (benchmark v1)\n"), "bench/reference/kriv-v1.md preamble heading changed");
  assert(preamble.includes("src/solution.kriv"), "bench/reference/kriv-v1.md preamble must name src/solution.kriv");
  assert(preamble.includes("kriv-v1 check"), "bench/reference/kriv-v1.md preamble must name kriv-v1 check");
  assert(!preamble.includes("Kriv v0"), "v1 preamble must not call itself v0");
  return `${preamble.length} chars before the spec body`;
});

// ---------------------------------------------------------------------------
// 7. v1 docs: links, anchors, reachability
// ---------------------------------------------------------------------------

function v1DocFiles() {
  return readdirSync(HERE)
    .filter((entry) => entry.endsWith(".md"))
    .sort()
    .map((entry) => path.join(HERE, entry));
}

function markdownLinkTargets(text) {
  const prose = text.replace(/^(?:```|~~~)[^\n]*\n[\s\S]*?^(?:```|~~~)\s*$/gm, "");
  return [...prose.matchAll(/\]\(([^)\s]+)\)/g)].map((m) => m[1]);
}

check("v1 docs: relative markdown links and anchors resolve", () => {
  const files = v1DocFiles();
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
  for (const abs of files) {
    const rel = path.relative(HERE, abs).split(path.sep).join("/");
    for (const target of markdownLinkTargets(readText(abs))) {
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
  return `${count} links and ${anchorCount} anchors in ${files.length} v1 docs`;
});

check("v1 docs: every v1 doc is reachable from kriv/spec/v1/README.md", () => {
  const files = v1DocFiles();
  const known = new Set(files.map((p) => path.resolve(p)));
  const start = path.join(HERE, "README.md");
  const seen = new Set();
  const queue = [start];
  while (queue.length > 0) {
    const abs = queue.shift();
    if (seen.has(abs)) continue;
    seen.add(abs);
    for (const target of markdownLinkTargets(readText(abs))) {
      if (/^(https?:|mailto:)/.test(target)) continue;
      const clean = target.split("#")[0];
      if (!clean.endsWith(".md")) continue;
      const resolved = path.resolve(path.dirname(abs), clean);
      if (known.has(resolved)) queue.push(resolved);
    }
  }
  const orphans = [...known].filter((abs) => !seen.has(abs)).map((abs) => path.basename(abs));
  assert(orphans.length === 0, `v1 docs not linked from v1 README.md: ${orphans.join(", ")}`);
  const readme = readText(start);
  const countsLinked = markdownLinkTargets(readme).some((t) => t.split("#")[0] === "counts.md");
  assert(countsLinked, "kriv/spec/v1/README.md must link to counts.md");
  return `${files.length} v1 docs reachable`;
});

check("v1 docs: the v0 spec README links to the v1 spec README", () => {
  const v0Readme = readText(path.join(V0_SPEC, "README.md"));
  const linked = markdownLinkTargets(v0Readme).some((t) => {
    if (/^(https?:|mailto:)/.test(t)) return false;
    const clean = t.split("#")[0];
    if (!clean.endsWith(".md")) return false;
    const resolved = path.resolve(V0_SPEC, clean);
    return path.relative(ROOT, resolved).split(path.sep).join("/") === "kriv/spec/v1/README.md";
  });
  assert(linked, "kriv/spec/README.md must link to v1/README.md");
  return "v1 README linked from kriv/spec/README.md";
});

check("v1 docs: v1 docs are reachable from README.md or AGENTS.md", () => {
  const skipDirs = new Set([".git", "node_modules", "target", "runs"]);
  const all = [];
  function walk(dir) {
    for (const entry of readdirSync(dir).sort()) {
      if (skipDirs.has(entry)) continue;
      const abs = path.join(dir, entry);
      const rel = path.relative(ROOT, abs).split(path.sep).join("/");
      if (rel === "bench/tasks" || rel.startsWith("bench/tasks/")) continue;
      if (statSync(abs).isDirectory()) walk(abs);
      else if (entry.endsWith(".md")) all.push(rel);
    }
  }
  walk(ROOT);
  const known = new Set(all);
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
  const v1Docs = all.filter((rel) => rel === "kriv/spec/v1" || rel.startsWith("kriv/spec/v1/"));
  const orphans = v1Docs.filter((rel) => !seen.has(rel));
  assert(orphans.length === 0, `docs not linked from README.md or AGENTS.md: ${orphans.join(", ")}`);
  return `${v1Docs.length} v1 docs reachable from repo entry docs`;
});

// ---------------------------------------------------------------------------
// 8. Built kriv-v1 binary output (when a binary exists)
// ---------------------------------------------------------------------------

check("v1 compiler: kriv-v1 spec prints the v1 reference and generated tables", () => {
  const candidates = [
    path.join(KRIV_DIR, "target", "release", "kriv-v1"),
    path.join(KRIV_DIR, "target", "debug", "kriv-v1"),
  ];
  const bin = candidates.find((p) => existsSync(p));
  if (!bin) return "skipped: no built kriv-v1 binary";
  const res = spawnSync(bin, ["spec"], { encoding: "utf8", maxBuffer: 8 * 1024 * 1024 });
  assert(res.status === 0, `kriv-v1 spec exited ${res.status}: ${res.stderr || res.error}`);
  const out = res.stdout;
  assert(out.startsWith(REFERENCE.trimEnd()), "kriv-v1 spec does not start with kriv/spec/v1/reference.md");
  for (const s of SOURCES.signatures) {
    assert(out.includes(`- \`${s.sig}\` — ${s.rule}`), `kriv-v1 spec is missing stdlib line: ${s.sig}`);
  }
  let codes = 0;
  let noFix = 0;
  for (const [code, row] of catalog) {
    const line = `- \`${code}\` ${row.state} — \`${row.template}\``;
    assert(out.includes(line), `kriv-v1 spec is missing error line: ${code}`);
    codes += 1;
    if (code.startsWith("KRV-E") && row.state === "no-fix") {
      const nf = `- \`${code}\` — ${row.rule}`;
      assert(out.includes(nf), `kriv-v1 spec is missing no-fix line: ${code}`);
      noFix += 1;
    }
  }
  return `${path.relative(ROOT, bin)}: ${SOURCES.signatures.length} signatures, ${codes} codes, ${noFix} no-fix reasons`;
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
