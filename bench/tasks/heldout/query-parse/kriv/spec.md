# Parse a query string

Implement `parse_query`:

```kriv
fn parse_query(query: String) -> Map<String>
```

Rules:
- If `query` starts with `?`, remove that one leading `?`.
- Split the rest on `&`. Skip empty segments.
- Split each segment at its first `=`. The text before it is the raw key; the text after it is the raw value. A segment with no `=` has an empty raw value.
- Decode raw keys and raw values with these rules, in one pass from left to right:
  - `+` becomes a space (`" "`).
  - `%` followed by two hexadecimal digits (`0`-`9`, `a`-`f`, `A`-`F`) decodes to the byte with that value. The byte must be a printable ASCII byte from `0x20` (space) to `0x7E` (`~`) inclusive. Any other value is invalid.
  - A `%` that is not followed by two hexadecimal digits is invalid.
  - Any other character is kept as written.
- An invalid escape in a key or a value fails with `"invalid encoding"`.
- When a decoded key appears again, the later value replaces the earlier value.
- Return a `Map<String>` with the decoded keys and values. An empty query returns an empty map.

Examples:
- `parse_query("?a=1&b=two")` -> `{ "a": "1", "b": "two" }`
- `parse_query("q=hello+world&tag=a%26b")` -> `{ "q": "hello world", "tag": "a&b" }`
- `parse_query("flag&x=")` -> `{ "flag": "", "x": "" }`
- `parse_query("a=1&a=2")` -> `{ "a": "2" }`
- `parse_query("a=%ZZ")` fails with `"invalid encoding"`

The function is pure.

## Kriv translation notes

- The TypeScript version returns `Record<string, string>`; the Kriv version returns `Map<String>`. Keys keep insertion order, and setting an existing key replaces its value without moving it.
- Percent escapes decode only printable ASCII bytes (`0x20`..`0x7E`) in both versions. A value such as `%00` or `%7F` fails with `"invalid encoding"`.
