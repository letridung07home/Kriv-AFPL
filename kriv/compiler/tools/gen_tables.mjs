import { readFileSync, writeFileSync, mkdirSync, readdirSync, statSync } from 'node:fs';
import path from 'node:path';
const LANG = path.resolve(import.meta.dirname, '../..');
const ROOT = path.resolve(LANG, '..');
const SPEC = path.join(LANG, 'spec');
const OUT = path.join(LANG, 'compiler', 'src');
function splitRow(line){return line.replaceAll('\\|','\u0000').split('|').slice(1,-1).map(c=>c.trim().replaceAll('\u0000','|'));}
const errText = readFileSync(path.join(SPEC, 'errors.md'),'utf8');
const entries=[];
for (const line of errText.split('\n')) {
  const m = line.match(/^\|\s*(KRV-[ERT]\d{3})\s*\|/);
  if (!m) continue;
  const c = splitRow(line);
  let tpl = c[1];
  if (tpl.startsWith('`') && tpl.endsWith('`')) tpl = tpl.slice(1,-1).replaceAll('\\|','|');
  entries.push({code:c[0], template:tpl, needed:c[2], state:c[3], rule:c[4]});
}
mkdirSync(OUT, {recursive:true});
let out = '// Generated from kriv/spec/errors.md. This is the compiler error catalog.\n\npub struct ErrorMeta {\n    pub code: &\'static str,\n    pub state: &\'static str,\n    pub template: &\'static str,\n    pub rule: &\'static str,\n}\n\npub const CATALOG: &[ErrorMeta] = &[\n';
for (const e of entries) {
  out += `    ErrorMeta { code: ${JSON.stringify(e.code)}, state: ${JSON.stringify(e.state)}, template: ${JSON.stringify(e.template)}, rule: ${JSON.stringify(e.rule)} },\n`;
}
out += '];\n\npub fn meta(code: &str) -> &\'static ErrorMeta {\n    CATALOG\n        .iter()\n        .find(|m| m.code == code)\n        .unwrap_or_else(|| panic!("unknown error code {}", code))\n}\n\npub fn state(code: &str) -> &\'static str {\n    meta(code).state\n}\n\npub fn template(code: &str) -> &\'static str {\n    meta(code).template\n}\n';
writeFileSync(path.join(OUT, 'catalog.rs'), out);
const stdText = readFileSync(path.join(SPEC, 'stdlib.md'),'utf8');
const sigs=[];
for (const line of stdText.split('\n')) {
  const m = line.match(/^- `([^`]+)` — (.+)$/);
  if (m) sigs.push([m[1], m[2]]);
}
let sout = '// Generated from kriv/spec/stdlib.md. One line per Kriv v0 stdlib signature.\n\npub const STDLIB: &[(&str, &str)] = &[\n';
for (const [sig, rule] of sigs) sout += `    (${JSON.stringify(sig)}, ${JSON.stringify(rule)}),\n`;
sout += '];\n';
writeFileSync(path.join(OUT, 'stdlib.rs'), sout);
// Visible no-fix list: every no-fix compile code with its stored reason.
const fixCodes = entries.filter((e) => e.code.startsWith('KRV-E') && e.state === 'fix');
const noFix = entries.filter((e) => e.code.startsWith('KRV-E') && e.state === 'no-fix');
const escCell = (s) => s.replaceAll('|', '\\|');
let nf = '# Kriv no-fix compile errors (generated)\n\n';
nf += 'Generated from [errors.md](errors.md) by `kriv/compiler/tools/gen_tables.mjs`. Do not edit by hand.\n\n';
nf += `${fixCodes.length} of ${fixCodes.length + noFix.length} compile classes have a safe one-patch fix `;
nf += `(repair fixtures in [repairs/](repairs/README.md)); ${noFix.length} have no safe one-patch repair. `;
nf += 'Each row gives the stored reason. `kriv spec` prints the same list.\n\n';
nf += '| Code | Message template | Why there is no safe patch |\n| --- | --- | --- |\n';
for (const e of noFix) {
  nf += `| \`${e.code}\` | \`${escCell(e.template)}\` | ${escCell(e.rule)} |\n`;
}
writeFileSync(path.join(SPEC, 'no-fix.md'), nf);
// Current counts: one generated ledger for docs to link to.
const fmtInt = (n) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
const eCount = entries.filter((e) => e.code.startsWith('KRV-E')).length;
const rCount = entries.filter((e) => e.code.startsWith('KRV-R')).length;
const tCount = entries.filter((e) => e.code.startsWith('KRV-T')).length;
const fixShare = ((fixCodes.length / eCount) * 100).toFixed(1);
const repairDir = path.join(SPEC, 'repairs');
const fixtureCount = readdirSync(repairDir).filter((d) => statSync(path.join(repairDir, d)).isDirectory()).length;
const refText = readFileSync(path.join(SPEC, 'reference.md'), 'utf8').replace(/\r\n/g, '\n');
const refWords = refText.split(/\s+/).filter(Boolean).length;
const refGate = Math.ceil(refText.length / 3.4);
const tokenBudget = 2000;
const tokens = JSON.parse(readFileSync(path.join(SPEC, 'reference-tokens.json'), 'utf8'));
const countDirs = (dir) => readdirSync(dir).filter((d) => statSync(path.join(dir, d)).isDirectory()).length;
const devTasks = countDirs(path.join(ROOT, 'bench', 'tasks', 'dev'));
const heldoutTasks = countDirs(path.join(ROOT, 'bench', 'tasks', 'heldout'));
let cnt = '# Kriv v0 counts (generated)\n\n';
cnt += 'Generated from [errors.md](errors.md), [stdlib.md](stdlib.md), [reference.md](reference.md), [reference-tokens.json](reference-tokens.json), the [repair fixtures](repairs/README.md), and the benchmark task sets by `kriv/compiler/tools/gen_tables.mjs`. Do not edit by hand.\n\n';
cnt += '| Count | Value |\n| --- | --- |\n';
cnt += `| Error codes | ${entries.length} |\n`;
cnt += `| Compile codes | ${eCount} (${fixCodes.length} \`fix\`, ${noFix.length} \`no-fix\` with reasons) |\n`;
cnt += `| Runtime codes | ${rCount} |\n`;
cnt += `| Test codes | ${tCount} |\n`;
cnt += `| Fix share of compile codes | ${fixCodes.length} of ${eCount} (${fixShare}%) |\n`;
cnt += `| Repair fixtures | ${fixtureCount} |\n`;
cnt += `| Stdlib signatures | ${sigs.length} |\n`;
cnt += `| Reference characters | ${fmtInt(refText.length)} |\n`;
cnt += `| Reference words | ${fmtInt(refWords)} |\n`;
cnt += `| CI token gate | \`ceil(chars / 3.4)\` = ${fmtInt(refGate)} ≤ ${fmtInt(tokenBudget)} budget |\n`;
cnt += `| Measured \`cl100k_base\` tokens | ${fmtInt(tokens.cl100k_base)} |\n`;
cnt += `| Measured \`o200k_base\` tokens | ${fmtInt(tokens.o200k_base)} |\n`;
cnt += `| Dev tasks | ${devTasks} |\n`;
cnt += `| Held-out tasks | ${heldoutTasks} |\n`;
writeFileSync(path.join(SPEC, 'counts.md'), cnt);
console.log('errors', entries.length, 'stdlib', sigs.length, 'fix', fixCodes.length, 'no-fix', noFix.length, 'fixtures', fixtureCount, 'dev', devTasks, 'heldout', heldoutTasks, 'ledger', 'kriv/spec/counts.md');
