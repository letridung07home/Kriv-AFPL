// Writes the generated compiler tables and docs from the shared spec-source
// module. Run from anywhere: node kriv/compiler/tools/gen_tables.mjs

import { writeFileSync, mkdirSync } from 'node:fs';
import path from 'node:path';
import { buildLedger, loadSpecSources } from '../../spec/spec_sources.mjs';

const LANG = path.resolve(import.meta.dirname, '../..');
const SPEC = path.join(LANG, 'spec');
const OUT = path.join(LANG, 'compiler', 'src');
const sources = loadSpecSources(LANG);
const specProblems = [...sources.catalogProblems, ...sources.stdlibProblems];
if (specProblems.length > 0) {
  console.error(`Spec source problems: ${specProblems.join('; ')}`);
  process.exit(1);
}
const entries = [...sources.catalog.values()];
const ledger = buildLedger(sources);
const { counts } = sources;

mkdirSync(OUT, { recursive: true });

let out = '// Generated from kriv/spec/errors.md. This is the compiler error catalog.\n\npub struct ErrorMeta {\n    pub code: &\'static str,\n    pub state: &\'static str,\n    pub template: &\'static str,\n    pub rule: &\'static str,\n}\n\npub const CATALOG: &[ErrorMeta] = &[\n';
for (const e of entries) {
  out += `    ErrorMeta { code: ${JSON.stringify(e.code)}, state: ${JSON.stringify(e.state)}, template: ${JSON.stringify(e.template)}, rule: ${JSON.stringify(e.rule)} },\n`;
}
out += '];\n\npub fn meta(code: &str) -> &\'static ErrorMeta {\n    CATALOG\n        .iter()\n        .find(|m| m.code == code)\n        .unwrap_or_else(|| panic!("unknown error code {}", code))\n}\n\npub fn state(code: &str) -> &\'static str {\n    meta(code).state\n}\n\npub fn template(code: &str) -> &\'static str {\n    meta(code).template\n}\n';
writeFileSync(path.join(OUT, 'catalog.rs'), out);

let sout = '// Generated from kriv/spec/stdlib.md. One line per Kriv v0 stdlib signature.\n\npub const STDLIB: &[(&str, &str)] = &[\n';
for (const { sig, rule } of sources.signatures) {
  sout += `    (${JSON.stringify(sig)}, ${JSON.stringify(rule)}),\n`;
}
sout += '];\n';
writeFileSync(path.join(OUT, 'stdlib.rs'), sout);

// Visible no-fix list: every no-fix compile code with its stored reason.
const escCell = (s) => s.replaceAll('|', '\\|');
let nf = '# Kriv no-fix compile errors (generated)\n\n';
nf += 'Generated from [errors.md](errors.md) by `kriv/compiler/tools/gen_tables.mjs`. Do not edit by hand.\n\n';
nf += `${counts.fix} of ${counts.compile} compile classes have a safe one-patch fix `;
nf += `(repair fixtures in [repairs/](repairs/README.md)); ${counts.noFix} have no safe one-patch repair. `;
nf += 'Each row gives the stored reason. `kriv spec` prints the same list.\n\n';
nf += '| Code | Message template | Why there is no safe patch |\n| --- | --- | --- |\n';
for (const e of entries) {
  if (!e.code.startsWith('KRV-E') || e.state !== 'no-fix') continue;
  nf += `| \`${e.code}\` | \`${escCell(e.template)}\` | ${escCell(e.rule)} |\n`;
}
writeFileSync(path.join(SPEC, 'no-fix.md'), nf);

// Current counts: one generated ledger for docs to link to.
let cnt = '# Kriv v0 counts (generated)\n\n';
cnt += 'Generated from [errors.md](errors.md), [stdlib.md](stdlib.md), [reference.md](reference.md), [reference-tokens.json](reference-tokens.json), the [repair fixtures](repairs/README.md), and the benchmark task sets by `kriv/compiler/tools/gen_tables.mjs`. Do not edit by hand.\n\n';
cnt += '| Count | Value |\n| --- | --- |\n';
for (const [label, value] of ledger) cnt += `| ${label} | ${value} |\n`;
writeFileSync(path.join(SPEC, 'counts.md'), cnt);

console.log('errors', counts.codes, 'stdlib', sources.signatures.length, 'fix', counts.fix, 'no-fix', counts.noFix, 'fixtures', sources.repairs.dirs.length, 'dev', sources.tasks.dev, 'heldout', sources.tasks.heldout, 'ledger', 'kriv/spec/counts.md');
