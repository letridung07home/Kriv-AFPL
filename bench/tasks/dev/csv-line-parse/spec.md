# Parse one CSV line

Implement `parseCsvLine(line: string): string[]`.

Parse one CSV record (RFC 4180 style, comma separator) and return its fields.
- Fields are separated by commas.
- A field that starts with a double quote (`"`) is quoted. Inside a quoted field, `""` is one literal double quote. Commas inside quotes do not split fields. The field ends at the closing quote; after it must come a comma or the end of the line.
- An unquoted field is taken as-is, including leading and trailing spaces.
- An empty line returns `[""]`.
- Throw `new Error(...)` if a quoted field is not closed, or if any character other than a comma follows a closing quote.

Examples:
- `"a,b,c"` -> `["a", "b", "c"]`
- `'"a,b",c'` -> `["a,b", "c"]`
- `'"say ""hi""",x'` -> `['say "hi"', "x"]`
- `""` (empty line) -> `[""]`
- `"a,"` -> `["a", ""]`

The function is pure.
