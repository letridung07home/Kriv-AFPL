# Broken programs and their repairs (M1)

Ten broken Kriv programs with one safe repair each. A fixture is a directory:

```
NN-name/
  broken/      the files as written; at least one error
  fixed/       the same files after the one patch (same file names)
  error.json   the compiler error as data, including the patch
```

`error.json` uses the error data shape from [../errors.md](../errors.md): `code`, `file`, `line`, `column`, `state`, `message`, `found`, `needed`, `fix`. `line` and `column` are 1-based and point at the first character of `found`. `fix` is one patch: an ordered list of `{ file, line, column, old, new }` edits. Applying the edits in order to `broken/` must give `fixed/` exactly. A multi-edit patch is still one patch (fixture 06).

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

`node kriv/spec/verify.mjs` checks every fixture: the code is a `fix` class in the catalog, `message` matches the catalog template for that code, `found` starts at `line:column` in the broken file, every edit matches its exact `old` text at its place, the patched files equal `fixed/`, and `needed` appears in `fixed/`.

These are spec fixtures, not compiler tests: the compiler arrives in M2. In M2 the repair runner compiles each `broken/` program and compares the emitted error object with `error.json`, then applies the patch and checks that the error is gone and no new one appears.
