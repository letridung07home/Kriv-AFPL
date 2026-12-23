# Parse and merge INI configuration files

Implement `mergeIni(base: string, overlay: string): string`.

Parse `base`, then `overlay`, and merge the overlay into the base. Return the merged configuration in canonical form.

## Parsing one file

- Split the text on `\n`. If a line ends with `\r`, remove that one trailing `\r`. Line numbers are 1-based positions in this split, counting every line (blank and comment lines included).
- Only spaces (`" "`) and tabs (`"\t"`) are trimmed in the rules below.
- A line that is empty or contains only spaces and tabs is ignored.
- A comment line is a line whose text after trimming leading spaces and tabs starts with `;` or `#`. Comments are ignored. There are no inline comments.
- If the trimmed line starts with `[`, it must be a section header: it must end with `]`, and the text between the brackets must be non-empty and use only characters from `A-Z`, `a-z`, `0-9`, `_`, `.`, `-`. Otherwise throw `new Error("invalid section: <line>")`.
- Any other non-comment line must be a key line `key=value`, split at the first `=`. A line with no `=` throws `new Error("invalid line: <line>")`.
- Key lines must appear after a section header; otherwise throw `new Error("key outside section: <line>")`.
- The key is the text before the first `=`, with leading and trailing spaces and tabs removed, converted to lowercase ASCII (`A-Z` to `a-z`). The key must be non-empty and use only characters from `a-z`, `0-9`, `_`, `.`, `-`; otherwise throw `new Error("invalid line: <line>")`.
- Section names are case-sensitive.
- A key may appear only once in each section of one file. If the lowercased key already exists in the current section in this file, throw `new Error("duplicate key: <section>.<key>")`. Base and overlay are checked separately, so the same key may exist in both.
- Raw value: the text after the first `=`, with leading and trailing spaces and tabs removed.
  - If the raw value does not start with `"`, the value is the raw text (it may be empty and may contain `=` or `"`).
  - If the raw value starts with `"`, parse a quoted value. Inside the quotes, `\\` is a backslash, `\"` is a double quote, `\n` is a newline, and `\t` is a tab. Any other backslash escape throws `new Error("invalid escape: <line>")`. If a backslash is the last character or there is no closing quote, throw `new Error("unclosed quote: <line>")`. After the closing quote there must be no other characters; otherwise throw `new Error("invalid line: <line>")`. A quoted value may be `""` for the empty string.
- Within one key line, checks run in this order: key syntax (`invalid line`), current section (`key outside section`), duplicate key, then quoted value errors.
- Parse base completely first, then overlay. Errors in each file use that file's line numbers. Stop at the first error.

## Merging

- Start with the base sections, keys, and values.
- For each key in the overlay, replace the value if the key exists in the same section in the base; otherwise add it. Add overlay sections that are not in the base. Empty sections are kept.

## Canonical output

- Emit sections sorted in ascending ASCII order by section name. Emit keys sorted in ascending ASCII order inside each section.
- For each section emit `[name]` on its own line, then one `key=value` line per key. Do not add blank lines between sections or after the last line.
- Add one `\n` at the end of the output. If there are no sections, return `""`.
- Format each value with minimal quoting. Quote the value with `"..."` when it is empty, when its first or last character is a space or tab, or when it contains any of `;`, `#`, `"`, `\`, newline, or tab. Inside quotes, escape `\` as `\\`, `"` as `\"`, newline as `\n`, and tab as `\t`. Unquoted values are written as-is.

## Examples

- `mergeIni("[server]\nport = 8080\n", "[server]\nport=9090\n[log]\nlevel=info\n")` ->
  `"[log]\nlevel=info\n[server]\nport=9090\n"`
- `mergeIni("[a]\nempty=\ntext=a;b\n", "")` -> `"[a]\nempty=\"\"\ntext=\"a;b\"\n"`
- `mergeIni("k=v\n", "")` throws `"key outside section: 1"`
- `mergeIni("[a]\nk=1\nK=2\n", "")` throws `"duplicate key: a.k"`

The function is pure.
