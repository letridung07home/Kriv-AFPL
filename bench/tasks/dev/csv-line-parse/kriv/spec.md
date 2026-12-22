# Parse one CSV line

Implement `fn parse_csv_line(line: String) -> [String]`.

Parse one CSV record (RFC 4180 style, comma separator) and return its fields.
- Fields are separated by commas.
- A field that starts with a double quote (`"`) is quoted. Inside a quoted field, `""` is one literal double quote. Commas inside quotes do not split fields. The field ends at the closing quote; after it must come a comma or the end of the line.
- An unquoted field is taken as-is, including leading and trailing spaces.
- An empty line returns `[""]`.
- A quoted field that is not closed fails with `"unterminated quoted field"`.
- Any character other than a comma after a closing quote fails with `"unexpected character after closing quote"`.

Examples:
- input `a,b,c` -> `["a", "b", "c"]`
- input `"a,b",c` -> `["a,b", "c"]`
- input `"say ""hi""",x` -> `["say \"hi\"", "x"]`
- input `` (empty line) -> `[""]`
- input `a,` -> `["a", ""]`

The function is pure.
