import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
function splitRow(line){return line.replaceAll('\\|','\u0000').split('|').slice(1,-1).map(c=>c.trim().replaceAll('\u0000','|'));}
const errText = readFileSync('spec/errors.md','utf8');
const entries=[];
for (const line of errText.split('\n')) {
  const m = line.match(/^\|\s*(KRV-[ERT]\d{3})\s*\|/);
  if (!m) continue;
  const c = splitRow(line);
  let tpl = c[1];
  if (tpl.startsWith('`') && tpl.endsWith('`')) tpl = tpl.slice(1,-1).replaceAll('\\|','|');
  entries.push({code:c[0], template:tpl, needed:c[2], state:c[3], rule:c[4]});
}
mkdirSync('compiler/src', {recursive:true});
let out = '// Generated from spec/errors.md. This is the compiler error catalog.\n\npub struct ErrorMeta {\n    pub code: &\'static str,\n    pub state: &\'static str,\n    pub template: &\'static str,\n    pub rule: &\'static str,\n}\n\npub const CATALOG: &[ErrorMeta] = &[\n';
for (const e of entries) {
  out += `    ErrorMeta { code: ${JSON.stringify(e.code)}, state: ${JSON.stringify(e.state)}, template: ${JSON.stringify(e.template)}, rule: ${JSON.stringify(e.rule)} },\n`;
}
out += '];\n\npub fn meta(code: &str) -> &\'static ErrorMeta {\n    CATALOG\n        .iter()\n        .find(|m| m.code == code)\n        .unwrap_or_else(|| panic!("unknown error code {}", code))\n}\n\npub fn state(code: &str) -> &\'static str {\n    meta(code).state\n}\n\npub fn template(code: &str) -> &\'static str {\n    meta(code).template\n}\n';
writeFileSync('compiler/src/catalog.rs', out);
const stdText = readFileSync('spec/stdlib.md','utf8');
const sigs=[];
for (const line of stdText.split('\n')) {
  const m = line.match(/^- `([^`]+)` — (.+)$/);
  if (m) sigs.push([m[1], m[2]]);
}
let sout = '// Generated from spec/stdlib.md. One line per Kriv v0 stdlib signature.\n\npub const STDLIB: &[(&str, &str)] = &[\n';
for (const [sig, rule] of sigs) sout += `    (${JSON.stringify(sig)}, ${JSON.stringify(rule)}),\n`;
sout += '];\n';
writeFileSync('compiler/src/stdlib.rs', sout);
console.log('errors', entries.length, 'stdlib', sigs.length);
