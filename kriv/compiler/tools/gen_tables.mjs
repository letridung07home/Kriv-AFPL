import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import path from 'node:path';
const LANG = path.resolve(import.meta.dirname, '../..');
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
console.log('errors', entries.length, 'stdlib', sigs.length, 'fix', fixCodes.length, 'no-fix', noFix.length);
