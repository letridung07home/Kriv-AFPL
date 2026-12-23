# Broken programs and their repairs

Broken Kriv programs with one safe repair each; [counts.md](../counts.md) has the current count. Fixtures 01-10 come from M1; fixtures 11-19 were added in M4 so that every `fix` class in the catalog has at least one repair test, including duplicate capability, duplicate import, the six M4 fix classes, and a capability chain that spans two files. A fixture is a directory:

```
NN-name/
  broken/      the files as written; at least one error
  fixed/       the same files after the one patch (same file names)
  error.json   the compiler error as data, including the patch
```

`error.json` uses the error data shape from [../errors.md](../errors.md): `code`, `file`, `line`, `column`, `state`, `message`, `found`, `needed`, `fix`. `line` and `column` are 1-based and point at the first character of `found`. `fix` is one patch: an ordered list of `{ file, line, column, old, new }` edits. Applying the edits in order to `broken/` must give `fixed/` exactly. A multi-edit patch is still one patch, and it may span files (fixtures 06, 12 and 19).

| Fixture | Code | What is wrong | Patch |
| --- | --- | --- | --- |
| 01-semicolon | KRV-E006 | `;` at the end of a line | delete the `;` |
| 02-single-quoted-string | KRV-E002 | single-quoted string with `"` inside | double quotes, `"` escaped |
| 03-unused-capability | KRV-E205 | `needs { time }` on a function that uses nothing | delete the clause with the space before it |
| 04-capability-order | KRV-E203 | `needs { time, http }` | sort to `needs { http, time }` |
| 05-missing-capability | KRV-E204 | `main` calls `total`, which needs `time`; `main` lists `http` only | add `time` to `main` (the example from the core plan) |
| 06-missing-capability-chain | KRV-E204 | `helper` uses `time`, `total` calls `helper`, `main` calls `total`; none has a `needs` clause | one patch, three edits: insert `needs { time }` before `{` on `helper`, `total`, `main` |
| 07-unimported-name | KRV-E103 | `double` is used but only `sum` is imported from `./math.kriv` | add `double` to the sorted import list |
| 08-string-plus-int | KRV-E318 | `"http " + code` | wrap the Int with `str.from_int(...)` |
| 09-nullable-condition | KRV-E306 | `if v {` where `v: String \| Null` | `if v != null {` |
| 10-dot-length | KRV-E308 | `xs.length` | `xs.len` |
| 11-duplicate-capability | KRV-E202 | `needs { console, console }` | delete `, console` (the repeated entry) |
| 12-duplicate-import | KRV-E109 | `./math.kriv` is imported twice, with `sum` and with `double` | one patch, two edits: merge to `import { double, sum }` and delete the second import line |
| 13-typescript-member | KRV-E337 | `word.toUpperCase()` | `word.to_upper()` |
| 14-dot-len-call | KRV-E338 | `xs.len()` | `xs.len` |
| 15-string-argument-int | KRV-E339 | `console.print(count)` where `count: Int` | `console.print(str.from_int(count))` |
| 16-missing-nullable-field | KRV-E340 | `HttpRequest { method: "GET", url: url, headers: headers }` omits the nullable `body` | append `, body: null` |
| 17-typescript-type | KRV-E341 | `amount: number` | `amount: Int` |
| 18-import-path | KRV-E342 | `from "./math"` | `from "./math.kriv"` |
| 19-missing-capability-cross-file | KRV-E204 | `stamp` in `util.kriv` needs `time`; `main` in `app.kriv` calls it; both lack a `needs` clause | one patch, two edits in two files: `needs { time }` on `main` and on `stamp` |

The shared spec-source module (`kriv/spec/spec_sources.mjs`) checks every fixture, and `node kriv/spec/verify.mjs` reports the result: the code is a `fix` class in the catalog, `message` matches the catalog template for that code, `found` starts at `line:column` in the broken file, every edit matches its exact `old` text at its place, the patched files equal `fixed/`, and `needed` appears in `fixed/`. It also checks that every `fix` class has at least one fixture.

Since M2 the repair runner in `kriv/compiler/tests/m2.rs` compiles each `broken/` program, compares the emitted error object with `error.json`, applies the patch with `kriv fix`, and checks that the error is gone, no new one appears, and the files equal `fixed/`. The current counts and the visible no-fix list are covered by [../counts.md](../counts.md), [../no-fix.md](../no-fix.md), and `kriv/compiler/tests/m4.rs`.
