// Writes the generated v1 compiler table, v1 no-fix list, and v1 counts
// ledger from the v1 spec sources. Run from anywhere:
//   node kriv/compiler/tools/gen_tables_v1.mjs
// The frozen v0 generated files are not touched.

import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { displayV1Ledger, loadV1Sources, renderCatalogV1, renderStdlibV1 } from '../../spec/v1/spec_sources.mjs';

const LANG = path.resolve(import.meta.dirname, '../..');
const V1 = path.join(LANG, 'spec', 'v1');
const OUT = path.join(LANG, 'compiler', 'src');
const sources = loadV1Sources();
const specProblems = [...sources.catalogProblems, ...sources.stdlibProblems];
if (specProblems.length > 0) {
  console.error(`V1 spec source problems: ${specProblems.join('; ')}`);
  process.exit(1);
}
const entries = [...sources.catalog.values()];
const ledger = displayV1Ledger(sources);
const { counts } = sources;

mkdirSync(OUT, { recursive: true });

writeFileSync(path.join(OUT, 'catalog_v1.rs'), renderCatalogV1(sources));
writeFileSync(path.join(OUT, 'stdlib_v1.rs'), renderStdlibV1(sources));

// Visible v1 no-fix list: every v1 no-fix compile code with its stored reason.
const escCell = (s) => s.replaceAll('|', '\\|');
let nf = '# Kriv v1 no-fix compile errors (generated)\n\n';
nf += 'Generated from [errors.md](errors.md) by `kriv/compiler/tools/gen_tables_v1.mjs`. Do not edit by hand.\n\n';
nf += `Compile classes with a safe one-patch fix: ${counts.fix}. `;
nf += `Compile classes with no safe one-patch repair: ${counts.noFix}, each with a stored reason. `;
nf += 'v1 reuses the frozen v0 repair fixtures under [repairs/](../repairs/README.md) read-only. `kriv-v1 spec` prints the same list.\n\n';
nf += '| Code | Message template | Why there is no safe patch |\n| --- | --- | --- |\n';
for (const e of entries) {
  if (!e.code.startsWith('KRV-E') || e.state !== 'no-fix') continue;
  nf += `| \`${e.code}\` | \`${escCell(e.template)}\` | ${escCell(e.rule)} |\n`;
}
writeFileSync(path.join(V1, 'no-fix.md'), nf);

// Current v1 counts: one generated ledger for docs to link to.
let cnt = '# Kriv v1 counts (generated)\n\n';
cnt += 'Generated from [errors.md](errors.md), [stdlib.md](stdlib.md), [reference.md](reference.md), [reference-tokens.json](reference-tokens.json), the frozen v0 [repair fixtures](../repairs/README.md) reused read-only, and the benchmark task sets by `kriv/compiler/tools/gen_tables_v1.mjs`. Do not edit by hand.\n\n';
cnt += '| Count | Value |\n| --- | --- |\n';
for (const [label, value] of ledger) cnt += `| ${label} | ${value} |\n`;
writeFileSync(path.join(V1, 'counts.md'), cnt);

console.log('v1 errors', counts.codes, 'fix', counts.fix, 'no-fix', counts.noFix, 'ledger', 'kriv/spec/v1/counts.md');
